// Port of willdurand/email-reply-parser 2.10.0 (MIT). See NOTICE.

//! Extract replies from decoded plain text mail.
//!
//! ```
//! use laravel_rust_email_reply_parser::{read, parse_reply};
//! assert_eq!(parse_reply("OK\n> old"), "OK");
//! assert!(read("OK\n> old").fragments[1].quoted);
//! ```
#![forbid(unsafe_code)]
mod defaults;
mod scan;
use defaults::{HEADERS, NATIVE, SIGNATURE};
use regex::bytes::{Regex, RegexBuilder};
use std::sync::{Arc, LazyLock};

/// PHP Fragment, with public fields for the four getters.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Fragment {
    /// Original bytes, including any malformed UTF-8.
    pub content: Vec<u8>,
    /// Omitted by Email::visible_text.
    pub hidden: bool,
    /// Begins a signature.
    pub signature: bool,
    /// Belongs to quoted history.
    pub quoted: bool,
}
impl Fragment {
    /// Fragment::isEmpty ignores only line feeds.
    pub fn is_empty(&self) -> bool {
        self.content.iter().all(|&c| c == b'\n')
    }
}
impl std::fmt::Display for Fragment {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&String::from_utf8_lossy(&self.content))
    }
}
/// Email::getFragments in reading order.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Email {
    /// Visible and hidden fragments.
    pub fragments: Vec<Fragment>,
}

fn trim(mut s: &[u8]) -> &[u8] {
    while matches!(s.last(), Some(0 | 9 | 10 | 11 | 13 | 32)) {
        s = &s[..s.len() - 1]
    }
    s
}
impl Email {
    /// Byte-preserving Email::getVisibleText.
    pub fn visible_bytes(&self) -> Vec<u8> {
        let mut out = Vec::new();
        for (i, p) in self.fragments.iter().filter(|p| !p.hidden).enumerate() {
            if i > 0 {
                out.push(b'\n')
            }
            out.extend_from_slice(&p.content);
        }
        out.truncate(trim(&out).len());
        out
    }
    /// Email::getVisibleText, replacing malformed UTF-8 with U+FFFD.
    pub fn visible_text(&self) -> String {
        String::from_utf8_lossy(&self.visible_bytes()).into_owned()
    }
}

