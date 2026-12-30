//! Set both parts of a Laravel mail message from one rendered HTML view.
//! ```
//! use laravel::mail::Message;
//! use laravel_rust_html_to_text::with_html;
//! let mail = with_html(Message::new(), "<p>Paid</p>")?;
//! # Ok::<(), laravel_rust_html_to_text::Error>(())
//! ```
//!
//! ```no_run
//! use laravel::{mail::Message, view::{view, data}};
//! use laravel_rust_html_to_text::with_html;
//!
//! fn receipt() -> laravel::Result<Message> {
//!     let html = view("mail.receipt", data! { total => 42 }).render()?;
//!     Ok(with_html(Message::new().subject("Receipt"), html)?)
//! }
//! ```
//!
//! ```no_run
//! use laravel_rust_html_to_text::{Error, Options};
//!
//! fn preview(html: &str) -> Result<String, Error> {
//!     let mut options = Options::default();
//!     options.drop_links = true;
//!     options.convert(html)
//! }
//! ```
#![forbid(unsafe_code)]
use laravel::mail::Message;
pub use laravel_rust_html_to_text_core::*;

/// Replace both message bodies, retaining the subject and recipients.
pub fn with_html(message: Message, html: impl Into<String>) -> Result<Message, Error> {
    let html = html.into();
    let text = convert(&html)?;
    Ok(message.html(html).text(text))
}
