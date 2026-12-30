//! Convert HTML mail with the formatting rules of soundasleep/html2text.
//! ```
//! use laravel_rust_html_to_text_core::convert;
//! assert_eq!(convert("Hi<br>there")?, "Hi\nthere");
//! # Ok::<(), laravel_rust_html_to_text_core::Error>(())
//! ```
#![forbid(unsafe_code)]
use html5gum::{DefaultEmitter, Token, Tokenizer};
use std::fmt;
const MAX: usize = 1 << 20;
const TRIM: &[char] = &[' ', '\t', '\n', '\r', '\0', '\x0b'];

/// Errors from conversion, without the original message.
#[derive(Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Error {
    /// More than two MiB of input.
    Input,
    /// More than 256 open elements.
    Depth,
    /// Rendered text or intermediate work exceeded the limit.
    Output,
    /// No supported encoding decoded the bytes.
    Charset,
}
impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Input => "reduce HTML to 2 MiB or less",
            Self::Depth => "reduce nesting to 256 elements or fewer",
            Self::Output => "reduce text or nested quotes",
            Self::Charset => "select a matching character set",
        })
    }
}
impl std::error::Error for Error {}

/// Html2Text::defaultOptions. Set fields on a default instance.
#[derive(Clone, Debug)]
#[non_exhaustive]
pub struct Options {
    /// Recover undecodable bytes with replacement characters.
    pub ignore_errors: bool,
    /// Omit destinations when a link has a label.
    pub drop_links: bool,
    /// Encoding label or comma-separated preference list.
    pub char_set: String,
}
impl Default for Options {
    fn default() -> Self {
        Self {
            ignore_errors: false,
            drop_links: false,
            char_set: "auto".into(),
        }
    }
}
impl From<bool> for Options {
    fn from(ignore_errors: bool) -> Self {
        Self {
            ignore_errors,
            ..Self::default()
        }
    }
}
/// Html2Text::convert with default options.
pub fn convert(html: &str) -> Result<String, Error> {
    Options::default().convert(html)
}
impl Options {
    /// Convert a message, including legacy encoded bytes.
    pub fn convert(&self, bytes: impl AsRef<[u8]>) -> Result<String, Error> {
        let b = bytes.as_ref();
        if b.len() > 2 * MAX {
            return Err(Error::Input);
        }
        if self.char_set.len() > 256 {
            return Err(Error::Charset);
        }
        let mut source = None;
        for name in self.char_set.split(',').take(8).map(str::trim) {
            let enc = match name {
                "" | "auto" | "0" => {
                    if std::str::from_utf8(b).is_ok() {
                        encoding_rs::UTF_8
                    } else {
                        encoding_rs::WINDOWS_1252
                    }
                }
                _ => encoding_rs::Encoding::for_label(name.as_bytes()).ok_or(Error::Charset)?,
            };
            let (s, bad) = enc.decode_without_bom_handling(b);
            if !bad || self.ignore_errors {
                source = Some(s);
                break;
            }
        }
        let source = source.ok_or(Error::Charset)?;
        let office = is_office_document(&source);
        let mut s = fix_newlines(&source);
        if office {
            s = s.replace("<o:p>", "").replace("</o:p>", "")
        }
        let s = s.trim_matches(TRIM);
        if s == "0" {
            return Ok(String::new());
        }
        let mut emitter = DefaultEmitter::<()>::default();
        emitter.naively_switch_states(true);
        let mut doc = Document {
            stack: vec![Frame::default()],
            work: 0,
            office,
            drop_links: self.drop_links,
        };
        for token in Tokenizer::new_with_emitter(s, emitter).flatten() {
            match token {
                Token::StartTag(t) => {
                    let name = string(&t.name);
                    doc.imply(&name)?;
                    if doc.stack.len() > 256 {
                        return Err(Error::Depth);
                    }
                    let attr = |key: &str| {
                        t.attributes
                            .get(key.as_bytes())
                            .map(|v| string(&v.value))
                            .unwrap_or_default()
                    };
                    let void = t.self_closing
                        || matches!(
                            name.as_str(),
                            "area"
                                | "base"
                                | "br"
                                | "col"
                                | "embed"
                                | "hr"
                                | "img"
                                | "input"
                                | "link"
                                | "meta"
                                | "param"
                                | "source"
                                | "track"
                                | "wbr"
                        );
                    let pre = doc.top()?.pre || name == "pre";
                    doc.stack.push(Frame {
                        name,
                        pre,
                        title: attr("title"),
                        href: attr("href"),
                        alt: attr("alt"),
                        named: !attr("name").is_empty(),
                        mso: attr("class") == "MsoNormal",
                        ..Frame::default()
                    });
                    if void {
                        doc.finish()?
                    }
                }
                Token::EndTag(t) => {
                    let name = string(&t.name);
                    doc.close(&name, &[])?;
                    if name == "html" && doc.stack.len() == 1 {
                        doc.top()?.prev.clear()
                    }
                }
                Token::String(t) => doc.top()?.text(&string(&t.value))?,
                Token::Comment(_) => doc.top()?.add("#comment", "")?,
                _ => (),
            }
        }
        while doc.stack.len() > 1 {
            doc.finish()?
        }
        Ok(process_whitespace_newlines(&doc.top()?.out))
    }
}
fn string(b: &[u8]) -> String {
    String::from_utf8_lossy(b).into_owned()
}
/// Html2Text::isOfficeDocument checks the namespace marker.
pub fn is_office_document(s: &str) -> bool {
    s.contains("urn:schemas-microsoft-com:office")
}
/// Html2Text::fixNewlines normalizes CRLF and CR.
pub fn fix_newlines(s: &str) -> String {
    s.replace("\r\n", "\n").replace('\r', "\n")
}
/// Html2Text::nbspCodes includes the literal escape spelling.
pub const NBSP_CODES: [&str; 2] = ["\u{a0}", r"\u00a0"];
/// Html2Text::zwnjCodes includes the literal escape spelling.
pub const ZWNJ_CODES: [&str; 2] = ["\u{200c}", r"\u200c"];
fn render(s: &str) -> String {
    s.replace(NBSP_CODES[0], " ")
        .replace(NBSP_CODES[1], " ")
        .replace(ZWNJ_CODES[0], "")
        .replace(ZWNJ_CODES[1], "")
}
/// Html2Text::isWhitespace after character substitutions.
pub fn is_whitespace(s: &str) -> bool {
    render(s).trim_matches([' ', '\t', '\r', '\n']).is_empty()
}
fn trailing(s: &str) -> String {
    s.split_inclusive('\n')
        .map(|l| match l.strip_suffix('\n') {
            Some(t) => format!("{}\n", t.trim_end_matches([' ', '\t'])),
            None => l.into(),
        })
        .collect()
}
/// Html2Text::processWhitespaceNewlines cleans tabs and blank lines.
pub fn process_whitespace_newlines(s: &str) -> String {
    let mut out = String::new();
    for c in s.chars() {
        if c == '\t' {
            out.truncate(out.trim_end_matches(' ').len())
        }
        if c == ' ' && out.ends_with('\t') {
            continue;
        }
        out.push(c)
    }
    let clean = out
        .trim_start_matches(TRIM)
        .split('\n')
        .map(|l| l.trim_start_matches([' ', '\t']))
        .collect::<Vec<_>>()
        .join("\n");
    let clean = fix_newlines(&trailing(render(&clean).trim_end_matches(TRIM)));
    out.clear();
    for c in clean.chars() {
        if c != '\n' || !out.ends_with("\n\n") {
            out.push(c)
        }
    }
    out
}
fn truth(s: &str) -> bool {
    !s.is_empty() && s != "0"
}
#[derive(Default)]
struct Frame {
    name: String,
    title: String,
    href: String,
    alt: String,
    named: bool,
    mso: bool,
    pre: bool,
    out: String,
    prev: String,
    end: usize,
}
impl Frame {
    fn add(&mut self, tag: &str, s: &str) -> Result<(), Error> {
        if self.out.len() + s.len() > 4 * MAX {
            return Err(Error::Output);
        }
        let start = self.out.len();
        self.out.push_str(s);
        if tag != "#text" || !is_whitespace(s) {
            self.end = if tag == "br" && self.prev == "#text" {
                start
            } else {
                self.out.len()
            };
            self.prev = tag.into()
        }
        Ok(())
    }
    fn text(&mut self, s: &str) -> Result<(), Error> {
        let s = render(s);
        let mut out = String::new();
        if self.pre {
            out = trailing(&format!("\n{}\n", s.trim_matches([' ', '\n', '\r', '\t']))).replace('\n', "\r")
        } else {
            for c in s.chars() {
                if matches!(c, ' ' | '\t' | '\r' | '\n' | '\x0c') {
                    if !out.ends_with(' ') {
                        out.push(' ')
                    }
                } else {
                    out.push(c)
                }
            }
            if matches!(self.prev.as_str(), "p" | "div") && !is_whitespace(&out) {
                out.insert(0, '\n')
            }
        }
        self.add("#text", &out)
    }
    fn link(&self, drop: bool) -> String {
        let mut label = self.out.trim_matches(TRIM);
        let bracket = label.starts_with('[') && label.ends_with(']');
        if bracket {
            label = &label[1..label.len() - 1]
        }
        if (bracket || !truth(label)) && truth(&self.title) {
            label = &self.title
        }
        let href = &self.href;
        if href.is_empty() {
            if self.named && !drop {
                return format!("[{label}]");
            }
        } else if !["", "mailto:", "http://", "https://"]
            .iter()
            .any(|p| href.strip_prefix(p) == Some(label))
        {
            if !truth(label) {
                return href.clone();
            }
            if !drop {
                return format!("[{label}]({href})");
            }
        }
        label.into()
    }
}
struct Document {
    stack: Vec<Frame>,
    work: usize,
    office: bool,
    drop_links: bool,
}
impl Document {
    fn top(&mut self) -> Result<&mut Frame, Error> {
        self.stack.last_mut().ok_or(Error::Depth)
    }
    fn close(&mut self, tag: &str, stop: &[&str]) -> Result<(), Error> {
        for i in (1..self.stack.len()).rev() {
            let n = self.stack[i].name.as_str();
            if stop.contains(&n) {
                break;
            }
            if n == tag {
                while self.stack.len() > i {
                    self.finish()?
                }
                break;
            }
        }
        Ok(())
    }
    fn imply(&mut self, n: &str) -> Result<(), Error> {
        if !matches!(n, "title" | "meta" | "style" | "link" | "script" | "head") {
            self.close("head", &[])?
        }
        match n {
            "p" | "div" | "h1" | "h2" | "h3" | "h4" | "h5" | "h6" | "ul" | "ol" | "pre" | "table"
            | "blockquote" => self.close("p", &["table"])?,
            "li" => self.close("li", &["ul", "ol"])?,
            "td" | "th" => {
                self.close("td", &["table", "tr"])?;
                self.close("th", &["table", "tr"])?
            }
            "tr" => self.close("tr", &["table"])?,
            "a" => self.close("a", &[])?,
            _ => (),
        }
        Ok(())
    }
    fn finish(&mut self) -> Result<(), Error> {
        let mut f = self.stack.pop().ok_or(Error::Depth)?;
        f.out.truncate(f.end);
        self.work += f.out.len();
        if self.work > 32 * MAX {
            return Err(Error::Output);
        }
        let prev = !self.top()?.prev.is_empty();
        let s = match f.name.as_str() {
            "style" | "head" | "title" | "meta" | "script" => String::new(),
            "hr" => format!("{}{}\n", if prev { "\n" } else { "" }, "-".repeat(63)),
            "p" if self.office && f.mso => format!("{}\n", f.out),
            "p" | "h1" | "h2" | "h3" | "h4" | "h5" | "h6" | "pre" => format!("\n\n{}\n\n", f.out),
            "ol" | "ul" => format!("\n\n{}", f.out),
            "th" | "td" => format!("\t{}", f.out),
            "div" if prev => format!("\n{}", f.out),
            "tr" => format!("\n{}", f.out),
            "li" => format!("- {}\n", f.out),
            "br" => "\n".into(),
            "img" => {
                let t = if truth(&f.title) { &f.title } else { &f.alt };
                if truth(t) { format!("[{t}]") } else { String::new() }
            }
            "a" => f.link(self.drop_links),
            "blockquote" => {
                let q = process_whitespace_newlines(&f.out);
                format!("\n\n> {}\n\n", q.replace('\n', "\n> ")).replace("\n> >", "\n>>")
            }
            _ => f.out,
        };
        self.top()?.add(&f.name, &s)
    }
}
