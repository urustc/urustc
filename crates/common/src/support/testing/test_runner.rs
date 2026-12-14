#![forbid(unsafe_code)]
//! Translation of dev/src/support/testing/test_runner.cpp with TEST_RUNNER_ENABLE.
//! The renamed tool entry is an explicit function pointer rather than a C++
//! link-time symbol. All parent/child stream owners survive their original scopes.
use crate::compat::BadAlloc;
use crate::compat::byte_string::{ByteString, StringError};
use crate::compat::output_stream::OutputStream;
use crate::compat::process::{self as host, ProcessArguments};
use crate::compat::standard_streams::{StandardError, StandardInput, clear_c_standard_errors};
use crate::compat::stdio::Stream;
use crate::compat::tool_boundary::Arguments;
use crate::compat::vector;
use std::ffi::CStr;
use std::sync::atomic::{AtomicI32, Ordering};

const kDefaultTextBatchTimeoutMs: i32 = 10000;
const kDefaultBuildBatchTimeoutMs: i32 = 30000;
// C++ pair destroys second before first; Rust drops fields in declaration order.
pub struct EnvOverride {
    pub value: ByteString,
    pub key: ByteString,
}
pub type EnvOverrides = Vec<EnvOverride>;
pub type RealMain =
    fn(&Arguments<'_>, &mut StandardInput, &mut dyn OutputStream, &mut StandardError<'_>) -> i32;

// sig_atomic_t becomes a lock-free atomic so asynchronous access is valid Rust.
static active_child: AtomicI32 = AtomicI32::new(0);

// Cancellation or timeout can arrive before the child has created its group.
// Signal the child first if it is still ours, then catch any descendants even
// if the leader has already exited. This also runs from the signal handler.
pub fn kill_child_group(pid: i32) {
    let mut waited = host::wait_pid(pid, None, 1);
    while waited < 0 && host::errno() == 4 {
        waited = host::wait_pid(pid, None, 1);
    }
    if waited == 0 {
        host::kill(pid, 9);
    }
    host::kill(-pid, 9);
}

pub extern "C" fn cancel_worker(signal: i32) {
    if active_child.load(Ordering::Relaxed) > 0 {
        kill_child_group(active_child.load(Ordering::Relaxed));
    }
    host::_exit(128 + signal);
}

pub fn install_worker_cancellation() {
    host::install_signal_handler(2, cancel_worker, 0, None);
    host::install_signal_handler(15, cancel_worker, 0, None);
}

fn parse_decimal(text: &CStr) -> (i64, usize) {
    let (value, end) = host::strtol_cstr(text, 10);
    #[cfg(target_os = "wasi")]
    let value = i64::from(value);
    (value, end)
}

pub fn parse_positive_int_value(value: Option<&CStr>, default_value: i32) -> i32 {
    let Some(value) = value else {
        return default_value;
    };
    if value.to_bytes().is_empty() {
        return default_value;
    }
    let (parsed, end) = parse_decimal(value);
    if end == 0 || value.to_bytes_with_nul()[end] != 0 || parsed <= 0 {
        return default_value;
    }
    if parsed > i32::MAX as i64 {
        i32::MAX
    } else {
        parsed as i32
    }
}

pub fn parse_positive_int_env(name: &CStr, default_value: i32) -> i32 {
    host::with_env(name, |value| parse_positive_int_value(value, default_value))
}

pub fn get_text_batch_timeout_ms() -> i32 {
    let seconds = parse_positive_int_env(
        c"CPPGM_TEXT_TEST_TIMEOUT_SEC",
        kDefaultTextBatchTimeoutMs / 1000,
    );
    if seconds > i32::MAX / 1000 {
        i32::MAX
    } else {
        seconds * 1000
    }
}

pub fn get_build_batch_timeout_ms() -> i32 {
    let seconds = parse_positive_int_env(
        c"CPPGM_BUILD_TEST_TIMEOUT_SEC",
        kDefaultBuildBatchTimeoutMs / 1000,
    );
    if seconds > i32::MAX / 1000 {
        i32::MAX
    } else {
        seconds * 1000
    }
}

pub fn get_batch_timeout_override_ms(env_overrides: &EnvOverrides, default_timeout_ms: i32) -> i32 {
    for env_override_entry in env_overrides.iter() {
        if env_override_entry.key.as_bytes() == b"CPPGM_BATCH_TIMEOUT_SEC" {
            let value =
                CStr::from_bytes_until_nul(env_override_entry.value.as_bytes_with_nul()).unwrap();
            let seconds = parse_positive_int_value(Some(value), default_timeout_ms / 1000);
            return if seconds > i32::MAX / 1000 {
                i32::MAX
            } else {
                seconds * 1000
            };
        }
    }
    default_timeout_ms
}

pub fn run_real_main(
    argv: &ProcessArguments<'_>,
    cin: &mut StandardInput,
    cout: &mut dyn OutputStream,
    cerr: &mut StandardError<'_>,
    real_main: RealMain,
) -> i32 {
    real_main(&argv.arguments, cin, cout, cerr)
}

