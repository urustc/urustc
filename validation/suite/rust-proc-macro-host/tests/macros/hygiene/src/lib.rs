//! PA38 hygiene: call-site, mixed-site and def-site spans on generated
//! locals and items, seen or not seen by the invocation's own code.
#![feature(proc_macro_def_site)]
extern crate proc_macro;

use proc_macro::{Ident, Span, TokenStream, TokenTree};

/// `text` lexed, with every token given `span`.
fn at(text: &str, span: Span) -> TokenStream {
    text.parse::<TokenStream>()
        .unwrap()
        .into_iter()
        .map(|mut tree| {
            respan(&mut tree, span);
            tree
        })
        .collect()
}

fn respan(tree: &mut TokenTree, span: Span) {
    if let TokenTree::Group(group) = tree {
        let stream = group
            .stream()
            .into_iter()
            .map(|mut inner| {
                respan(&mut inner, span);
                inner
            })
            .collect();
        let mut rebuilt = proc_macro::Group::new(group.delimiter(), stream);
        rebuilt.set_span(span);
        *group = rebuilt;
    } else {
        tree.set_span(span);
    }
}

/// `let x = "call";` at the call site: the invocation's code sees `x`.
#[proc_macro]
pub fn call_site_let(_input: TokenStream) -> TokenStream {
    at("let x = \"call\";", Span::call_site())
}

/// `let x = "mixed";` at the mixed site: the invocation's code does not see `x`.
#[proc_macro]
pub fn mixed_site_let(_input: TokenStream) -> TokenStream {
    at("let x = \"mixed\";", Span::mixed_site())
}

/// A block whose mixed-site local the block itself reads.
#[proc_macro]
pub fn mixed_site_block(_input: TokenStream) -> TokenStream {
    at("{ let x = \"own\"; x }", Span::mixed_site())
}

/// `const MIXED` at the mixed site: items are not hidden by mixed-site spans.
#[proc_macro]
pub fn mixed_site_item(_input: TokenStream) -> TokenStream {
    at("const MIXED: &str = \"mixed item\";", Span::mixed_site())
}

/// `const HIDDEN` at the definition site: the invocation's code cannot name it.
#[proc_macro]
pub fn def_site_item(_input: TokenStream) -> TokenStream {
    at("const HIDDEN: &str = \"hidden\";", Span::def_site())
}

/// `let NAME = "bound";`, with the invocation's own identifier.
#[proc_macro]
pub fn bind(input: TokenStream) -> TokenStream {
    let name = input.into_iter().next().expect("bind! takes a name");
    let mut output = at("let", Span::call_site());
    output.extend([name]);
    output.extend(at("= \"bound\";", Span::mixed_site()));
    output
}

/// `{ let NAME = 5; NAME }`, the binding at `binding` and the use at `used`.
fn block(name: &str, binding: Span, used: Span) -> TokenStream {
    let mut body = at("let", binding);
    body.extend([TokenTree::Ident(Ident::new(name, binding))]);
    body.extend(at("= 5;", binding));
    body.extend([TokenTree::Ident(Ident::new(name, used))]);
    TokenTree::Group(proc_macro::Group::new(proc_macro::Delimiter::Brace, body)).into()
}

/// `located_block!(NAME)`: the use is located at the argument and resolved at
/// the call site.
#[proc_macro]
pub fn located_block(input: TokenStream) -> TokenStream {
    let name = input.into_iter().next().expect("located_block! takes a name");
    let used = name.span().resolved_at(Span::call_site());
    block(&name.to_string(), Span::call_site(), used)
}

/// `resolved_block!(NAME PLACE)`: the use is located at `PLACE` and resolved
/// as `NAME`.
#[proc_macro]
pub fn resolved_block(input: TokenStream) -> TokenStream {
    let mut input = input.into_iter();
    let name = input.next().expect("resolved_block! takes a name");
    let place = input.next().expect("resolved_block! takes a place");
    let used = place.span().resolved_at(name.span());
    block(&name.to_string(), name.span(), used)
}
