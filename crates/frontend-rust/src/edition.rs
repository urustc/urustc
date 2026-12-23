//! Rust editions (PA34).
//!
//! Each crate has the edition its `--edition` (or a whole-graph guest's
//! `NAME@EDITION`) selects. The semantic owner of an edition-sensitive rule
//! asks for the edition of the unit that holds the rule's syntax
//! ([`crate::names::Crate::edition_of`]), as rustc asks a span: linkage
//! attribute wrappers and `unsafe extern` blocks (PA30), temporary scopes
//! (PA17), never-type fallback (PA9), default binding modes (PA13),
//! opaque lifetime capture (PA21), and the `pat` and `expr` fragments
//! with `rust_2021_incompatible_or_patterns` (PA7, PA10).

/// A Rust edition; the course default is 2024.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Edition {
    E2015,
    E2018,
    E2021,
    #[default]
    E2024,
}

impl Edition {
    /// The edition of Rust 1.98's library crates, which declare the
    /// builtin macros.
    pub const LIBRARY: Edition = Edition::E2024;

    /// The edition an `--edition=YEAR` value names.
    pub fn parse(year: &str) -> Option<Edition> {
        Some(match year {
            "2015" => Edition::E2015,
            "2018" => Edition::E2018,
            "2021" => Edition::E2021,
            "2024" => Edition::E2024,
            _ => return None,
        })
    }

    pub fn year(self) -> &'static str {
        match self {
            Edition::E2015 => "2015",
            Edition::E2018 => "2018",
            Edition::E2021 => "2021",
            Edition::E2024 => "2024",
        }
    }

    pub fn at_least_2021(self) -> bool {
        self >= Edition::E2021
    }

    pub fn at_least_2024(self) -> bool {
        self >= Edition::E2024
    }
}

#[cfg(test)]
mod tests {
    use super::Edition;

    #[test]
    fn parses_course_editions_in_order() {
        let years = ["2015", "2018", "2021", "2024"];
        let editions: Vec<Edition> = years.iter().map(|y| Edition::parse(y).unwrap()).collect();
        assert!(editions.windows(2).all(|w| w[0] < w[1]));
        assert!(years.iter().zip(&editions).all(|(y, e)| e.year() == *y));
        assert_eq!(Edition::parse("2027"), None);
        assert_eq!(Edition::default(), Edition::E2024);
    }
}
