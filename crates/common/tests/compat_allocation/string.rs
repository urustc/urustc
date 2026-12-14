// SPDX-License-Identifier: Apache-2.0

//! ByteString insertion and resize-and-overwrite.
use crate::recorder::{record, requests, trace};
use urc_common::compat::byte_string::{ByteString, StringError};

fn string(bytes: &[u8]) -> ByteString {
    ByteString::from_bytes(bytes).unwrap()
}

/// A heap string of length 23 and capacity 30.
fn heap_23() -> ByteString {
    let mut text = string(b"abc");
    text.insert_prefix(&[b'x'; 20]).unwrap();
    assert_eq!((text.len(), text.capacity()), (23, 30));
    text
}

#[test]
fn insertion_table() {
    let mut text = string(b"abcd");
    let (result, events) = record(None, || text.insert_at(2, b"XY"));
    result.unwrap();
    assert!(events.is_empty());
    assert_eq!(text.as_bytes_with_nul(), b"abXYcd\0");
    assert_eq!(text.capacity(), 15);

    let mut text = string(b"abc");
    let (result, events) = record(None, || text.insert_prefix(&[b'x'; 20]));
    result.unwrap();
    assert_eq!(trace(&events), ["+31/1"]);
    assert_eq!(text.as_bytes_with_nul(), b"xxxxxxxxxxxxxxxxxxxxabc\0");
    assert_eq!((text.len(), text.capacity()), (23, 30));

    let (result, events) = record(None, || text.insert_at(23, b"0123456789"));
    result.unwrap();
    assert_eq!(trace(&events), ["+61/1", "-31/1"]);
    assert_eq!(
        text.as_bytes_with_nul(),
        b"xxxxxxxxxxxxxxxxxxxxabc0123456789\0"
    );
    assert_eq!((text.len(), text.capacity()), (33, 60));

    let mut text = string(b"iostream error");
    let (result, events) = record(None, || text.insert_prefix(b": "));
    result.unwrap();
    assert_eq!(trace(&events), ["+31/1"]);
    assert_eq!(text.as_bytes_with_nul(), b": iostream error\0");
    assert_eq!(text.capacity(), 30);
}

#[test]
fn inserting_nothing_changes_nothing() {
    for mut text in [string(b"abcdef"), heap_23(), ByteString::new()] {
        let before = text.as_bytes_with_nul().to_vec();
        let capacity = text.capacity();
        for position in [0, text.len() / 2, text.len()] {
            let (result, events) = record(None, || text.insert_at(position, b""));
            result.unwrap();
            assert!(events.is_empty());
            let (result, events) = record(None, || text.insert_prefix(b""));
            result.unwrap();
            assert!(events.is_empty());
            assert_eq!(text.as_bytes_with_nul(), before);
            assert_eq!(text.capacity(), capacity);
        }
    }
}

#[test]
fn insertions_place_the_bytes_and_move_the_tail() {
    // Inline, in place.
    let mut text = string(b"hello");
    text.insert_at(5, b" world").unwrap();
    text.insert_at(0, b">").unwrap();
    text.insert_at(6, b",").unwrap();
    assert_eq!(text.as_bytes_with_nul(), b">hello, world\0");
    assert_eq!(text.capacity(), 15);

    // Heap, growing in the middle: capacity max(25, 2 * 20).
    let mut text = string(b"abcdefghijklmnopqrst");
    assert_eq!(text.capacity(), 20);
    let (result, events) = record(None, || text.insert_at(7, b"12345"));
    result.unwrap();
    assert_eq!(trace(&events), ["+41/1", "-21/1"]);
    assert_eq!(text.as_bytes_with_nul(), b"abcdefg12345hijklmnopqrst\0");
    assert_eq!(text.capacity(), 40);

    // Heap, in place, with embedded zero bytes.
    let (result, events) = record(None, || text.insert_at(1, b"\0\0"));
    result.unwrap();
    assert!(events.is_empty());
    assert_eq!(text.as_bytes_with_nul(), b"a\0\0bcdefg12345hijklmnopqrst\0");

    // Inline growing to the heap in the middle: capacity max(18, 30).
    let mut text = string(b"0123456789abcde");
    let (result, events) = record(None, || text.insert_at(10, b"XYZ"));
    result.unwrap();
    assert_eq!(trace(&events), ["+31/1"]);
    assert_eq!(text.as_bytes_with_nul(), b"0123456789XYZabcde\0");

    // Inserting from another string.
    let source = string(b"/usr/include/");
    let mut text = string(b"stdio.h");
    text.insert_prefix(source.as_bytes()).unwrap();
    assert_eq!(text.as_bytes_with_nul(), b"/usr/include/stdio.h\0");
    assert_eq!(text.capacity(), 30);
}

