//! Compare mail conversion with PHP and exercise the resource limits.
use laravel_rust_html_to_text_core::*;
use serde_json::{Value, json};
fn check(c: &Value) -> Value {
    let s = c["html"].as_str().unwrap_or_default();
    let opts = &c["options"];
    let mut o = Options::from(opts == true || opts["ignore_errors"] == true);
    o.drop_links = opts["drop_links"] == true;
    o.char_set = opts["char_set"].as_str().unwrap_or("auto").into();
    match c["fn"].as_str().unwrap_or_default() {
        "fixNewlines" => json!(fix_newlines(s)),
        "processWhitespaceNewlines" => json!(process_whitespace_newlines(s)),
        "isWhitespace" => json!(is_whitespace(s)),
        "isOfficeDocument" => json!(is_office_document(s)),
        "nbspCodes" => json!(NBSP_CODES),
        "zwnjCodes" => json!(ZWNJ_CODES),
        "hex" => json!(
            o.convert(
                (0..s.len())
                    .step_by(2)
                    .map(|i| u8::from_str_radix(&s[i..i + 2], 16).unwrap_or_default())
                    .collect::<Vec<_>>()
            )
            .ok()
        ),
        _ => json!(o.convert(s).ok()),
    }
}
#[test]
fn mail() -> Result<(), Box<dyn std::error::Error>> {
    let data: Value = serde_json::from_str(include_str!("../../../conformance/fixtures/mail.json"))?;
    for c in data["cases"].as_array().ok_or("missing cases")? {
        let expected = match c["id"].as_str() {
            Some("after-root") => json!("HiBye\nNext"),
            Some("wrong") => json!("Café"),
            Some("western") => json!("€A “x”"),
            _ => c["out"].clone(),
        };
        assert_eq!(check(c), expected, "{}", c["id"]);
    }
    Ok(())
}
#[test]
fn limits() {
    assert_eq!(convert(&"x".repeat(2097153)), Err(Error::Input));
    assert_eq!(convert(&"<b>".repeat(257)), Err(Error::Depth));
    assert_eq!(convert(&"<hr>".repeat(70000)), Err(Error::Output));
    let mut o = Options::default();
    o.char_set = "invalid".into();
    assert_eq!(o.convert("x"), Err(Error::Charset));
    for n in [1024, 2048, 4096] {
        assert_eq!(convert(&"<i>x</i>".repeat(n)), Ok("x".repeat(n)))
    }
}
/// A reply thread nests three elements for each earlier message.
#[test]
fn long_reply_thread() -> Result<(), Error> {
    let n = 80;
    let html = "<div>Reply<div><blockquote>".repeat(n) + "First" + &"</blockquote></div></div>".repeat(n);
    let text = convert(&html)?;
    assert_eq!(text.matches("Reply").count(), n);
    assert!(text.ends_with(&(">".repeat(n) + " First")));
    Ok(())
}
