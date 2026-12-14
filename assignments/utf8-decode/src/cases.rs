use super::{DecodeUtf8, Utf8DecodeStatus as Status};

fn check(bytes: &[u8], available: usize, status: Status, scalar: u32, length: u32) {
    let actual = DecodeUtf8(bytes, available);
    assert_eq!(
        (actual.status, actual.code_point, actual.length),
        (status, scalar, length),
        "input {bytes:02x?}, available {available}"
    );
}

#[test]
fn all_unicode_scalars() {
    let mut bytes = [0; 4];
    for c in '\0'..=char::MAX {
        let n = c.encode_utf8(&mut bytes).len();
        check(&bytes, n, Status::Ok, c as u32, n as u32);
    }
}

#[test]
fn stop_after_one_scalar() {
    check(&[0, 0xff], 2, Status::Ok, 0, 1);
    check(&[0xc2, 0x80, 0xff], 3, Status::Ok, 128, 2);
}

#[test]
fn invalid_leads() {
    for lead in (0x80..=0xc1).chain(0xf5..=0xff) {
        check(&[lead], 1, Status::InvalidLeadingByte, 0, 0);
    }
}

#[test]
fn respect_the_visible_prefix() {
    for n in 1..4 {
        check(&[0xf0, 0x90, 0x80, 0x80], n, Status::Truncated, 0, 0);
    }
    check(&[0xe0, 0x80], 2, Status::Truncated, 0, 0);
    check(&[0xe2, 0x41], 1, Status::Truncated, 0, 0);
    check(&[0xe2, 0x41], 2, Status::InvalidContinuationByte, 0, 0);
}

#[test]
fn bad_continuations() {
    for offset in 1..4 {
        for bad in [0, 0x7f, 0xc0, 0xff] {
            let mut input = [0xf0, 0x90, 0x80, 0x80];
            input[offset] = bad;
            check(&input, 4, Status::InvalidContinuationByte, 0, 0);
        }
    }
}

#[test]
fn overlong_surrogates_and_out_of_range() {
    for input in [
        &[0xe0, 0x9f, 0xbf][..],
        &[0xed, 0xa0, 0x80],
        &[0xed, 0xbf, 0xbf],
        &[0xf0, 0x8f, 0xbf, 0xbf],
        &[0xf4, 0x90, 0x80, 0x80],
    ] {
        check(input, input.len(), Status::InvalidScalarValue, 0, 0);
    }
}
