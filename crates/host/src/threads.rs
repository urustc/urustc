//! Threads for the parts of one compilation that can run side by side.
//!
//! A build that runs many compilers hands out the processors as tokens of
//! GNU make's job server, which Cargo speaks too. A process owns one token
//! from its start; [`crew`] takes one more for each further thread, never
//! waits for one, and returns each as its thread ends. Without a job server
//! the machine's processors are the measure.

use crate::static_destructors;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread::Scope;

/// The most threads one compilation takes. The largest programs measured
/// gain nothing from more, which other compilers of the build can use.
const MOST: usize = 8;

/// A worker's stack, as large as the one the compilers give themselves:
/// passes recurse over the program's nesting. Only touched pages cost.
const STACK: usize = 256 << 20;

/// Whether this host has threads. A WASI command does not, and never tries to
/// start one, whatever count it is asked for.
const STARTS_THREADS: bool = cfg!(not(target_os = "wasi"));

/// How many threads a compilation may use at once, its own included.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Threads {
    most: u16,
    /// Whether each further thread needs the build's leave.
    asks: bool,
    /// Whether to use them however little there is to do.
    exact: bool,
}

impl Threads {
    /// The caller's thread alone.
    pub const ONE: Self = Self {
        most: 1,
        asks: false,
        exact: false,
    };

    /// `count` threads, whatever else the machine does and even where they
    /// do not pay.
    pub const fn exactly(count: u16) -> Self {
        if count < 2 || !STARTS_THREADS {
            return Self::ONE;
        }
        Self {
            most: count,
            asks: false,
            exact: true,
        }
    }

    /// What the build can spare: the job server's free tokens, or the
    /// machine's processors where there is no job server.
    pub fn spare() -> Self {
        if !STARTS_THREADS {
            return Self::ONE;
        }
        let machine = std::thread::available_parallelism().map_or(1, usize::from);
        let machine = machine.min(MOST);
        let (most, asks) = match job_server::found() {
            job_server::Found::Server(_) => (machine, true),
            job_server::Found::Closed => (1, false),
            job_server::Found::None => (machine, false),
        };
        Self {
            most: most as u16,
            asks,
            exact: false,
        }
    }

    /// The threads for work of the size `load`, of which a thread should
    /// have `each` to be worth its start.
    pub fn for_load(self, load: usize, each: usize) -> Self {
        if self.exact {
            return self;
        }
        match self.most().min(load / each) {
            0 | 1 => Self::ONE,
            most => Self {
                most: most as u16,
                ..self
            },
        }
    }

    /// The most threads there may be.
    pub fn most(self) -> usize {
        usize::from(self.most)
    }
}

impl Default for Threads {
    fn default() -> Self {
        Self::ONE
    }
}

/// The threads that help the caller of [`crew`].
pub struct Crew<'scope, 'env> {
    scope: &'scope Scope<'scope, 'env>,
    work: &'env (dyn Fn() + Sync),
    threads: Threads,
    /// Threads yet to start.
    open: AtomicUsize,
}

impl Crew<'_, '_> {
    /// Starts every worker still wanted that the build has a token for.
    /// Cheap once all run; a build that is busy at first has tokens later.
    pub fn grow(&self) {
        while self.open.load(Ordering::Relaxed) != 0 {
            let token = if self.threads.asks {
                match job_server::take() {
                    None => return,
                    token => token,
                }
            } else {
                None
            };
            // The token's owner moves into the worker, or is dropped here
            // with the closure when no thread can start.
            let work = self.work;
            let started =
                std::thread::Builder::new()
                    .stack_size(STACK)
                    .spawn_scoped(self.scope, move || {
                        let _token = token;
                        // The thread's own storage goes back to its lists.
                        seated(&|| static_destructors::on_worker(work));
                    });
            if started.is_err() {
                self.open.store(0, Ordering::Relaxed);
                return;
            }
            self.open.fetch_sub(1, Ordering::Relaxed);
        }
    }
}

/// Runs `lead` on this thread while up to `helpers` others run `work`, as
/// far as `threads` allows. `lead` starts them with [`Crew::grow`]. Returns
/// once all have finished; a worker's panic goes on here.
///
/// The passes keep scratch tables for the life of their thread, and which
/// functions a thread gets, after which others, differs from run to run. So
/// a function's result must never depend on what an earlier one has left in
/// a reused table, not even on its length or its capacity.
pub fn crew<R>(
    threads: Threads,
    helpers: usize,
    work: &(dyn Fn() + Sync),
    lead: impl FnOnce(&Crew) -> R,
) -> R {
    std::thread::scope(|scope| {
        lead(&Crew {
            scope,
            work,
            threads,
            open: AtomicUsize::new(helpers.min(threads.most() - 1)),
        })
    })
}

/// Runs a worker with the compiler's own allocator where the process uses it.
#[cfg(all(target_os = "linux", target_pointer_width = "64"))]
fn seated(work: &(dyn Fn() + Sync)) {
    crate::thread_arena::on_worker(work);
}

#[cfg(not(all(target_os = "linux", target_pointer_width = "64")))]
fn seated(work: &(dyn Fn() + Sync)) {
    work();
}

/// The job server of the build this process is part of.
mod job_server {
    use std::ffi::OsString;
    use std::sync::OnceLock;

    pub(super) enum Found {
        /// No build says how many jobs run.
        None,
        /// A build runs jobs side by side but lent this process none.
        Closed,
        Server(Server),
    }

