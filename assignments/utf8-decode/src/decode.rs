use crate::{Utf8DecodeStatus, Utf8Decoded};

pub fn DecodeUtf8(bytes: &[u8], available: usize) -> Utf8Decoded {
    let _ = (bytes, available);
    Utf8Decoded {
        status: Utf8DecodeStatus::Truncated,
        code_point: 0,
        length: 0,
    }
}