pub fn split_tab_fields(line: &ByteString) -> Result<Vec<ByteString>, StringError> {
    let mut fields = Vec::new();
    let mut start = 0;
    loop {
        let tab = line.as_bytes()[start..]
            .iter()
            .position(|&b| b == b'\t')
            .map(|n| start + n);
        let Some(tab) = tab else {
            crate::compat::cpp_try!(
                vector::push(
                    &mut fields,
                    crate::compat::cpp_try!(ByteString::from_bytes(&line.as_bytes()[start..],)),
                )
                .map_err(StringError::Allocation)
            );
            return Ok(fields);
        };
        crate::compat::cpp_try!(
            vector::push(
                &mut fields,
                crate::compat::cpp_try!(ByteString::from_bytes(&line.as_bytes()[start..tab],)),
            )
            .map_err(StringError::Allocation)
        );
        start = tab + 1;
    }
}

pub fn chomp_cr(s: &mut ByteString) {
    if !s.is_empty() && s.as_bytes()[s.len() - 1] == b'\r' {
        s.erase_suffix(s.len() - 1);
    }
}

pub fn clear_standard_stream_state(
    cin: &mut StandardInput,
    cout: &mut dyn OutputStream,
    cerr: &mut StandardError<'_>,
    clog_state: &mut u8,
) {
    clear_c_standard_errors();
    cin.clear();
    cout.clear();
    cerr.clear();
    // clog shares stderr storage but has its own persistent iostream state.
    *clog_state = 0;
}

pub fn close_cloexec_descriptors() -> Result<(), StringError> {
    let Some(mut dir) = host::Directory::open(c"/proc/self/fd") else {
        return Ok(());
    };
    let dir_fd = dir.descriptor();
    let mut doomed = Vec::new();
    while let Some(entry) = dir.next_entry() {
        let name = entry.name_cstr();
        let (fd, end) = parse_decimal(name);
        if end != 0 && name.to_bytes_with_nul()[end] == 0 && fd > 2 && fd != dir_fd as i64 {
            let flags = host::fcntl_getfd(fd as i32);
            if flags >= 0 && flags & 1 != 0 {
                crate::compat::cpp_try!(
                    vector::push(&mut doomed, fd as i32).map_err(StringError::Allocation)
                );
            }
        }
    }
    dir.close();
    for doomed_entry in doomed.iter() {
        host::close_fd(*doomed_entry);
    }
    Ok(())
}

pub fn reset_caught_signal_dispositions() {
    let signal_limit = 65;
    for sig in 1..signal_limit {
        if sig == 9 || sig == 19 {
            continue;
        }
        let mut current = host::Sigaction {
            handler: 0,
            mask: [0; 16],
            flags: 0,
            restorer: 0,
        };
        if host::query_signal_action(sig, &mut current) != 0 {
            continue;
        }
        if current.flags & 4 == 0 && (current.handler == 0 || current.handler == 1) {
            continue;
        }
        host::default_signal_action(sig);
    }
}

pub fn batch_force_exec() -> bool {
    host::with_env(c"CPPGM_BATCH_EXEC", |value| match value {
        Some(value) if !value.to_bytes().is_empty() => value.to_bytes() != b"0",
        _ => false,
    })
}

pub fn child_setup_failure(status: i32, error_fd: i32) -> ! {
    if error_fd >= 0 {
        let failed = [1u8];
        host::write_fd(error_fd, &failed);
    }
    host::_exit(status);
}

pub fn execute_child(
    argv: &ProcessArguments<'_>,
    (stdin_file, stdout_file, stderr_file): (&ByteString, &ByteString, &ByteString),
    use_real_main: bool,
    env_overrides: &EnvOverrides,
    (setup_failure, error_fd): (i32, i32),
    (cin, cout, cerr, clog_state): (
        &mut StandardInput,
        &mut dyn OutputStream,
        &mut StandardError<'_>,
        &mut u8,
    ),
    real_main: RealMain,
) -> Result<i32, StringError> {
    if open_redirect_fd(0, stdin_file, 0, 0) < 0 {
        child_setup_failure(setup_failure, error_fd);
    }
    if stdout_file.as_bytes() != b"-"
        && !stdout_file.is_empty()
        && stdout_file.as_bytes() == stderr_file.as_bytes()
    {
        let fd = host::open_path(stdout_file.as_bytes_with_nul(), 1 | 64 | 512, 0o666u32);
        if fd < 0 {
            host::perror_terminated(stdout_file.as_bytes_with_nul());
            child_setup_failure(setup_failure, error_fd);
        }
        if host::dup2_fd(fd, 1) < 0 || host::dup2_fd(fd, 2) < 0 {
            host::perror_cstr(c"dup2");
            host::close_fd(fd);
            child_setup_failure(setup_failure, error_fd);
        }
        host::close_fd(fd);
    } else {
        if open_redirect_fd(1, stdout_file, 1 | 64 | 512, 0o666) < 0
            || open_redirect_fd(2, stderr_file, 1 | 64 | 512, 0o666) < 0
        {
            child_setup_failure(setup_failure, error_fd);
        }
    }
    for env_override_entry in env_overrides.iter() {
        if host::set_env_terminated(
            env_override_entry.key.as_bytes_with_nul(),
            env_override_entry.value.as_bytes_with_nul(),
            1,
        ) != 0
        {
            child_setup_failure(setup_failure, error_fd);
        }
    }
    if use_real_main {
        crate::compat::cpp_try!(close_cloexec_descriptors());
        reset_caught_signal_dispositions();
        clear_standard_stream_state(cin, cout, cerr, clog_state);
        let ret = run_real_main(argv, cin, cout, cerr, real_main);
        host::flush_all_streams();
        host::exit(ret);
    }
    host::exec_and_perror(argv);
    child_setup_failure(
        if host::errno() == 2 {
            127
        } else {
            setup_failure
        },
        error_fd,
    )
}

