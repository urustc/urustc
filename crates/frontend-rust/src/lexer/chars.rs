//! Character classes used by the lexer: Rust whitespace and identifier
//! characters.

use super::xid_tables::{XID_CONTINUE, XID_START};

/// `Pattern_White_Space`, the Rust whitespace set. This set is stable across
/// Unicode versions.
pub fn is_whitespace(c: char) -> bool {
    matches!(
        c,
        '\u{0009}'
            ..='\u{000D}' | ' ' | '\u{0085}' | '\u{200E}' | '\u{200F}' | '\u{2028}' | '\u{2029}'
    )
}

/// Whether `c` can start an identifier: `XID_Start` or `_`.
#[inline]
pub fn is_id_start(c: char) -> bool {
    if c.is_ascii() {
        c.is_ascii_alphabetic() || c == '_'
    } else {
        in_runs(&XID_START, c)
    }
}

/// Whether `c` can continue an identifier: `XID_Continue`.
#[inline]
pub fn is_id_continue(c: char) -> bool {
    if c.is_ascii() {
        c.is_ascii_alphanumeric() || c == '_'
    } else {
        in_runs(&XID_CONTINUE, c)
    }
}

/// Whether `c` is in one of the runs whose bounds `bounds` lists.
fn in_runs(bounds: &[u32], c: char) -> bool {
    let cp = u32::from(c);
    !bounds
        .partition_point(|&bound| bound <= cp)
        .is_multiple_of(2)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tables_are_sorted_and_disjoint() {
        for table in [&XID_START[..], &XID_CONTINUE[..]] {
            assert!(table.len().is_multiple_of(2) && table[0] >= 0x80);
            assert!(table.is_sorted_by(|a, b| a < b) && table[table.len() - 1] <= 0x110000);
        }
        assert_eq!(super::super::xid_tables::UNICODE_VERSION, (17, 0, 0));
    }

    #[test]
    fn classifies_identifier_characters() {
        assert!(is_id_start('K') && is_id_start('_') && is_id_start('\u{212A}'));
        assert!(is_id_start('é') && is_id_start('東'));
        assert!(!is_id_start('9') && !is_id_start('\u{1F980}') && !is_id_start('\u{0301}'));
        assert!(is_id_continue('9') && is_id_continue('\u{0301}') && is_id_continue('_'));
        assert!(!is_id_continue('-') && !is_id_continue('\u{A0}'));
        // Unicode 15.1 added ZWNJ and ZWJ to XID_Continue.
        assert!(
            is_id_continue('\u{200C}') && is_id_continue('\u{200D}') && !is_id_start('\u{200D}')
        );
        assert!(XID_START.chunks(2).all(|run| {
            (run[0]..run[1]).all(|cp| char::from_u32(cp).is_none_or(is_id_continue))
        }));
    }

    #[test]
    fn classifies_whitespace() {
        for c in [
            '\t', '\n', '\u{b}', '\u{c}', '\r', ' ', '\u{85}', '\u{200e}', '\u{200f}', '\u{2028}',
            '\u{2029}',
        ] {
            assert!(is_whitespace(c));
        }
        assert!(
            !is_whitespace('\u{a0}') && !is_whitespace('\u{3000}') && !is_whitespace('\u{feff}')
        );
    }
}
