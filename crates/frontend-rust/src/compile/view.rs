//! The views of a crate: one per stage a request can stop at.

/// A stage of the frontend a request can stop at to list what it knows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum View {
    Tokens,
    Literals,
    TokenTrees,
    Ast,
    CrateAst,
    /// Modules and names of the crate rooted at the source (PA6).
    Names,
    /// Macro definitions, matches and one transcription step (PA7).
    Expanded,
    /// The expanded and resolved crate (PA8).
    ExpandedCrate,
    /// Canonical types and body facts (PA9).
    Types,
    /// Typed control-flow bodies (PA10).
    BodyIr,
    /// The procedural LowIR program (PA11).
    LowIr,
    /// Canonical types and their layouts (PA12).
    Layouts,
    /// Selected patterns and pending reference obligations (PA13).
    Patterns,
    /// Move paths, selected reads and proof reachability (PA14).
    Ownership,
    /// Region contract graphs (PA15).
    Regions,
    /// Loans, region values and loan states (PA16).
    Loans,
    /// Trait, impl and method inventories and selections (PA19).
    Semantics,
    /// PA19's inventories with associated items and normalizations (PA20).
    TraitSemantics,
    /// PA20's inventories with quantifiers, families, opaques and
    /// retained proofs (PA21).
    GenericSemantics,
    /// The checked crate's constant declarations and value graph (PA25).
    Constants,
}

impl View {
    /// Whether the view evaluates configuration.
    pub fn takes_cfg(self) -> bool {
        !matches!(self, View::Tokens | View::Literals | View::Ast)
    }

    /// Whether the view expands the crate, which has a name then.
    pub fn takes_crate_name(self) -> bool {
        self == View::ExpandedCrate || self.is_typed()
    }

    /// Whether the view takes a source core's identity: the name view and
    /// those of an expanded crate.
    pub fn takes_source_core(self) -> bool {
        self == View::Names || self.takes_crate_name()
    }

    /// Whether the view types the crate.
    pub fn is_typed(self) -> bool {
        matches!(
            self,
            View::Types
                | View::BodyIr
                | View::LowIr
                | View::Layouts
                | View::Patterns
                | View::Ownership
                | View::Regions
                | View::Loans
                | View::Semantics
                | View::TraitSemantics
                | View::GenericSemantics
                | View::Constants
        )
    }

    /// Whether the view lists the crate's traits, impls and selections.
    pub fn is_semantic(self) -> bool {
        matches!(
            self,
            View::Semantics | View::TraitSemantics | View::GenericSemantics
        )
    }

    /// Whether the view runs every check a program has before lowering.
    pub fn is_program(self) -> bool {
        matches!(self, View::LowIr | View::Constants)
    }
}
