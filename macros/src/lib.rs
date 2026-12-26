//! Compile-time declarative view and Tailwind-style utility macros for `segal-cpui`.
//!
//! Implemented without third-party proc-macro dependencies to keep `segal-cpui` MIT-only and
//! fast to compile.

extern crate proc_macro;

mod utility;
mod view;

use proc_macro::TokenStream;

/// Declares nested CPUI containers, text elements, and Segal components with tag-like syntax and
/// compile-time validated Tailwind-style utility classes.
#[proc_macro]
pub fn view(input: TokenStream) -> TokenStream {
    view::expand_view(input)
}

/// Expands a compile-time validated Tailwind-style utility class string into a `cpui::Style`
/// backed by `SegalTheme` tokens.
#[proc_macro]
pub fn style(input: TokenStream) -> TokenStream {
    view::expand_style(input)
}
