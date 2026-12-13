//! Translation of dev/src/lowir/text_reader.cpp.
use super::lowir_program_h::Program;
use super::lowir_text_parser_cpp::Error;
use super::lowir_text_parser_h::Parser;
use super::lowir_text_reader_h::ReadStatistics;
use crate::compat::byte_string::{ByteString, StringError};
use crate::compat::file_input::path_prefix;
use crate::compat::{host_metrics, stdio};

fn read_file(path: &ByteString, buffer: &mut ByteString) -> Result<bool, StringError> {
    let Some(mut file) = stdio::Stream::open(path_prefix(path), c"rb") else {
        return Ok(false);
    };
    buffer.erase_suffix(0);
    if file.seek(0, 2) == 0 {
        let size = file.tell();
        if size > 0 {
            crate::compat::cpp_try!(buffer.reserve(size as usize));
        }
        file.rewind();
    }
    // As in C++, chunk is not initialized: fread stores every byte of the
    // prefix appended below and no other byte is ever read.
    crate::compat::cpp_try!(crate::compat::stream::with_read_chunk(
        |chunk| -> Result<(), StringError> {
            loop {
                let extracted = file.read(chunk);
                if extracted.is_empty() {
                    break;
                }
                crate::compat::cpp_try!(buffer.append(extracted));
            }
            Ok(())
        }
    ));
    let ok = file.error() == 0;
    // Like C++, string allocation exceptions above bypass fclose and leak it.
    file.close();
    Ok(ok)
}

pub fn read_program_files(
    program: &mut Program,
    paths: &[ByteString],
    error: &mut ByteString,
    statistics: Option<&mut ReadStatistics>,
) -> Result<bool, Error> {
    let mut ignored = ReadStatistics::new();
    let work = statistics.unwrap_or(&mut ignored);
    let start = host_metrics::steady_now();
    // Construction occurs outside the C++ Failure catch.
    let mut parser = crate::compat::cpp_try!(Parser::new(program));
    let mut buffer = ByteString::new();
    let result = (|| -> Result<bool, Error> {
        for path in paths {
            if !crate::compat::cpp_try!(read_file(path, &mut buffer)) {
                let message =
                    crate::compat::cpp_try!(ByteString::concat(b"cannot read ", path.as_bytes(),));
                *error = message;
                return Ok(false);
            }
            #[cfg(not(feature = "telemetry-off"))]
            {
                work.source_bytes = work.source_bytes.wrapping_add(buffer.len() as u64);
            }
            #[cfg(feature = "telemetry-off")]
            {
                work.source_bytes.add_value(buffer.len() as u64);
            }
            crate::compat::cpp_try!(parser.parse(program, buffer.as_bytes(), path));
        }
        let parsed = host_metrics::steady_now();
        let elapsed = parsed.wrapping_sub(start) as f64 / 1_000_000.0;
        #[cfg(not(feature = "telemetry-off"))]
        {
            work.parse_ms = elapsed;
        }
        #[cfg(feature = "telemetry-off")]
        {
            work.parse_ms.assign(elapsed);
        }
        crate::compat::cpp_try!(parser.finish(program));
        let elapsed = host_metrics::steady_now().wrapping_sub(parsed) as f64 / 1_000_000.0;
        #[cfg(not(feature = "telemetry-off"))]
        {
            work.validate_ms = elapsed;
        }
        #[cfg(feature = "telemetry-off")]
        {
            work.validate_ms.assign(elapsed);
        }
        Ok(true)
    })();
    match result {
        Err(Error::Failure(failure)) => {
            crate::compat::cpp_try!(error.assign(failure.message.as_bytes()));
            Ok(false)
        }
        other => other,
    }
}

pub fn read_program_text(
    program: &mut Program,
    text: &ByteString,
    source_name: &ByteString,
    error: &mut ByteString,
) -> Result<bool, Error> {
    let mut parser = crate::compat::cpp_try!(Parser::new(program));
    let result = (|| -> Result<(), Error> {
        crate::compat::cpp_try!(parser.parse(program, text.as_bytes(), source_name));
        crate::compat::cpp_try!(parser.finish(program));
        Ok(())
    })();
    match result {
        Err(Error::Failure(failure)) => {
            crate::compat::cpp_try!(error.assign(failure.message.as_bytes()));
            Ok(false)
        }
        Err(other) => Err(other),
        Ok(()) => Ok(true),
    }
}