#[test]
fn a_refused_insertion_leaves_the_string_unchanged() {
    let mut text = string(b"abc");
    let (result, events) = record(Some(0), || text.insert_prefix(&[b'x'; 20]));
    assert!(matches!(result, Err(StringError::Allocation(_))));
    assert_eq!(trace(&events), ["!31/1"]);
    assert_eq!(text.as_bytes_with_nul(), b"abc\0");
    assert_eq!(text.capacity(), 15);

    let mut text = heap_23();
    let before = text.as_bytes_with_nul().to_vec();
    let (result, events) = record(Some(0), || text.insert_at(10, b"0123456789"));
    assert!(matches!(result, Err(StringError::Allocation(_))));
    assert_eq!(trace(&events), ["!61/1"]);
    assert_eq!(text.as_bytes_with_nul(), before);
    assert_eq!(text.capacity(), 30);
    // One request at most.
    assert_eq!(requests(|| text.insert_at(10, b"0123456789")), 1);
}

#[test]
#[should_panic]
fn inserting_past_the_end_panics() {
    let mut text = string(b"abc");
    let _ = text.insert_at(4, b"x");
}

/// Run resize_and_overwrite, returning the result, the window it showed and
/// the requests and releases, without allocating inside the recording.
fn overwrite(
    text: &mut ByteString,
    requested: usize,
    write: impl FnOnce(&mut [u8]) -> usize,
) -> (Result<(), StringError>, Option<Vec<u8>>, Vec<String>) {
    let mut seen = [0u8; 256];
    let mut seen_length = None;
    let (result, events) = record(None, || {
        text.resize_and_overwrite(requested, |window| {
            seen[..window.len()].copy_from_slice(window);
            seen_length = Some(window.len());
            write(window)
        })
    });
    (
        result,
        seen_length.map(|length| seen[..length].to_vec()),
        trace(&events),
    )
}

#[test]
fn a_new_string_shows_a_zeroed_window() {
    let mut text = ByteString::new();
    let (result, window, events) = overwrite(&mut text, 60, |window| {
        window[..5].copy_from_slice(b"hello");
        5
    });
    result.unwrap();
    assert_eq!(events, ["+61/1"]);
    assert_eq!(window.unwrap(), vec![0; 61]);
    assert_eq!(text.as_bytes_with_nul(), b"hello\0");
    assert_eq!(text.capacity(), 60);
}

#[test]
fn integer_text_sizes() {
    for digits in 0..=20 {
        let mut text = ByteString::new();
        let (result, _, events) = overwrite(&mut text, digits, |window| {
            window[..digits].fill(b'7');
            digits
        });
        result.unwrap();
        if digits <= 15 {
            assert!(events.is_empty());
            assert_eq!(text.capacity(), 15);
        } else {
            assert_eq!(events, ["+31/1"]);
            assert_eq!(text.capacity(), 30);
        }
        assert_eq!(text.as_bytes(), vec![b'7'; digits]);
        assert_eq!(text.as_bytes_with_nul()[digits], 0);
    }
}

