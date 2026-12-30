# Getting started

Use Rust 1.99 or later and Laravel 0.7 for the mail example.

```sh
cargo add laravel-rust-html-to-text@0.1
```

```rust
//! Prepare the HTML and text parts of a receipt.
use laravel::mail::Message;
use laravel_rust_html_to_text::{Error, convert, with_html};

fn main() -> Result<(), Error> {
    let html = "<p>Order <a href='/42'>details</a></p>";
    let _mail = with_html(Message::new().subject("Receipt"), html)?;
    assert_eq!(convert(html)?, "Order [details](/42)");
    Ok(())
}
```

Run this with `cargo run`.

## Recipes

### Send a receipt with one template

Create a view named `mail.receipt` that prints the total. In an application context, render the HTML once and set both bodies before sending the message through your configured mailer.

```rust
use laravel::{mail::Message, view::{view, data}};
use laravel_rust_html_to_text::with_html;

fn receipt() -> laravel::Result<Message> {
    let html = view("mail.receipt", data! { total => 42 }).render()?;
    Ok(with_html(Message::new().subject("Receipt"), html)?)
}
```

This replaces Laravel's automatic text alternative. The template runs in HTML mode. Use the framework's own text view if it needs separate content. Propagate conversion failures before sending.

### Omit destinations in a preview

```rust
use laravel_rust_html_to_text::{Error, Options};

fn preview(html: &str) -> Result<String, Error> {
    let mut options = Options::default();
    options.drop_links = true;
    options.convert(html)
}
```

An empty link still prints its destination. Use a separate redaction step if links contain private data.

## Troubleshooting

If accented text looks wrong, pass the original bytes with the correct character set. For an encoding error, check the label and input bytes. For a size or nesting error, simplify the template or supply a separate text view.

## Next

See [options and PHP differences](migrating-from-php.md) and [input limits](security.md).