    /// The token that lets one thread run, returned when it is dropped.
    pub(super) struct Token(u8);

    impl Drop for Token {
        fn drop(&mut self) {
            if let Found::Server(server) = found() {
                server.give(self.0);
            }
        }
    }

    pub(super) fn found() -> &'static Found {
        static FOUND: OnceLock<Found> = OnceLock::new();
        FOUND.get_or_init(|| {
            ["CARGO_MAKEFLAGS", "MAKEFLAGS", "MFLAGS"]
                .into_iter()
                .filter_map(std::env::var_os)
                .find_map(|flags: OsString| address(flags.to_str()?).map(open))
                .unwrap_or(Found::None)
        })
    }

    /// A free token, if there is one now.
    pub(super) fn take() -> Option<Token> {
        match found() {
            Found::Server(server) => server.take().map(Token),
            _ => None,
        }
    }

    /// Where make's flags say the job server is; the last word counts.
    pub(super) fn address(flags: &str) -> Option<&str> {
        flags
            .split_ascii_whitespace()
            .filter_map(|flag| {
                flag.strip_prefix("--jobserver-auth=")
                    .or_else(|| flag.strip_prefix("--jobserver-fds="))
            })
            .next_back()
    }

    fn open(address: &str) -> Found {
        Server::open(address).map_or(Found::Closed, Found::Server)
    }

    #[cfg(target_os = "linux")]
    pub(super) use pipe::Server;

    #[cfg(target_os = "linux")]
    mod pipe {
        use std::fs::{File, OpenOptions};
        use std::io::{Read, Write};
        use std::os::unix::fs::{FileTypeExt, OpenOptionsExt};

        const O_NONBLOCK: i32 = 0o4000;

        pub(in super::super) struct Server {
            read: File,
            write: File,
        }

        impl Server {
            /// `fifo:PATH`, or the two descriptors `R,W` of a pipe. Either
            /// is opened anew: only a description of our own may be set not
            /// to block, since the build's other processes share theirs.
            pub(super) fn open(address: &str) -> Option<Self> {
                let (read, write) = match address.strip_prefix("fifo:") {
                    Some(path) => (path.to_owned(), path.to_owned()),
                    None => {
                        let (read, write) = address.split_once(',')?;
                        let path = |descriptor: &str| {
                            let descriptor: u32 = descriptor.parse().ok()?;
                            Some(format!("/proc/self/fd/{descriptor}"))
                        };
                        (path(read)?, path(write)?)
                    }
                };
                let open = |path: &str, options: &mut OpenOptions| {
                    let is_pipe = std::fs::metadata(path).ok()?.file_type().is_fifo();
                    is_pipe
                        .then(|| options.custom_flags(O_NONBLOCK).open(path).ok())
                        .flatten()
                };
                Some(Self {
                    read: open(&read, OpenOptions::new().read(true))?,
                    write: open(&write, OpenOptions::new().write(true))?,
                })
            }

            pub(super) fn take(&self) -> Option<u8> {
                let mut token = [0];
                matches!((&self.read).read(&mut token), Ok(1)).then_some(token[0])
            }

            pub(super) fn give(&self, token: u8) {
                // The pipe held this byte before, so it has room; a server
                // that is gone needs it no more.
                let _ = (&self.write).write_all(&[token]);
            }
        }
    }

    /// Elsewhere a build's tokens are out of reach: none is taken.
    #[cfg(not(target_os = "linux"))]
    pub(super) struct Server(std::convert::Infallible);

    #[cfg(not(target_os = "linux"))]
    impl Server {
        fn open(_: &str) -> Option<Self> {
            None
        }
        fn take(&self) -> Option<u8> {
            match self.0 {}
        }
        fn give(&self, _: u8) {
            match self.0 {}
        }
    }

    #[cfg(all(test, target_os = "linux", not(miri)))]
    mod tests {
        use super::{Server, address};
        use std::io::pipe;
        use std::os::fd::AsRawFd;

        #[test]
        fn the_last_address_counts() {
            let flags = "-j --jobserver-fds=3,4 --jobserver-auth=5,6 -- X=1";
            assert_eq!(address(flags), Some("5,6"));
            assert_eq!(address(" -j8 --jobserver-auth=fifo:/a"), Some("fifo:/a"));
            assert_eq!(address("w -k"), None);
        }

        #[test]
        fn tokens_are_taken_without_waiting_and_returned() {
            let (read, write) = pipe().unwrap();
            let both = format!("{},{}", read.as_raw_fd(), write.as_raw_fd());
            let server = Server::open(&both).unwrap();
            assert_eq!(server.take(), None);
            server.give(b'x');
            server.give(b'y');
            assert_eq!(server.take(), Some(b'x'));
            assert_eq!(server.take(), Some(b'y'));
            assert_eq!(server.take(), None);
            assert!(Server::open("-2,-2").is_none());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Threads, crew};
    use std::sync::atomic::{AtomicUsize, Ordering};

    #[test]
    fn a_crew_ends_before_its_caller_goes_on() {
        let runs = AtomicUsize::new(0);
        let work = || {
            runs.fetch_add(1, Ordering::Relaxed);
        };
        crew(Threads::exactly(4), 8, &work, |crew| crew.grow());
        assert_eq!(runs.load(Ordering::Relaxed), 3);
        crew(Threads::ONE, 8, &work, |crew| crew.grow());
        assert_eq!(runs.load(Ordering::Relaxed), 3);
    }
}