#[test]
fn an_inline_window_shows_the_buffer_as_it_is() {
    let mut text = string(b"abcdefghij");
    text.erase_suffix(3);
    let (result, window, events) = overwrite(&mut text, 10, |_| 2);
    result.unwrap();
    assert!(events.is_empty());
    assert_eq!(window.unwrap(), b"abc\0efghij\0");
    assert_eq!(text.as_bytes_with_nul(), b"ab\0");

    // A window shorter than the content shows its prefix.
    let mut text = string(b"abcdefghij");
    let (result, window, _) = overwrite(&mut text, 4, |_| 4);
    result.unwrap();
    assert_eq!(window.unwrap(), b"abcde");
    assert_eq!(text.as_bytes_with_nul(), b"abcd\0");

    let mut text = ByteString::new();
    let (result, window, events) = overwrite(&mut text, 0, |_| 0);
    result.unwrap();
    assert!(events.is_empty());
    assert_eq!(window.unwrap(), b"\0");
    assert_eq!(text.as_bytes_with_nul(), b"\0");
}

#[test]
fn a_heap_window_is_zeroed_after_the_terminator() {
    let mut text = string(&[b'x'; 30]);
    text.erase_suffix(5);
    let (result, window, events) = overwrite(&mut text, 20, |window| {
        window[5] = b'y';
        7
    });
    result.unwrap();
    assert!(events.is_empty());
    let mut expected = b"xxxxx".to_vec();
    expected.extend([0; 16]);
    assert_eq!(window.unwrap(), expected);
    assert_eq!(text.as_bytes_with_nul(), b"xxxxxy\0\0");
    assert_eq!(text.capacity(), 30);

    // Requested below the length: no zeroing, old content throughout.
    let mut text = string(&[b'x'; 30]);
    let (result, window, _) = overwrite(&mut text, 10, |_| 10);
    result.unwrap();
    assert_eq!(window.unwrap(), vec![b'x'; 11]);
    assert_eq!(text.as_bytes_with_nul(), b"xxxxxxxxxx\0");

    // Growing heap storage: capacity max(40, 60), allocate before release.
    let mut text = heap_23();
    let before = text.as_bytes().to_vec();
    let (result, window, events) = overwrite(&mut text, 40, |_| 23);
    result.unwrap();
    assert_eq!(events, ["+61/1", "-31/1"]);
    let window = window.unwrap();
    assert_eq!(window.len(), 41);
    assert_eq!(&window[..23], before);
    assert!(window[23..].iter().all(|&byte| byte == 0));
    assert_eq!(text.as_bytes(), before);
    assert_eq!(text.capacity(), 60);
}

#[test]
fn resize_and_overwrite_errors_leave_the_string_unchanged() {
    for requested in [usize::MAX, isize::MAX as usize] {
        let mut text = string(b"abc");
        let (result, events) = record(None, || {
            text.resize_and_overwrite(requested, |_| unreachable!())
        });
        let Err(StringError::Length(message)) = result else {
            panic!("expected a length error");
        };
        assert_eq!(message.what().to_bytes(), b"basic_string::_M_create");
        assert_eq!(trace(&events), ["+48/8"]);
        assert_eq!(text.as_bytes_with_nul(), b"abc\0");

        let (result, events) = record(Some(0), || {
            text.resize_and_overwrite(requested, |_| unreachable!())
        });
        assert!(matches!(result, Err(StringError::Allocation(_))));
        assert_eq!(trace(&events), ["!48/8"]);
    }
    let mut text = string(b"abc");
    let (result, events) = record(Some(0), || {
        text.resize_and_overwrite(100, |_| unreachable!())
    });
    assert!(matches!(result, Err(StringError::Allocation(_))));
    assert_eq!(trace(&events), ["!101/1"]);
    assert_eq!(text.as_bytes_with_nul(), b"abc\0");
    assert_eq!(text.capacity(), 15);
}

#[test]
#[should_panic]
fn a_result_beyond_the_request_panics() {
    let mut text = ByteString::new();
    let _ = text.resize_and_overwrite(5, |_| 6);
}

#[test]
fn the_panic_for_a_long_result_follows_the_callback() {
    let mut text = ByteString::new();
    let mut called = false;
    let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let _ = text.resize_and_overwrite(5, |window| {
            called = true;
            window.len()
        });
    }));
    assert!(outcome.is_err());
    assert!(called);
}