pub fn run_with_timeout(
    argv: &ProcessArguments<'_>,
    (stdin_file, stdout_file, stderr_file): (&ByteString, &ByteString, &ByteString),
    timeout_ms: i32,
    use_real_main: bool,
    env_overrides: &EnvOverrides,
    (cin, cout, cerr, clog_state): (
        &mut StandardInput,
        &mut dyn OutputStream,
        &mut StandardError<'_>,
        &mut u8,
    ),
    real_main: RealMain,
) -> Result<i32, StringError> {
    host::flush_all_streams();
    cout.flush();
    let mut blocked = [0; 16];
    let mut previous = [0; 16];
    host::empty_signal_set(&mut blocked);
    host::add_signal(&mut blocked, 2);
    host::add_signal(&mut blocked, 15);
    host::signal_mask(0, Some(&blocked), Some(&mut previous));
    let pid = host::fork_process();
    if pid < 0 {
        host::signal_mask(2, Some(&previous), None);
        host::perror_cstr(c"fork");
        return Ok(1);
    }
    if pid == 0 {
        host::setpgid(0, 0);
        reset_caught_signal_dispositions();
        host::signal_mask(2, Some(&previous), None);
        crate::compat::cpp_try!(execute_child(
            argv,
            (stdin_file, stdout_file, stderr_file),
            use_real_main,
            env_overrides,
            (1, -1),
            (cin, cout, cerr, clog_state),
            real_main,
        ));
    } else {
        host::setpgid(pid, pid);
    }
    active_child.store(pid, Ordering::Relaxed);
    host::signal_mask(2, Some(&previous), None);
    let mut status = 0;
    let reap = reap_child(pid, &mut status, timeout_ms);
    if reap > 0 {
        host::kill(-pid, 9);
        active_child.store(0, Ordering::Relaxed);
        if status & 0x7f == 0 {
            return Ok((status >> 8) & 0xff);
        }
        if (((status & 0x7f) + 1) as i8) >> 1 > 0 {
            return Ok(128 + (status & 0x7f));
        }
        return Ok(1);
    }
    if reap < 0 {
        host::kill(-pid, 9);
        active_child.store(0, Ordering::Relaxed);
        host::perror_cstr(c"waitpid");
        return Ok(1);
    }
    host::kill(-pid, 15);
    if !wait_for_pid_exit(pid, &mut status, 200) {
        host::kill(-pid, 9);
        host::wait_pid(pid, Some(&mut status), 0);
    }
    host::kill(-pid, 9);
    active_child.store(0, Ordering::Relaxed);
    Ok(124)
}

pub fn monotonic_ms() -> f64 {
    let mut ts = host::Timespec { sec: 0, nsec: 0 };
    if host::clock_time(1, &mut ts) != 0 {
        return 0.0;
    }
    ts.sec as f64 * 1000.0 + ts.nsec as f64 / 1000000.0
}

pub fn reap_child(pid: i32, status: &mut i32, timeout_ms: i32) -> i32 {
    if timeout_ms <= 0 {
        return 0;
    }
    #[cfg(target_os = "linux")]
    {
        let pidfd = host::pidfd_open(pid) as i32;
        if pidfd >= 0 {
            let mut remaining_ms = timeout_ms;
            let mut outcome = 0;
            while remaining_ms > 0 {
                let started_ms = monotonic_ms();
                let mut pfd = host::Pollfd {
                    fd: pidfd,
                    events: 1,
                    revents: 0,
                };
                let ready = host::poll_fds(std::slice::from_mut(&mut pfd), remaining_ms);
                if ready > 0 {
                    outcome = 1;
                    break;
                }
                if ready == 0 {
                    break;
                }
                if host::errno() != 4 {
                    outcome = -1;
                    break;
                }
                let elapsed_ms = (monotonic_ms() - started_ms) as i32;
                remaining_ms -= if elapsed_ms > 0 { elapsed_ms } else { 1 };
            }
            host::close_fd(pidfd);
            if outcome > 0 {
                return if host::wait_pid(pid, Some(status), 0) == pid {
                    1
                } else {
                    -1
                };
            }
            return outcome;
        }
    }
    let mut remaining_us = timeout_ms as i64 * 1000;
    let mut sleep_us = 50;
    while remaining_us > 0 {
        let res = host::wait_pid(pid, Some(status), 1);
        if res == pid {
            return 1;
        }
        if res < 0 {
            return -1;
        }
        let nap_us = if (sleep_us as i64) < remaining_us {
            sleep_us as i64
        } else {
            remaining_us
        };
        host::usleep(nap_us as u32);
        remaining_us -= nap_us;
        if sleep_us < 2000 {
            sleep_us *= 2;
        }
    }
    0
}

