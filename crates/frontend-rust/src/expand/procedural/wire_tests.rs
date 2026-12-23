use std::rc::Rc;

use super::wire::*;

fn frame(state: impl FnOnce(&mut Writer)) -> Vec<u8> {
    let mut writer = Writer::new(Message::Output);
    state(&mut writer);
    let mut bytes = Vec::new();
    writer.send(&mut bytes).expect("a frame");
    bytes
}

fn received(bytes: &[u8]) -> Reader {
    let (message, reader) = Reader::receive(&mut &*bytes).expect("a frame");
    assert_eq!(message, Message::Output);
    reader
}

fn group(stream: Vec<Spaced>) -> Tree {
    Tree::Group {
        delimiter: Delimiter::Brace,
        open: 1,
        close: 2,
        entire: 3,
        stream: Rc::new(stream),
    }
}

fn plain(tree: Tree) -> Spaced {
    Spaced {
        tree,
        marks: 0,
        capture: None,
    }
}

#[test]
fn streams_keep_their_spelling_spans_and_marks() {
    let literal = |kind, suffix: Option<&str>| {
        Tree::Literal(Literal {
            kind,
            symbol: "é\\n".into(),
            suffix: suffix.map(Rc::from),
            span: u32::MAX,
        })
    };
    let ident = Tree::Ident {
        sym: "r".into(),
        raw: true,
        span: 128,
    };
    let punct = Tree::Punct {
        ch: b'\'',
        joint: true,
        span: 127,
    };
    let stream = Rc::new(vec![
        Spaced {
            marks: marks::JOINT | marks::BLOCK,
            ..plain(punct)
        },
        plain(group(vec![
            plain(literal(LitKind::StrRaw(255), Some("u8"))),
            plain(literal(LitKind::Integer, None)),
            plain(group(Vec::new())),
        ])),
        Spaced {
            tree: ident,
            marks: marks::OPEN,
            capture: Some(7),
        },
    ]);
    let bytes = frame(|writer| writer.stream(&stream));
    let mut reader = received(&bytes);
    assert_eq!(reader.stream().expect("the stream"), stream);
    reader.end().expect("nothing more");
    // What follows a message is not part of it.
    let mut reader = received(&frame(|writer| {
        writer.stream(&stream);
        writer.byte(0);
    }));
    reader.stream().expect("the stream");
    assert!(reader.end().is_err());
    // Neither end can name what the other did not hand out.
    assert!(handles_within(&stream, u32::MAX as usize + 1, 8));
    assert!(!handles_within(&stream, u32::MAX as usize, 8));
    assert!(!handles_within(&stream, u32::MAX as usize + 1, 7));
}

#[test]
fn malformed_messages_are_errors() {
    let whole = frame(|writer| writer.text("text"));
    for cut in 0..whole.len() {
        assert!(Reader::receive(&mut &whole[..cut]).is_err());
    }
    // A length beyond the message, and a number beyond 64 bits.
    assert!(received(&frame(|w| w.size(9))).text().is_err());
    assert!(received(&frame(|w| w.size(9))).stream().is_err());
    let ones = |count| frame(|w| (0..count).for_each(|_| w.byte(0xff)));
    assert!(received(&ones(11)).size().is_err());
    let largest = received(&frame(|w| w.size(usize::MAX))).size();
    assert_eq!(largest.expect("a number"), usize::MAX);
    assert!(received(&frame(|w| w.size(usize::MAX))).word().is_err());
    assert!(received(&frame(|w| w.byte(2))).flag().is_err());
    // A letter is no punctuation.
    let letter = Tree::Punct {
        ch: b'a',
        joint: false,
        span: 0,
    };
    let bytes = frame(|w| w.stream(&[plain(letter)]));
    assert!(received(&bytes).stream().is_err());
}

#[test]
fn nesting_has_a_bound() {
    let nested = |depth: u32| {
        let deep = (0..depth).fold(Vec::new(), |inner, _| vec![plain(group(inner))]);
        received(&frame(|writer| writer.stream(&deep))).stream()
    };
    crate::on_a_deep_stack(move || {
        assert!(nested(MAX_DEPTH).is_ok());
        assert!(nested(MAX_DEPTH + 1).is_err());
    });
}
