//! The little JSON that the command reads: lines it wrote itself, and one name
//! of what Cargo says about a workspace. It is not a parser. What has another
//! form has no value.

/// The string `name` of the object `text`, but not of an object in it.
pub fn string(text: &str, name: &str) -> Option<String> {
    let mut rest = text;
    let mut depth = 0u32;
    // Whether the next string is a name: after `{` or `,`.
    let mut names = false;
    let mut found = false;
    while let Some(c) = rest.chars().next() {
        if c == '"' {
            let (value, after) = quoted(&rest[1..])?;
            if found {
                return Some(value);
            }
            found = names && depth == 1 && value == name;
            names = false;
            rest = after;
            continue;
        }
        match c {
            '{' | '[' => depth += 1,
            '}' | ']' => depth = depth.checked_sub(1)?,
            _ => {}
        }
        // A value that is no string.
        if found && c != ':' && !c.is_ascii_whitespace() {
            return None;
        }
        names = matches!(c, '{' | ',') || names && c.is_ascii_whitespace();
        rest = &rest[c.len_utf8()..];
    }
    None
}

/// The number that four digits say.
fn unit(chars: &mut std::str::CharIndices<'_>) -> Option<u16> {
    let digits: String = chars.by_ref().take(4).map(|(_, c)| c).collect();
    u16::from_str_radix(&digits, 16).ok()
}

/// The string that `text` begins with, after its first quote, and what
/// follows its last one.
fn quoted(text: &str) -> Option<(String, &str)> {
    let mut value = String::new();
    let mut chars = text.char_indices();
    while let Some((at, c)) = chars.next() {
        let c = match c {
            '"' => return Some((value, &text[at + 1..])),
            '\\' => match chars.next()?.1 {
                'n' => '\n',
                'r' => '\r',
                't' => '\t',
                'b' => '\u{8}',
                'f' => '\u{c}',
                'u' => {
                    let first = unit(&mut chars)?;
                    match char::from_u32(first.into()) {
                        Some(c) => c,
                        // The first half of a pair.
                        None => {
                            let mark = (chars.next()?.1, chars.next()?.1);
                            let second = unit(&mut chars).filter(|_| mark == ('\\', 'u'))?;
                            char::decode_utf16([first, second]).next()?.ok()?
                        }
                    }
                }
                other => other,
            },
            c => c,
        };
        value.push(c);
    }
    None
}

#[cfg(test)]
mod tests {
    use super::string;
    use crate::rust::render::quote;

    #[test]
    fn a_string_comes_back_as_it_was_written() {
        for value in ["", "/a b/\"c\"", "back\\slash", "line\nend\t\u{1}", "é 🦀"] {
            let mut text = String::from("{\"other\":\"path\",\"path\":");
            quote(&mut text, value);
            text.push('}');
            assert_eq!(string(&text, "path").as_deref(), Some(value));
        }
        let text = r#"{"path":"\u00e9 \ud83e\udd80"}"#;
        assert_eq!(string(text, "path").as_deref(), Some("é 🦀"));
    }

    #[test]
    fn only_a_name_of_the_object_itself_counts() {
        let text =
            r#"{"in":{"path":"no"},"list":["path","no"],"text":"\"path\":\"no\"","path":"yes"}"#;
        assert_eq!(string(text, "path").as_deref(), Some("yes"));
        assert_eq!(string(text, "list"), None);
        assert_eq!(string(r#"{"path":null,"other":"x"}"#, "path"), None);
        assert_eq!(
            string(r#"{"a": 1, "path" : "yes"}"#, "path").as_deref(),
            Some("yes")
        );
        for text in ["", "{", r#"{"path":"cut"#, r#"{"path":"\u12"}"#, "]"] {
            assert_eq!(string(text, "path"), None, "{text}");
        }
    }
}
