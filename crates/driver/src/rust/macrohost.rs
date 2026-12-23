//! A macro crate's host process. It connects to a Unix-domain socket the
//! compilation names, greets it and runs one entry per request, asking
//! back for what needs the compilation's sources, lexer, printer or spans.
//! Its standard output goes to the compilation's standard error, so that
//! it never mixes with a view.

use std::io::{self, Read, Write};
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::{Duration, Instant};

use urc_frontend_rust::expand::procedural::host::{Failure, MacroHost, Outcome, Server};
use urc_frontend_rust::expand::procedural::wire::{
    Message, Question, Reader, Remark, VERSION, Writer,
};

/// One running host.
struct Host {
    child: Child,
    connection: UnixStream,
    dir: PathBuf,
}

static SOCKETS: AtomicU32 = AtomicU32::new(0);

/// A fresh private directory for one host's socket.
fn socket_dir() -> io::Result<PathBuf> {
    let base = std::env::temp_dir();
    loop {
        let n = SOCKETS.fetch_add(1, Ordering::Relaxed);
        let dir = base.join(format!("urustc-host-{}-{n}", std::process::id()));
        match std::fs::create_dir(&dir) {
            Ok(()) => return Ok(dir),
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(error) => return Err(error),
        }
    }
}

fn start_error(error: io::Error) -> Failure {
    Failure::Start(error.to_string())
}

/// Starts `executable` and checks its greeting against `identity`.
pub fn start(
    executable: &Path,
    identity: &str,
    timeout: Duration,
) -> Result<Box<dyn MacroHost>, Failure> {
    Ok(Box::new(Host::start(executable, identity, timeout)?))
}

impl Host {
    fn start(executable: &Path, identity: &str, timeout: Duration) -> Result<Host, Failure> {
        let dir = socket_dir().map_err(start_error)?;
        let path = dir.join("socket");
        let listener = match UnixListener::bind(&path) {
            Ok(listener) => listener,
            Err(error) => {
                let _ = std::fs::remove_dir_all(&dir);
                return Err(start_error(error));
            }
        };
        let spawned = listener.set_nonblocking(true).and_then(|()| {
            Command::new(executable)
                .arg(&path)
                .stdin(Stdio::null())
                .stdout(Stdio::from(io::stderr()))
                .spawn()
        });
        let mut child = match spawned {
            Ok(child) => child,
            Err(error) => {
                let _ = std::fs::remove_dir_all(&dir);
                return Err(start_error(error));
            }
        };
        let deadline = Instant::now() + timeout;
        let accepted = loop {
            match listener.accept() {
                Ok((connection, _)) => break Ok(connection),
                Err(error) if error.kind() == io::ErrorKind::WouldBlock => {}
                Err(error) => break Err(start_error(error)),
            }
            match child.try_wait() {
                Ok(Some(status)) => {
                    break Err(Failure::Start(format!(
                        "it exited ({status}) before greeting"
                    )));
                }
                Ok(None) if Instant::now() >= deadline => break Err(Failure::TimedOut),
                Ok(None) => std::thread::sleep(Duration::from_millis(1)),
                Err(error) => break Err(start_error(error)),
            }
        };
        let connection = match accepted.and_then(|c| {
            c.set_nonblocking(false).map_err(start_error)?;
            Ok(c)
        }) {
            Ok(connection) => connection,
            Err(failure) => {
                let _ = child.kill();
                let _ = child.wait();
                let _ = std::fs::remove_dir_all(&dir);
                return Err(failure);
            }
        };
        let mut host = Host {
            child,
            connection,
            dir,
        };
        let (frame, mut hello) = host.receive(deadline)?;
        if frame != Message::Hello {
            return Err(Failure::Protocol("the host did not greet".into()));
        }
        let greeting = (|| -> io::Result<(u32, String)> {
            let version = hello.word()?;
            let key = hello.text()?;
            hello.end()?;
            Ok((version, key))
        })();
        match greeting {
            Ok((version, _)) if version != VERSION => Err(Failure::Protocol(format!(
                "protocol version {version}, expected {VERSION}"
            ))),
            Ok((_, key)) if key != identity => Err(Failure::Identity),
            Ok(_) => Ok(host),
            Err(error) => Err(Failure::Protocol(error.to_string())),
        }
    }

    /// Reads one frame before `deadline`.
    fn receive(&mut self, deadline: Instant) -> Result<(Message, Reader), Failure> {
        let mut timed = Timed {
            connection: &self.connection,
            deadline,
        };
        match Reader::receive(&mut timed) {
            Ok(frame) => Ok(frame),
            Err(error) => Err(self.read_failure(error)),
        }
    }