/// PHP FragmentDTO before the final leading newline is removed.
#[derive(Clone, Debug)]
pub struct FragmentDto<'a> {
    /// Lines in reading order.
    pub lines: Vec<&'a [u8]>,
    /// Whether to omit the fragment.
    pub hidden: bool,
    /// Signature flag.
    pub signature: bool,
    /// Quote flag.
    pub quoted: bool,
}
impl FragmentDto<'_> {
    /// Default createEmail conversion for a single part.
    pub fn build(self) -> Fragment {
        let mut lines = self.lines.as_slice();
        if lines.len() > 1 && lines[0].is_empty() {
            lines = &lines[1..]
        }
        Fragment {
            content: lines.join(&b'\n'),
            hidden: self.hidden,
            signature: self.signature,
            quoted: self.quoted,
        }
    }
}
#[derive(Clone)]
enum Rule {
    Scan(usize),
    Pattern(Regex, bool),
}
impl Rule {
    fn capture<'a>(&self, s: &'a [u8]) -> Option<&'a [u8]> {
        match self {
            Self::Scan(id) => scan::scan(s, *id),
            Self::Pattern(re, utf) => {
                if *utf && std::str::from_utf8(s).is_err() {
                    return None;
                }
                re.captures(s).map(|c| c.get(1).map_or(&[][..], |m| m.as_bytes()))
            }
        }
    }
}
type Builder = dyn Fn(Vec<FragmentDto<'_>>) -> Email + Send + Sync;
/// Reusable EmailParser. Start with `Parser::default()`.
#[derive(Clone)]
pub struct Parser {
    headers: Vec<(String, Rule)>,
    signature: (String, Regex),
    builder: Arc<Builder>,
}
fn builtin(s: &str) -> Regex {
    Regex::new(s).unwrap_or_else(|e| panic!("invalid built-in header: {e}"))
}
static DEFAULT: LazyLock<Parser> = LazyLock::new(|| Parser {
    headers: HEADERS
        .iter()
        .enumerate()
        .map(|(i, &(s, p, u))| {
            (
                s.to_owned(),
                if i < 5 {
                    Rule::Scan(i)
                } else {
                    Rule::Pattern(builtin(p), u)
                },
            )
        })
        .collect(),
    signature: (SIGNATURE.to_owned(), builtin(NATIVE)),
    builder: Arc::new(|parts| Email {
        fragments: parts.into_iter().map(FragmentDto::build).collect(),
    }),
});
impl Default for Parser {
    fn default() -> Self {
        DEFAULT.clone()
    }
}
impl Parser {
    /// EmailParser::getQuoteHeadersRegex, in application order.
    pub fn quote_headers_regex(&self) -> Vec<&str> {
        self.headers.iter().map(|(s, _)| s.as_str()).collect()
    }
    /// Replace quote headers atomically. Use a first capture for folding.
    pub fn set_quote_headers_regex(&mut self, patterns: &[&str]) -> Result<&mut Self, regex::Error> {
        let mut rules = Vec::new();
        for &s in patterns {
            if let Some(item) = DEFAULT.headers.iter().find(|(h, _)| h == s) {
                rules.push(item.clone())
            } else {
                rules.push((
                    s.to_owned(),
                    Rule::Pattern(RegexBuilder::new(s).unicode(false).build()?, false),
                ))
            }
        }
        self.headers = rules;
        Ok(self)
    }
    /// EmailParser::getSignatureRegex.
    pub fn signature_regex(&self) -> &str {
        &self.signature.0
    }
    /// Replace the signature expression, for example `^END$`.
    pub fn set_signature_regex(&mut self, s: &str) -> Result<&mut Self, regex::Error> {
        self.signature = (
            s.to_owned(),
            RegexBuilder::new(if s == SIGNATURE { NATIVE } else { s })
                .unicode(false)
                .build()?,
        );
        Ok(self)
    }
    /// Override createEmail. The closure receives all parts in reading order.
    pub fn set_builder(
        &mut self,
        b: impl Fn(Vec<FragmentDto<'_>>) -> Email + Send + Sync + 'static,
    ) -> &mut Self {
        self.builder = Arc::new(b);
        self
    }
    fn header(&self, s: &[u8]) -> bool {
        self.headers.iter().any(|(_, r)| r.capture(s).is_some())
    }

    /// EmailParser::parse for decoded text or arbitrary bytes.
    pub fn parse(&self, body: impl AsRef<[u8]>) -> Email {
        let mut text = Vec::new();
        let mut cr = false;
        for &b in body.as_ref() {
            if !(cr && b == b'\n') {
                text.push(if b == b'\r' { b'\n' } else { b })
            }
            cr = b == b'\r';
        }
        for (_, r) in &self.headers {
            if let Some(capture) = r.capture(&text)
                && capture.contains(&b'\n')
            {
                let mut out = text.clone();
                for pos in memchr::memmem::find_iter(&text, capture) {
                    for c in &mut out[pos..pos + capture.len()] {
                        if *c == b'\n' {
                            *c = b' '
                        }
                    }
                }
                text = out;
            }
        }
        let sig = &self.signature.1;
        let mut parts = Vec::new();
        let mut current: Vec<&[u8]> = Vec::new();
        let mut quoted = false;
        for mut line in text.rsplit(|&c| c == b'\n') {
            if !sig.is_match(line) {
                line = trim(line)
            }
            let blank = line.is_empty() || line == b"0";
            let q = line.starts_with(b">");
            if let Some(first) = current.last() {
                let signature = sig.is_match(first);
                let header = !signature && blank && self.header(first);
                if signature || header || (q != quoted && !(quoted && (blank || self.header(line)))) {
                    parts.push(part(std::mem::take(&mut current), quoted || header, signature));
                }
            }
            if current.is_empty() {
                quoted = q
            }
            current.push(line);
        }
        parts.push(part(current, quoted, false));
        parts.reverse();
        (self.builder)(parts)
    }
}
fn part(mut lines: Vec<&[u8]>, quoted: bool, signature: bool) -> FragmentDto<'_> {
    lines.reverse();
    let hidden = quoted || signature || lines.iter().all(|s| s.is_empty());
    FragmentDto {
        lines,
        hidden,
        quoted,
        signature,
    }
}
/// EmailReplyParser::read, retaining every fragment.
pub fn read(body: impl AsRef<[u8]>) -> Email {
    DEFAULT.parse(body)
}
/// EmailReplyParser::parseReply for UTF-8 mail.
pub fn parse_reply(body: &str) -> String {
    read(body).visible_text()
}

/// Read REPLY_SIGNATURE and append REPLY_HEADER from Laravel configuration.
#[cfg(feature = "laravel")]
pub fn from_env(env: &laravel::config::Env) -> Result<Parser, regex::Error> {
    let mut p = Parser::default();
    if let Some(s) = env.get::<String>("REPLY_SIGNATURE") {
        p.set_signature_regex(&s)?;
    }
    if let Some(s) = env.get::<String>("REPLY_HEADER") {
        let mut headers = DEFAULT.quote_headers_regex();
        headers.push(&s);
        p.set_quote_headers_regex(&headers)?;
    }
    Ok(p)
}
