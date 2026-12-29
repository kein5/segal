//! Compile-time declarative UI syntax and Tailwind-style utility classes for Segal.
//!
//! [`view!`] lets screens describe nested CPUI containers and Segal components with tag-like
//! syntax and compile-time validated utility classes backed by [`SegalTheme`](crate::SegalTheme)
//! tokens. [`style!`] expands a utility class string into a reusable [`cpui::Style`].
//!
//! Both macros expand at compile time to direct CPUI and Segal calls with zero runtime string
//! parsing overhead.
//!
//! # Examples
//!
//! ```
//! use segal_cpui::{ReadoutTone, SegalTheme, view};
//!
//! let theme = SegalTheme::default();
//! cpui::doctest::show(move |ui| {
//!     view!(ui, theme, {
//!         <col class="w-full p-sm gap-sm bg-surface border rounded-control">
//!             <text class="text-subheading font-semibold text-default">"Status"</text>
//!             <row class="items-center gap-xs">
//!                 <status_badge tone={ReadoutTone::Active} label="Online" />
//!                 <status_badge tone={ReadoutTone::Warning} label="Retrying" />
//!             </row>
//!         </col>
//!     });
//! });
//! ```
//!
//! Unknown utility classes are rejected at compile time:
//!
//! ```compile_fail
//! use segal_cpui::{SegalTheme, style};
//!
//! let theme = SegalTheme::default();
//! let _ = style!(theme, "bg-not-a-token");
//! ```
//!
//! Mismatched closing tags are rejected at compile time:
//!
//! ```compile_fail
//! use segal_cpui::{SegalTheme, view};
//!
//! let theme = SegalTheme::default();
//! cpui::doctest::show(move |ui| {
//!     view!(ui, theme, {
//!         <col class="gap-sm">
//!             <text>"Hello"</text>
//!         </row>
//!     });
//! });
//! ```
//!
//! Combining `options` with individual switch option attributes is rejected at compile time:
//!
//! ```compile_fail
//! use segal_cpui::{SegalTheme, SwitchOptions, view};
//!
//! let theme = SegalTheme::default();
//! let mut on = true;
//! cpui::doctest::show(move |ui| {
//!     view!(ui, theme, {
//!         <switch value={&mut on} options={SwitchOptions::default()} disabled />
//!     });
//! });
//! ```
//!
//! Raw scale color utilities (`brand-50..900`, `neutral-50..900`) emit a compile-time
//! `deprecated` warning because scale steps do not adapt across dark and light modes:
//!
//! ```compile_fail
//! #![deny(deprecated)]
//! use segal_cpui::{SegalTheme, style};
//!
//! let theme = SegalTheme::default();
//! let _ = style!(theme, "bg-neutral-700");
//! ```
//!
//! ```compile_fail
//! #![deny(deprecated)]
//! use segal_cpui::{SegalTheme, view};
//!
//! let theme = SegalTheme::default();
//! cpui::doctest::show(move |ui| {
//!     view!(ui, theme, {
//!         <col class="hover:bg-brand-500">
//!             <text class="text-neutral-200">"Swatch"</text>
//!         </col>
//!     });
//! });
//! ```

pub use segal_cpui_macros::{style, view};

use crate::SegalTheme;

/// Borrows a [`SegalTheme`] from either an owned value or a reference.
///
/// Used internally by [`view!`] and [`style!`] so callers can pass `theme` regardless of whether
/// it has type `SegalTheme`, `&SegalTheme`, or `&mut SegalTheme`.
pub trait AsSegalTheme {
    fn as_segal_theme(&self) -> &SegalTheme;
}

impl AsSegalTheme for SegalTheme {
    fn as_segal_theme(&self) -> &SegalTheme {
        self
    }
}

impl<T: AsSegalTheme + ?Sized> AsSegalTheme for &T {
    fn as_segal_theme(&self) -> &SegalTheme {
        (**self).as_segal_theme()
    }
}

impl<T: AsSegalTheme + ?Sized> AsSegalTheme for &mut T {
    fn as_segal_theme(&self) -> &SegalTheme {
        (**self).as_segal_theme()
    }
}