pub fn wait_for_pid_exit(pid: i32, status: &mut i32, mut wait_ms: i32) -> bool {
    while wait_ms > 0 {
        let res = host::wait_pid(pid, Some(status), 1);
        if res == pid {
            return true;
        }
        if res < 0 {
            return false;
        }
        host::usleep(10000);
        wait_ms -= 10;
    }
    false
}

pub fn open_redirect_fd(target_fd: i32, path: &ByteString, flags: i32, mode: u32) -> i32 {
    if path.as_bytes() == b"-" || path.is_empty() {
        return 0;
    }
    let fd = host::open_path(path.as_bytes_with_nul(), flags, mode);
    if fd < 0 {
        host::perror_terminated(path.as_bytes_with_nul());
        return -1;
    }
    if host::dup2_fd(fd, target_fd) < 0 {
        host::perror_cstr(c"dup2");
        host::close_fd(fd);
        return -1;
    }
    host::close_fd(fd);
    0
}

pub fn parse_env_overrides(encoded: &ByteString) -> Result<EnvOverrides, StringError> {
    let mut env = Vec::new();
    let mut start = 0;
    while start < encoded.len() {
        let end = encoded.as_bytes()[start..]
            .iter()
            .position(|&b| b == b';')
            .map(|n| start + n);
        let entry = crate::compat::cpp_try!(ByteString::from_bytes(
            &encoded.as_bytes()[start..end.unwrap_or(encoded.len())],
        ));
        let eq = entry.as_bytes().iter().position(|&b| b == b'=');
        if let Some(eq) = eq
            && eq != 0
        {
            let name = crate::compat::cpp_try!(ByteString::from_bytes(&entry.as_bytes()[..eq],));
            let value =
                crate::compat::cpp_try!(ByteString::from_bytes(&entry.as_bytes()[eq + 1..],));
            crate::compat::cpp_try!(
                vector::push(&mut env, EnvOverride { key: name, value })
                    .map_err(StringError::Allocation)
            );
        }
        let Some(end) = end else {
            break;
        };
        start = end + 1;
    }
    Ok(env)
}

// Fields with destructors are reversed to preserve C++ reverse member cleanup.
pub struct ExecRequest {
    pub env: EnvOverrides,
    pub args: Vec<ByteString>,
    pub error: ByteString,
    pub output: ByteString,
    pub input: ByteString,
    pub wall_ms: u64,
    pub cpu_seconds: u64,
    pub rss_bytes: u64,
    pub file_bytes: u64,
}

impl Default for ExecRequest {
    fn default() -> Self {
        Self {
            input: ByteString::new(),
            output: ByteString::new(),
            error: ByteString::new(),
            args: Vec::new(),
            env: Vec::new(),
            wall_ms: 0,
            cpu_seconds: 0,
            rss_bytes: 0,
            file_bytes: 0,
        }
    }
}

pub fn exec_number(text: &ByteString, value: &mut u64) -> bool {
    *value = 0;
    if text.is_empty() {
        return false;
    }
    for &c in text.as_bytes() {
        if !c.is_ascii_digit() || *value > (u64::MAX - u64::from(c - b'0')) / 10 {
            return false;
        }
        *value = value
            .wrapping_mul(10)
            .wrapping_add(u64::from(c))
            .wrapping_sub(u64::from(b'0'));
    }
    true
}

pub fn exec_bytes(encoded: &ByteString, value: &mut ByteString) -> Result<bool, StringError> {
    if !encoded.len().is_multiple_of(2) {
        return Ok(false);
    }
    value.erase_suffix(0);
    for i in (0..encoded.len()).step_by(2) {
        let mut byte = 0u32;
        for j in i..i + 2 {
            let c = encoded.as_bytes()[j];
            if !(c.is_ascii_digit() || (b'a'..=b'f').contains(&c)) {
                return Ok(false);
            }
            byte = byte * 16 + u32::from(if c <= b'9' { c - b'0' } else { c - b'a' + 10 });
        }
        if byte == 0 {
            return Ok(false);
        }
        crate::compat::cpp_try!(value.push_back(byte as u8));
    }
    Ok(true)
}

