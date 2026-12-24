//! Names that are keywords. A test's name shows them with `r#`.

mod r#type {
    #[test]
    fn r#match() {}

    #[test]
    fn plain() {}
}

// This name is no keyword.
#[test]
fn r#raw() {}
