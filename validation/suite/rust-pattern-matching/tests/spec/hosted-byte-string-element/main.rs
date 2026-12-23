//! A byte string pattern relates its type to the input's, so it can also decide an element type that is still open.
#[derive(Debug)]
enum Kind {
    Png,
    Gif,
    Other,
}

fn kind(bytes: &[u8]) -> Kind {
    let mut start = [0u8; 3];
    start.copy_from_slice(&bytes[..3]);
    match &start {
        b"PNG" => Kind::Png,
        b"GIF" => Kind::Gif,
        _ => Kind::Other,
    }
}

fn main() {
    println!("{:?} {:?} {:?}", kind(b"PNG..."), kind(b"GIF89a"), kind(b"text"));

    // Nothing but the pattern says that these numbers are bytes.
    let letters = [97, 98];
    if let b"ab" = &letters {
        println!("{}", std::mem::size_of_val(&letters));
    }
    let rows = [[0; 2], [1; 2]];
    println!("{} {}", matches!(&rows[0], b"\0\0"), matches!(&rows[1][..], b"\0\0"));
    println!("{}", std::mem::size_of_val(&rows));
}