pub fn parse_exec_request(
    line: &ByteString,
    request: &mut ExecRequest,
) -> Result<bool, StringError> {
    let f = crate::compat::cpp_try!(split_tab_fields(line));
    let (mut argc, mut envc) = (0u64, 0u64);
    if f.len() < 11
        || f[0].as_bytes() != b"exec-v1"
        || !exec_number(&f[1], &mut request.wall_ms)
        || !exec_number(&f[2], &mut request.cpu_seconds)
        || !exec_number(&f[3], &mut request.rss_bytes)
        || !exec_number(&f[4], &mut request.file_bytes)
        || request.wall_ms == 0
        || request.wall_ms > i32::MAX as u64
        || request.cpu_seconds == 0
        || request.cpu_seconds > i32::MAX as u64
        || request.rss_bytes == 0
        || request.rss_bytes > (1u64 << 50)
        || request.file_bytes == 0
        || request.file_bytes > (1u64 << 50)
        || !crate::compat::cpp_try!(exec_bytes(&f[5], &mut request.input))
        || !crate::compat::cpp_try!(exec_bytes(&f[6], &mut request.output))
        || !crate::compat::cpp_try!(exec_bytes(&f[7], &mut request.error))
        || !exec_number(&f[8], &mut argc)
        || argc == 0
        || argc > 4096
        || (f.len() as u64) < 10 + argc
        || !exec_number(&f[(9 + argc) as usize], &mut envc)
        || envc > 4096
        || f.len() as u64 != 10 + argc + 2 * envc
    {
        return Ok(false);
    }
    if request.input.is_empty()
        || request.input.as_bytes() == b"-"
        || request.output.is_empty()
        || request.output.as_bytes() == b"-"
        || request.error.is_empty()
        || request.error.as_bytes() == b"-"
    {
        return Ok(false);
    }
    for i in 0..argc as usize {
        let mut value = ByteString::new();
        if !crate::compat::cpp_try!(exec_bytes(&f[9 + i], &mut value))
            || (i == 0 && value.is_empty())
        {
            return Ok(false);
        }
        // C++ pushes an lvalue string: copy before releasing the local owner.
        crate::compat::cpp_try!(vector::push_string_copy(&mut request.args, &value));
    }
    for i in 0..envc as usize {
        let mut key = ByteString::new();
        let mut value = ByteString::new();
        if !crate::compat::cpp_try!(exec_bytes(&f[10 + argc as usize + 2 * i], &mut key))
            || !crate::compat::cpp_try!(exec_bytes(&f[11 + argc as usize + 2 * i], &mut value))
            || key.is_empty()
            || key.as_bytes().contains(&b'=')
        {
            return Ok(false);
        }
        let pair = EnvOverride {
            key: crate::compat::cpp_try!(ByteString::from_bytes(key.as_bytes())),
            value: crate::compat::cpp_try!(ByteString::from_bytes(value.as_bytes())),
        };
        crate::compat::cpp_try!(
            vector::push(&mut request.env, pair).map_err(StringError::Allocation)
        );
    }
    Ok(true)
}

pub fn set_child_limit(resource: i32, value: u64) -> bool {
    let mut old_limit = host::Rlimit {
        current: 0,
        maximum: 0,
    };
    if host::get_limit(resource, &mut old_limit) != 0 {
        return false;
    }
    let mut limit = host::Rlimit {
        current: value,
        maximum: 0,
    };
    if old_limit.maximum != u64::MAX && limit.current > old_limit.maximum {
        limit.current = old_limit.maximum;
    }
    limit.maximum = limit.current;
    host::set_limit(resource, &limit) == 0
}

pub fn group_resident_bytes(group: i32, bytes: &mut u64) -> Result<bool, StringError> {
    *bytes = 0;
    let Some(mut dir) = host::Directory::open(c"/proc") else {
        return Ok(false);
    };
    let mut ok = true;
    let page_size = host::sysconf(30);
    // The C++ for-loop increment (readdir) runs after body-local owners drop.
    while let Some(entry) = dir.next_entry() {
        'iteration: {
            let name = entry.name_cstr();
            let (pid, end) = parse_decimal(name);
            if name.to_bytes().is_empty()
                || name.to_bytes_with_nul()[end] != 0
                || pid <= 0
                || host::getpgid(pid as i32) != group
            {
                break 'iteration;
            }
            let mut path = crate::compat::cpp_try!(ByteString::from_bytes(b"/proc/"));
            crate::compat::cpp_try!(path.append(name.to_bytes()));
            crate::compat::cpp_try!(path.append(b"/statm"));
            let Some(mut stream) = Stream::open_terminated(path.as_bytes_with_nul(), c"r") else {
                ok = ok && (host::errno() == 2 || host::errno() == 3);
                break 'iteration;
            };
            let (fields, _, resident_pages) = stream.scan_two_u64();
            stream.close();
            if fields == 2 && page_size > 0 {
                *bytes = bytes.wrapping_add(resident_pages.wrapping_mul(page_size as u64));
            } else if host::getpgid(pid as i32) == group {
                ok = false;
            }
        }
    }
    dir.close();
    Ok(ok)
}

pub struct ExecOutcome {
    pub status: i32,
    pub kind: &'static [u8],
}

pub fn captured_limit(request: &ExecRequest) -> Result<bool, StringError> {
    // The source initializer_list copies output then error, even for equal paths.
    let output = crate::compat::cpp_try!(ByteString::from_bytes(request.output.as_bytes()));
    let error = crate::compat::cpp_try!(ByteString::from_bytes(request.error.as_bytes()));
    for path in [&output, &error] {
        if let Some(info) =
            crate::compat::file_input::stat_path(crate::compat::file_input::path_prefix(path))
            && info.size as u64 >= request.file_bytes
        {
            return Ok(true);
        }
    }
    Ok(false)
}

