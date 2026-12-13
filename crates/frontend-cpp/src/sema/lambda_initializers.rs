#![forbid(unsafe_code)]
//! Translation of dev/src/sema/lambda_initializers.cpp.
use super::analyzer_h::{Analyzer, AnalyzerFailure, Message};
use super::analyzer_lambdas_cpp::InitializedCapture;
use super::ast_expressions_h::{BracedInitList, Expr};
use super::ast_types_h::{Initializer, InitializerKind};
use crate::compat::node::Must as _;
use crate::compat::node::Node;

fn direct_capture_list(initializer: &Initializer) -> Node<'_, BracedInitList> {
    initializer.expression.get().must().cast()
}

pub(super) fn direct_capture_clause(initializer: &Initializer) -> Option<Node<'_, Expr>> {
    direct_capture_list(initializer)
        .get()
        .elements
        .get(0)
        .must()
        .get()
}

pub(super) fn capture_throwing_expression(initializer: &Initializer) -> Option<Node<'_, Expr>> {
    if initializer.kind == InitializerKind::Parenthesized {
        initializer.arguments.get(0).must().get()
    } else {
        initializer.expression.get()
    }
}

impl InitializedCapture<'_, '_> {
    #[inline(never)]
    pub(super) fn initialized_capture(&self) -> Result<(), AnalyzerFailure> {
        let analyzer = self.analyzer();
        let capture = self.capture();
        let initializer = self.initializer();
        let location = initializer.location;
        if !analyzer.cxx14_.get() {
            return Err(Analyzer::error(
                analyzer,
                location,
                Message::new(c"initialized lambda captures require C++14"),
            ));
        }
        if capture.pack {
            return Err(Analyzer::error(
                analyzer,
                location,
                Message::new(c"an initialized capture pack requires a later language dialect"),
            ));
        }
        let deduction = self.begin_deduction()?;
        let throwing = analyzer.potentially_throwing_.get();
        let direct = initializer.kind == InitializerKind::Braced;
        if direct && direct_capture_list(&initializer).elements.len() != 1 {
            return Err(Analyzer::error(
                analyzer,
                location,
                Message::new(c"a directly initialized capture requires one expression"),
            ));
        }
        deduction.initialize(direct)?.finish(throwing)
    }
}
