//! Rust port of soundasleep/html2text: convert HTML email to plain text with links, tables and quoted replies.
//!
//! Upstream: <https://github.com/soundasleep/html2text>
//!
//! ```
//! assert_eq!(laravel_rust_html_to_text::version(), env!("CARGO_PKG_VERSION"));
//! ```
#![forbid(unsafe_code)]
#![deny(missing_docs)]

/// The version of this crate.
///
/// ```
/// assert!(!laravel_rust_html_to_text::version().is_empty());
/// ```
pub fn version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}

#[cfg(test)]
mod tests {
    #[test]
    fn version_is_set() {
        assert_eq!(super::version(), env!("CARGO_PKG_VERSION"));
    }
}