pub extern "C" fn exec_child_finished(_: i32) {}

pub struct ExecChildWake {
    previous_action: host::Sigaction,
    previous_mask: [u64; 16],
    ready: bool,
}
impl Default for ExecChildWake {
    fn default() -> Self {
        Self::new()
    }
}

impl ExecChildWake {
    pub fn new() -> Self {
        let mut result = Self {
            previous_action: host::Sigaction {
                handler: 0,
                mask: [0; 16],
                flags: 0,
                restorer: 0,
            },
            previous_mask: [0; 16],
            ready: false,
        };
        let mut blocked = [0; 16];
        host::empty_signal_set(&mut blocked);
        host::add_signal(&mut blocked, 17);
        if host::signal_mask(0, Some(&blocked), Some(&mut result.previous_mask)) != 0 {
            return result;
        }
        if host::install_signal_handler(
            17,
            exec_child_finished,
            1,
            Some(&mut result.previous_action),
        ) == 0
        {
            result.ready = true;
        } else {
            host::signal_mask(2, Some(&result.previous_mask), None);
        }
        result
    }
    pub fn wait(&mut self) {
        let delay = host::Timespec {
            sec: 0,
            nsec: 10000000,
        };
        host::pselect_sleep_opt(&delay, self.ready.then_some(&self.previous_mask));
    }
}
impl Drop for ExecChildWake {
    fn drop(&mut self) {
        if self.ready {
            host::restore_signal_action(17, &self.previous_action);
            host::signal_mask(2, Some(&self.previous_mask), None);
        }
    }
}

pub fn supervise_exec(
    pid: i32,
    request: &ExecRequest,
    setup_fd: i32,
) -> Result<ExecOutcome, StringError> {
    let mut wake = ExecChildWake::new();
    let deadline = monotonic_ms() + request.wall_ms as f64;
    let mut status = 0;
    let mut started = false;
    loop {
        let mut usage = host::Rusage::default();
        let (waited, wait_error) = {
            let n = host::wait_pid_usage(pid, &mut status, 1, &mut usage);
            (n, host::errno())
        };
        if !started {
            let mut failed = [0u8];
            let setup = host::read_fd(setup_fd, &mut failed);
            if setup > 0 {
                return Ok(ExecOutcome {
                    status: 125,
                    kind: b"setup",
                });
            }
            if setup < 0 && host::errno() != 11 && host::errno() != 4 {
                return Ok(ExecOutcome {
                    status: 125,
                    kind: b"supervision",
                });
            }
            started = setup == 0;
        }
        if waited == pid {
            let peak = (usage.maxrss as u64).wrapping_mul(1024);
            if peak > request.rss_bytes {
                return Ok(ExecOutcome {
                    status: 125,
                    kind: b"memory",
                });
            }
            if (started && crate::compat::cpp_try!(captured_limit(request)))
                || ((((status & 0x7f) + 1) as i8) >> 1 > 0 && (status & 0x7f) == 25)
            {
                return Ok(ExecOutcome {
                    status: 125,
                    kind: b"output",
                });
            }
            if (((status & 0x7f) + 1) as i8) >> 1 > 0 {
                return Ok(ExecOutcome {
                    status: status & 0x7f,
                    kind: b"signal",
                });
            }
            return Ok(ExecOutcome {
                status: (status >> 8) & 0xff,
                kind: b"exit",
            });
        }
        if waited < 0 && wait_error != 4 {
            return Ok(ExecOutcome {
                status: 125,
                kind: b"supervision",
            });
        }
        if monotonic_ms() >= deadline {
            return Ok(ExecOutcome {
                status: 124,
                kind: b"timeout",
            });
        }
        let mut resident = 0;
        if !crate::compat::cpp_try!(group_resident_bytes(pid, &mut resident)) {
            return Ok(ExecOutcome {
                status: 125,
                kind: b"supervision",
            });
        }
        if resident > request.rss_bytes {
            return Ok(ExecOutcome {
                status: 125,
                kind: b"memory",
            });
        }
        if started && crate::compat::cpp_try!(captured_limit(request)) {
            return Ok(ExecOutcome {
                status: 125,
                kind: b"output",
            });
        }
        wake.wait();
    }
}