    fn read_failure(&mut self, error: io::Error) -> Failure {
        match error.kind() {
            io::ErrorKind::WouldBlock | io::ErrorKind::TimedOut => Failure::TimedOut,
            io::ErrorKind::UnexpectedEof
            | io::ErrorKind::ConnectionReset
            | io::ErrorKind::BrokenPipe => self.exited(),
            _ => Failure::Protocol(error.to_string()),
        }
    }

    fn exited(&mut self) -> Failure {
        match self.child.wait() {
            Ok(status) => Failure::Exited(status.to_string()),
            Err(error) => Failure::Exited(error.to_string()),
        }
    }

    /// Writes one frame before `deadline`.
    fn send(&mut self, frame: Writer, deadline: Instant) -> Result<(), Failure> {
        let mut timed = Timed {
            connection: &self.connection,
            deadline,
        };
        match frame.send(&mut timed) {
            Ok(()) => Ok(()),
            Err(error) => Err(self.read_failure(error)),
        }
    }
}

impl MacroHost for Host {
    fn run(
        &mut self,
        request: Writer,
        timeout: Duration,
        server: &mut dyn Server,
    ) -> Result<Outcome, Failure> {
        let deadline = Instant::now() + timeout;
        self.send(request, deadline)?;
        let protocol = |error: io::Error| Failure::Protocol(error.to_string());
        let mut panicked = None;
        loop {
            let (message, mut fields) = match self.receive(deadline) {
                Ok(frame) => frame,
                // An aborting host says it panicked before it exits.
                Err(Failure::Exited(status)) => {
                    return panicked.map_or(Err(Failure::Exited(status)), |message| {
                        Ok(Outcome::Panic(message))
                    });
                }
                Err(failure) => return Err(failure),
            };
            match message {
                Message::Ask => {
                    let mut reply = Writer::new(Message::Answer);
                    (fields.byte())
                        .and_then(Question::from_byte)
                        .and_then(|question| server.answer(question, &mut fields, &mut reply))
                        .and_then(|()| fields.end())
                        .map_err(protocol)?;
                    self.send(reply, deadline)?;
                }
                Message::Remark => {
                    (fields.byte())
                        .and_then(Remark::from_byte)
                        .and_then(|remark| server.remark(remark, &mut fields))
                        .and_then(|()| fields.end())
                        .map_err(protocol)?;
                }
                Message::Panicked => {
                    let message = fields.optional_text().map_err(protocol)?;
                    let message = message.or(panicked.flatten());
                    // A host that unwinds is ready for the next entry.
                    if fields.flag().map_err(protocol)? {
                        return Ok(Outcome::Panic(message));
                    }
                    panicked = Some(message);
                }
                Message::Output => {
                    let output = fields.stream().map_err(protocol)?;
                    fields.end().map_err(protocol)?;
                    return Ok(Outcome::Output(output));
                }
                _ => return Err(Failure::Protocol("an unexpected message".into())),
            }
        }
    }

    fn quit(mut self: Box<Self>) {
        let deadline = Instant::now() + Duration::from_secs(2);
        let _ = self.send(Writer::new(Message::Quit), deadline);
        while Instant::now() < deadline {
            match self.child.try_wait() {
                Ok(None) => std::thread::sleep(Duration::from_millis(1)),
                _ => break,
            }
        }
    }
}

/// The connection, read and written before a deadline: each call waits
/// only for the time left, so a host that trickles bytes or stops reading
/// still times out.
struct Timed<'a> {
    connection: &'a UnixStream,
    deadline: Instant,
}

impl Timed<'_> {
    fn left(&self) -> io::Result<Duration> {
        let left = self.deadline.saturating_duration_since(Instant::now());
        if left.is_zero() {
            return Err(io::ErrorKind::TimedOut.into());
        }
        Ok(left)
    }
}

impl Read for Timed<'_> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        self.connection.set_read_timeout(Some(self.left()?))?;
        (&mut &*self.connection).read(buf)
    }
}

impl Write for Timed<'_> {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.connection.set_write_timeout(Some(self.left()?))?;
        (&mut &*self.connection).write(buf)
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

impl Drop for Host {
    fn drop(&mut self) {
        if let Ok(None) = self.child.try_wait() {
            let _ = self.child.kill();
        }
        let _ = self.child.wait();
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}
