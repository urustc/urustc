//! Host directory discovery and build-captured command arguments.
use super::byte_string::ByteString;
pub fn read_link(path: &ByteString, target: &mut [u8]) -> isize {
    super::host_file::read_link(super::file_input::path_prefix(path), target)
}

/// Recover the build generator's shellwords array from the protected capture
/// of its input spelling. Each word ends in NUL, including an empty word.
pub const fn shellwords<const N: usize>(text: &[u8]) -> ([u8; N], usize) {
    let mut words = [0; N];
    let (mut input, mut output) = (0, 0);
    let mut quote = 0;
    let mut started = false;
    while input < text.len() {
        let byte = text[input];
        input += 1;
        if byte == b'\\' {
            if input == text.len() {
                return (words, 0);
            }
            if quote == b'\'' {
                words[output] = byte;
                output += 1;
            }
            words[output] = text[input];
            output += 1;
            input += 1;
            started = true;
        } else if byte == quote && quote != 0 {
            quote = 0;
        } else if quote == 0 && (byte == b'\'' || byte == b'"') {
            quote = byte;
            started = true;
        } else if quote == 0 && (byte == b' ' || byte >= b'\t' && byte <= b'\r') {
            if started {
                output += 1;
                started = false;
            }
        } else {
            words[output] = byte;
            output += 1;
            started = true;
        }
    }
    if quote != 0 {
        return (words, 0);
    }
    (words, output + started as usize)
}
