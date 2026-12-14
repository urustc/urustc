// SPDX-License-Identifier: Apache-2.0

//! The read failure of a directory, through both read paths.
use crate::recorder::{record, trace};
use urc_common::compat::byte_string::{ByteString, StringError};
use urc_common::compat::file_input::{FileInput, FileReadFailure, IoErrorCategory, IoFailure};
use urc_common::compat::stream::InputStreamBuffer;

fn open_directory() -> FileInput {
    let path = ByteString::from_bytes(env!("CARGO_TARGET_TMPDIR").as_bytes()).unwrap();
    FileInput::open(&path)
        .unwrap()
        .expect("a directory opens for reading")
}

fn io(result: FileReadFailure) -> IoFailure {
    match result {
        FileReadFailure::Io(failure) => failure,
        other => panic!("expected an I/O failure, found {other:?}"),
    }
}

#[test]
fn a_bulk_read_of_a_directory() {
    let mut input = open_directory();
    let mut buffer = [0u8; 16];
    let (result, events) = record(None, || input.getn(&mut buffer));
    let failure = io(result.unwrap_err());
    assert_eq!(
        failure.what().to_bytes(),
        b"basic_filebuf::xsgetn error reading the file: Is a directory"
    );
    assert_eq!(failure.runtime_error.what(), failure.what());
    assert_eq!(failure.code, 21);
    assert!(matches!(failure.category, IoErrorCategory::Generic));
    assert_eq!(trace(&events), ["+61/1", "+85/8", "-61/1", "+85/8"]);
    // The legacy copy, requested last, is released first.
    let (main, legacy) = (events[1].address, events[3].address);
    let ((), releases) = record(None, move || drop(failure));
    assert_eq!(trace(&releases), ["-85/8", "-85/8"]);
    assert_eq!(releases[0].address, legacy);
    assert_eq!(releases[1].address, main);
}

#[test]
fn a_byte_refill_of_a_directory() {
    let mut input = open_directory();
    let mut cursor = 0;
    let (result, events) = record(None, || input.next_byte(&mut cursor));
    let failure = io(result.unwrap_err());
    assert_eq!(
        failure.what().to_bytes(),
        b"basic_filebuf::underflow error reading the file: Is a directory"
    );
    assert_eq!(failure.code, 21);
    assert!(matches!(failure.category, IoErrorCategory::Generic));
    // ": Is a directory" fits the 60-byte capacity; the operation text needs
    // 63 bytes, so the string grows to max(63, 120).
    assert_eq!(
        trace(&events),
        ["+61/1", "+121/1", "-61/1", "+88/8", "-121/1", "+88/8"]
    );
}

#[test]
fn refusing_each_request_of_a_directory_read_failure() {
    let cases: [(usize, &[&str]); 3] = [
        (0, &["!61/1"]),
        (1, &["+61/1", "!85/8", "-61/1"]),
        (2, &["+61/1", "+85/8", "-61/1", "!85/8", "-85/8"]),
    ];
    for (refuse, expected) in cases {
        let mut input = open_directory();
        let mut buffer = [0u8; 16];
        let (result, events) = record(Some(refuse), || input.getn(&mut buffer));
        match (refuse, result) {
            (0, Err(FileReadFailure::String(StringError::Allocation(_)))) => {}
            (1 | 2, Err(FileReadFailure::Allocation(_))) => {}
            (_, other) => panic!("refusal {refuse}: {other:?}"),
        }
        assert_eq!(trace(&events), expected);
    }
}
