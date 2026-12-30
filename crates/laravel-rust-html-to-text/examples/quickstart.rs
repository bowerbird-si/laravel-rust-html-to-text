//! Prepare the HTML and text parts of a receipt.
use laravel::mail::Message;
use laravel_rust_html_to_text::{Error, convert, with_html};

fn main() -> Result<(), Error> {
    let html = "<p>Order <a href='/42'>details</a></p>";
    let _mail = with_html(Message::new().subject("Receipt"), html)?;
    assert_eq!(convert(html)?, "Order [details](/42)");
    Ok(())
}