pub fn run_exec_request(
    request: &ExecRequest,
    cin: &mut StandardInput,
    cout: &mut dyn OutputStream,
    cerr: &mut StandardError<'_>,
    clog_state: &mut u8,
    real_main: RealMain,
) -> Result<ExecOutcome, StringError> {
    let mut setup_pipe = [0; 2];
    if host::new_pipe(&mut setup_pipe) != 0 {
        return Ok(ExecOutcome {
            status: 125,
            kind: b"setup",
        });
    }
    if host::fcntl_setfd(setup_pipe[0], 1) < 0
        || host::fcntl_setfd(setup_pipe[1], 1) < 0
        || host::fcntl_setfl(setup_pipe[0], 2048) < 0
    {
        host::close_fd(setup_pipe[0]);
        host::close_fd(setup_pipe[1]);
        return Ok(ExecOutcome {
            status: 125,
            kind: b"setup",
        });
    }
    let mut args = host::TerminatedArgv::new();
    for arg in &request.args {
        crate::compat::cpp_try!(
            args.push_terminated(arg.as_bytes_with_nul())
                .map_err(|_| StringError::Allocation(BadAlloc))
        );
    }
    let args = crate::compat::cpp_try!(args.finish().map_err(|_| BadAlloc));
    let mut blocked = [0; 16];
    let mut previous = [0; 16];
    host::flush_all_streams();
    host::empty_signal_set(&mut blocked);
    host::add_signal(&mut blocked, 2);
    host::add_signal(&mut blocked, 15);
    host::signal_mask(0, Some(&blocked), Some(&mut previous));
    let pid = host::fork_process();
    if pid == 0 {
        host::close_fd(setup_pipe[0]);
        // Only the child creates the group. Concurrent setpgid calls from
        // both sides of fork can fail with EPERM on macOS.
        if host::setpgid(0, 0) != 0 {
            child_setup_failure(125, setup_pipe[1]);
        }
        reset_caught_signal_dispositions();
        host::signal_mask(2, Some(&previous), None);
        if !set_child_limit(0, request.cpu_seconds)
            || !set_child_limit(1, request.file_bytes)
            || !set_child_limit(4, 0)
        {
            child_setup_failure(125, setup_pipe[1]);
        }
        let argv = args.as_process_arguments();
        crate::compat::cpp_try!(execute_child(
            &argv,
            (&request.input, &request.output, &request.error),
            false,
            &request.env,
            (125, setup_pipe[1]),
            (cin, cout, cerr, clog_state),
            real_main
        ));
    }
    host::close_fd(setup_pipe[1]);
    if pid > 0 {
        active_child.store(pid, Ordering::Relaxed);
    }
    host::signal_mask(2, Some(&previous), None);
    if pid < 0 {
        host::close_fd(setup_pipe[0]);
        return Ok(ExecOutcome {
            status: 125,
            kind: b"setup",
        });
    }
    let outcome = crate::compat::cpp_try!(supervise_exec(pid, request, setup_pipe[0]));
    kill_child_group(pid);
    while host::wait_pid(pid, None, 0) < 0 && host::errno() == 4 {}
    active_child.store(0, Ordering::Relaxed);
    host::close_fd(setup_pipe[0]);
    Ok(outcome)
}

pub fn run_exec_stdin(
    cin: &mut StandardInput,
    cout: &mut dyn OutputStream,
    cerr: &mut StandardError<'_>,
    clog_state: &mut u8,
    real_main: RealMain,
) -> Result<i32, StringError> {
    install_worker_cancellation();
    let mut line = ByteString::new();
    loop {
        line.erase_suffix(0);
        let mut overlong = false;
        let mut c = 0;
        while cin.get(&mut c, cout) && c != b'\n' {
            if line.len() < 4 * 1024 * 1024 {
                crate::compat::cpp_try!(line.push_back(c));
            } else {
                overlong = true;
            }
        }
        if line.is_empty() && cin.rdstate() & 5 != 0 {
            return Ok(0);
        }
        let mut request = ExecRequest::default();
        let outcome =
            if !overlong && crate::compat::cpp_try!(parse_exec_request(&line, &mut request)) {
                crate::compat::cpp_try!(run_exec_request(
                    &request, cin, cout, cerr, clog_state, real_main
                ))
            } else {
                ExecOutcome {
                    status: 125,
                    kind: b"protocol",
                }
            };
        cout.insert_bytes(b"exec-v1\t");
        cout.insert_size(outcome.status as usize);
        cout.insert_char(b'\t');
        cout.insert_bytes(outcome.kind);
        cout.insert_char(b'\n');
        cout.flush();
    }
}

pub fn batch_base_args(argv: &ProcessArguments<'_>) -> Result<Vec<ByteString>, StringError> {
    let mut base_args = Vec::new();
    for i in 0..argv.arguments.len() {
        if crate::compat::cpp_try!(ByteString::from_bytes(argv.arguments.get(i).to_bytes(),))
            .as_bytes()
            == b"--batch-stdin"
        {
            continue;
        }
        crate::compat::cpp_try!(
            vector::push(
                &mut base_args,
                crate::compat::cpp_try!(ByteString::from_bytes(argv.arguments.get(i).to_bytes(),)),
            )
            .map_err(StringError::Allocation)
        );
    }
    if base_args.is_empty() {
        crate::compat::cpp_try!(
            vector::push(
                &mut base_args,
                crate::compat::cpp_try!(ByteString::from_bytes(b"__SELF__")),
            )
            .map_err(StringError::Allocation)
        );
    }
    Ok(base_args)
}

