// (C) 2013 CPPGM Foundation www.cppgm.org. See NOTICE.
//! Translation of dev/src/driver/host_link.cpp.
use super::host_link_h::{HostLinkArgument, HostLinkObjects, HostLinkOptions};
use super::target_h::Target;
use crate::compat::{byte_string::ByteString, vector};
use crate::failure::Failure;

#[cfg(any(target_os = "linux", target_os = "macos"))]
use {
    super::{target_h::host_target, tool_errors_h::InputOutputError},
    crate::compat::{decimal, exception::RuntimeError, file_input::path_prefix, process, stdio},
    std::io,
};

pub fn parse_host_link_option(
    args: &[ByteString],
    index: &mut usize,
    input_count: usize,
    options: Option<&mut HostLinkOptions>,
) -> Result<bool, Failure> {
    let arg = &args[*index];
    let spelling = arg.as_bytes();
    if spelling == b"--internal-link" {
        if let Some(options) = options {
            options.internal = true;
        }
        return Ok(true);
    }
    let operand = spelling == b"-Xlinker";
    let pie = spelling == b"-pie" || spelling == b"-no-pie";
    let shared = spelling == b"-shared";
    if !operand
        && !pie
        && !shared
        && spelling != b"-static"
        && !spelling.starts_with(b"-Wl,")
        && !spelling.starts_with(b"-fuse-ld=")
    {
        return Ok(false);
    }
    if operand && *index + 1 == args.len() {
        return Err(Failure::invocation(b"missing argument after -Xlinker")?);
    }
    if let Some(options) = options {
        if pie {
            options.pie = if spelling == b"-pie" { 1 } else { -1 };
        }
        options.shared |= shared;
        vector::push(
            &mut options.arguments,
            HostLinkArgument {
                before_input: input_count,
                value: ByteString::from_bytes(spelling)?,
            },
        )?;
        if operand {
            vector::push(
                &mut options.arguments,
                HostLinkArgument {
                    before_input: input_count,
                    value: ByteString::from_bytes(args[*index + 1].as_bytes())?,
                },
            )?;
        }
    }
    *index += usize::from(operand);
    Ok(true)
}

pub fn host_link_available(target: Target) -> bool {
    #[cfg(any(target_os = "linux", target_os = "macos"))]
    {
        target == host_target()
    }
    #[cfg(not(any(target_os = "linux", target_os = "macos")))]
    {
        let _ = target;
        false
    }
}

pub fn run_host_linker(command: &[ByteString]) -> Result<i32, Failure> {
    #[cfg(any(target_os = "linux", target_os = "macos"))]
    {
        let mut child = process::HostLinkCommand::new(command)?;
        let pid = child.start();
        if pid < 0 {
            let errno = io::Error::last_os_error().raw_os_error().unwrap();
            let mut message =
                ByteString::concat(b"cannot start host link driver ", command[0].as_bytes())?;
            message.append(b": ")?;
            process::append_host_error(&mut message, errno)?;
            return Err(Failure::Io(InputOutputError(RuntimeError::new(
                message.as_bytes(),
            )?)));
        }
        let mut status = 0;
        loop {
            if process::wait_pid(pid, Some(&mut status), 0) >= 0 {
                break;
            }
            let errno = io::Error::last_os_error().raw_os_error().unwrap();
            if errno != 4 {
                let error = process::host_error_string(errno)?;
                let message =
                    ByteString::concat(b"cannot wait for host link driver: ", error.as_bytes())?;
                return Err(Failure::Io(InputOutputError(RuntimeError::new(
                    message.as_bytes(),
                )?)));
            }
        }
        Ok(if status & 0x7f == 0 {
            (status >> 8) & 0xff
        } else {
            1
        })
    }
    #[cfg(not(any(target_os = "linux", target_os = "macos")))]
    {
        let _ = command;
        Err(Failure::invocation(
            b"host linking is unavailable on this platform",
        )?)
    }
}

impl Drop for HostLinkObjects {
    fn drop(&mut self) {
        #[cfg(any(target_os = "linux", target_os = "macos"))]
        {
            for path in &self.paths {
                stdio::remove_path(path_prefix(path));
            }
            if !self.directory.is_empty() {
                // Failures are ignored, as in the reference.
                process::remove_directory(path_prefix(&self.directory));
            }
        }
    }
}

impl HostLinkObjects {
    pub fn add(&mut self) -> Result<&ByteString, Failure> {
        #[cfg(any(target_os = "linux", target_os = "macos"))]
        {
            if self.directory.is_empty() {
                let mut name = *b"/tmp/cppgm-link-XXXXXX\0";
                if !process::make_temporary_directory(&mut name) {
                    let errno = io::Error::last_os_error().raw_os_error().unwrap();
                    let error = process::host_error_string(errno)?;
                    let message = ByteString::concat(
                        b"cannot create a host link directory: ",
                        error.as_bytes(),
                    )?;
                    return Err(Failure::Io(InputOutputError(RuntimeError::new(
                        message.as_bytes(),
                    )?)));
                }
                self.directory.assign(&name[..name.len() - 1])?;
            }
            let number = decimal::unsigned(self.paths.len() as u64)?;
            let mut path = ByteString::concat(self.directory.as_bytes(), b"/")?;
            path.append(number.as_bytes())?;
            path.append(b".o")?;
            vector::push(&mut self.paths, path)?;
            Ok(self.paths.last().unwrap())
        }
        #[cfg(not(any(target_os = "linux", target_os = "macos")))]
        Err(Failure::invocation(
            b"host linking is unavailable on this platform",
        )?)
    }
}
