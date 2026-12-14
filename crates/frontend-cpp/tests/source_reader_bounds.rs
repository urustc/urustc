use urc_common::compat::byte_string::ByteString;
use urc_frontend_cpp::source_buffer_h::{SourceBuffer, SourceFailure};
use urc_frontend_cpp::translation_reader_h::{TranslationReader, kEndOfSource};

#[test]
fn readers_bound_fast_accesses_by_the_retained_source() {
    let samples: &[&[u8]] = &[
        b"",
        b"a",
        b"abc\n",
        b"\\\nnext",
        b"??/\nnext",
        b"\r\n",
        b"\xef\xbb\xbftext",
        b"\xc3\xa9",
        b"\x80\xff",
        b"\0\x01\x7f",
    ];
    for sample in samples {
        let source = SourceBuffer::new(ByteString::from_bytes(sample).unwrap()).unwrap();
        for translate in [false, true] {
            for crlf in [false, true] {
                let reader = TranslationReader::new(&source, translate, crlf, None);
                for offset in 0..source.size() + 3 {
                    // Catch each failure at once: a thrown kind holds its
                    // per-thread slot until it is taken or its marker drops.
                    let raw = reader.raw(offset).map_err(SourceFailure::into_kind);
                    let logical = reader
                        .logical(offset, false)
                        .map_err(SourceFailure::into_kind);
                    if offset >= source.size() {
                        assert_eq!(raw.unwrap().code_point, kEndOfSource);
                        assert_eq!(logical.unwrap().code_point, kEndOfSource);
                    } else {
                        let byte = source.data()[offset as usize];
                        if byte < 0x80 {
                            let value = raw.unwrap();
                            assert_eq!(value.code_point, byte as i32);
                            assert_eq!((value.begin, value.end), (offset, offset + 1));
                            if byte != b'\\' && byte != b'?' {
                                assert_eq!(logical.unwrap().code_point, byte as i32);
                            }
                        }
                    }
                }
            }
        }
    }
}