pub fn run_batch_stdin(
    argv: &ProcessArguments<'_>,
    cin: &mut StandardInput,
    cout: &mut dyn OutputStream,
    cerr: &mut StandardError<'_>,
    clog_state: &mut u8,
    real_main: RealMain,
) -> Result<i32, StringError> {
    install_worker_cancellation();
    let base_args = crate::compat::cpp_try!(batch_base_args(argv));
    let run_wrapped_in_process = !batch_force_exec();
    let mut line = ByteString::new();
    while cin.getline(&mut line, cout) {
        chomp_cr(&mut line);
        if line.is_empty() {
            continue;
        }
        let mut status = 1;
        let fields = crate::compat::cpp_try!(split_tab_fields(&line));
        if fields.len() == 3 {
            let mut args = crate::compat::cpp_try!(vector::copy_strings(&base_args));
            crate::compat::cpp_try!(
                vector::push(
                    &mut args,
                    crate::compat::cpp_try!(ByteString::from_bytes(b"-o")),
                )
                .map_err(StringError::Allocation)
            );
            crate::compat::cpp_try!(vector::push_string_copy(&mut args, &fields[0]));
            crate::compat::cpp_try!(vector::push_string_copy(&mut args, &fields[2]));
            let mut argv = host::TerminatedArgv::new();
            for arg_entry in args.iter() {
                crate::compat::cpp_try!(
                    argv.push_terminated(arg_entry.as_bytes_with_nul())
                        .map_err(|_| StringError::Allocation(BadAlloc))
                );
            }
            let argv_owned = crate::compat::cpp_try!(argv.finish().map_err(|_| BadAlloc));
            let argv = argv_owned.as_process_arguments();
            status = crate::compat::cpp_try!(run_with_timeout(
                &argv,
                (
                    &crate::compat::cpp_try!(ByteString::from_bytes(b"-")),
                    &fields[1],
                    &fields[1]
                ),
                get_text_batch_timeout_ms(),
                true,
                &Vec::new(),
                (cin, cout, cerr, clog_state),
                real_main,
            ));
        } else if fields.len() >= 5 {
            let env_overrides = crate::compat::cpp_try!(parse_env_overrides(&fields[3]));
            let mut args = crate::compat::cpp_try!(vector::copy_strings(&base_args));
            for field_entry in fields.iter().skip(4) {
                crate::compat::cpp_try!(vector::push_string_copy(&mut args, field_entry));
            }
            let mut argv = host::TerminatedArgv::new();
            for arg_entry in args.iter() {
                crate::compat::cpp_try!(
                    argv.push_terminated(arg_entry.as_bytes_with_nul())
                        .map_err(|_| StringError::Allocation(BadAlloc))
                );
            }
            let argv_owned = crate::compat::cpp_try!(argv.finish().map_err(|_| BadAlloc));
            if argv_owned.raw_len() >= 2 {
                let argv = argv_owned.as_process_arguments();
                status = crate::compat::cpp_try!(run_with_timeout(
                    &argv,
                    (&fields[2], &fields[0], &fields[1]),
                    get_batch_timeout_override_ms(&env_overrides, get_build_batch_timeout_ms()),
                    run_wrapped_in_process,
                    &env_overrides,
                    (cin, cout, cerr, clog_state),
                    real_main,
                ));
            }
        } else if fields.len() == 4 {
            let env_overrides = crate::compat::cpp_try!(parse_env_overrides(&fields[3]));
            let mut argv = host::TerminatedArgv::new();
            for base_arg_entry in base_args.iter() {
                crate::compat::cpp_try!(
                    argv.push_terminated(base_arg_entry.as_bytes_with_nul())
                        .map_err(|_| StringError::Allocation(BadAlloc))
                );
            }
            let argv_owned = crate::compat::cpp_try!(argv.finish().map_err(|_| BadAlloc));
            let argv = argv_owned.as_process_arguments();
            status = crate::compat::cpp_try!(run_with_timeout(
                &argv,
                (&fields[2], &fields[0], &fields[1]),
                get_batch_timeout_override_ms(&env_overrides, get_text_batch_timeout_ms()),
                true,
                &env_overrides,
                (cin, cout, cerr, clog_state),
                real_main,
            ));
        }
        cout.insert_size(status as usize);
        cout.insert_char(b'\n');
        cout.flush();
    }
    Ok(0)
}

pub fn main(
    argv: &ProcessArguments<'_>,
    cin: &mut StandardInput,
    cout: &mut dyn OutputStream,
    cerr: &mut StandardError<'_>,
    clog_state: &mut u8,
    real_main: RealMain,
) -> Result<i32, StringError> {
    #[cfg(target_os = "wasi")]
    let _ = clog_state;
    // WASI commands have no fork/exec or process groups. The browser starts one command per invocation.
    #[cfg(not(target_os = "wasi"))]
    if host::with_env(c"WRAPPED_BATCH_STDIN", |value| value.is_some()) {
        if argv.arguments.len() == 2
            && crate::compat::cpp_try!(ByteString::from_bytes(argv.arguments.get(1).to_bytes()))
                .as_bytes()
                == b"--batch-exec-v1"
        {
            return run_exec_stdin(cin, cout, cerr, clog_state, real_main);
        }
        for i in 1..argv.arguments.len() {
            if crate::compat::cpp_try!(ByteString::from_bytes(argv.arguments.get(i).to_bytes(),))
                .as_bytes()
                == b"--batch-stdin"
            {
                return run_batch_stdin(argv, cin, cout, cerr, clog_state, real_main);
            }
        }
    }
    Ok(run_real_main(argv, cin, cout, cerr, real_main))
}
