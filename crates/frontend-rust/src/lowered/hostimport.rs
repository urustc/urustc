//! The symbols of the functions that a WebAssembly module imports from its
//! host. Two of the host's modules can have functions of one name, and the
//! crates of a program declare them apart, so a symbol states the module and
//! the name. (rustc has a hash of the module in it.)

/// What such a symbol starts with.
const PREFIX: &str = "__wasm_import$";

/// The symbol of function `name` of the host's `module`.
pub fn symbol(module: &str, name: &str) -> String {
    let digits =
        |text: &str| -> String { text.bytes().map(|byte| format!("{byte:02x}")).collect() };
    format!("{PREFIX}{}${}", digits(module), digits(name))
}

/// The module and the name that `symbol` states.
pub fn parts(symbol: &[u8]) -> Option<[Vec<u8>; 2]> {
    let rest = symbol.strip_prefix(PREFIX.as_bytes())?;
    let middle = rest.iter().position(|&byte| byte == b'$')?;
    let bytes = |digits: &[u8]| -> Option<Vec<u8>> {
        let (pairs, []) = digits.as_chunks::<2>() else {
            return None;
        };
        let byte = |pair: &[u8; 2]| u8::from_str_radix(std::str::from_utf8(pair).ok()?, 16).ok();
        pairs.iter().map(byte).collect()
    };
    Some([bytes(&rest[..middle])?, bytes(&rest[middle + 1..])?])
}

#[cfg(test)]
mod tests {
    use super::{parts, symbol};

    #[test]
    fn a_symbol_states_its_module_and_name() {
        let named = symbol("wasi:io/poll@0.2.0", "[method]pollable.block");
        assert!(
            named
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"_$".contains(&b))
        );
        let of = parts(named.as_bytes()).expect("an import");
        assert_eq!(of, [&b"wasi:io/poll@0.2.0"[..], b"[method]pollable.block"]);
        assert_ne!(symbol("a", "bc"), symbol("ab", "c"));
        for other in [
            "puts",
            "__wasm_import$",
            "__wasm_import$6$61",
            "__wasm_import$zz$61",
        ] {
            assert_eq!(parts(other.as_bytes()), None, "{other}");
        }
    }
}
