//! PHP comparisons including damaged mail.
use laravel_rust_email_reply_parser::{Email, Parser, parse_reply};
use serde_json::{Value, json};

#[test]
fn php() -> Result<(), Box<dyn std::error::Error>> {
    let path = std::env::var("REPLY_CASES").unwrap_or_else(|_| "../../conformance/fixtures/mail.json".into());
    let corpus: Value = serde_json::from_slice(&std::fs::read(path)?)?;
    let cases = corpus["cases"].as_array().ok_or("missing cases")?;
    assert!(!cases.is_empty());
    let mut failures = 0;
    for c in cases {
        let mut p = Parser::default();
        if let Some(s) = c["header"].as_str() {
            p.set_quote_headers_regex(&[s])?;
        }
        if let Some(s) = c["signature"].as_str() {
            p.set_signature_regex(s)?;
        }
        if c["builder"] == true {
            p.set_builder(|ds| Email {
                fragments: ds
                    .into_iter()
                    .map(|mut d| {
                        d.lines.push(b"!");
                        d.build()
                    })
                    .collect(),
            });
        }
        let body = hex::decode(c["body"].as_str().ok_or("missing body")?)?;
        let mail = p.parse(&body);
        let parts: Vec<_> = mail
            .fragments
            .iter()
            .map(|f| {
                json!([
                    hex::encode(&f.content),
                    f.hidden,
                    f.signature,
                    f.quoted,
                    f.is_empty()
                ])
            })
            .collect();
        let got = json!({"visible":hex::encode(mail.visible_bytes()),"parts":parts});
        if got != c["out"] {
            failures += 1;
            eprintln!("{} got {got} expected {}", c["id"], c["out"]);
        }
    }
    assert_eq!(failures, 0);
    Ok(())
}

#[test]
fn patterns() -> Result<(), regex::Error> {
    let mut damaged = Parser::default();
    damaged.set_quote_headers_regex(&["(?ms)^(Reply.+?:)$"])?;
    assert_eq!(damaged.parse(b"Reply\n\xff:").visible_bytes(), b"Reply \xff:");
    let original = Parser::default();
    let mut p = Parser::default();
    assert_eq!(original.quote_headers_regex().len(), 21);
    p.set_quote_headers_regex(&original.quote_headers_regex())?
        .set_signature_regex(original.signature_regex())?;
    assert!(p.set_quote_headers_regex(&["("]).is_err());
    assert!(p.set_signature_regex("(").is_err());
    assert_eq!(p.parse("OK\n\nOn Tue wrote:\n> old").visible_text(), "OK");
    assert_eq!(p.parse("OK\n--\nsig").visible_text(), "OK");
    p.set_quote_headers_regex(&[])?;
    assert_eq!(p.parse("On Tue wrote:\n> old").visible_text(), "On Tue wrote:");
    Ok(())
}

#[test]
fn sizes() {
    for n in [2000, 4000, 8000] {
        let body = "x".repeat(n * 100);
        assert_eq!(parse_reply(&format!("{body}\n{}", "> old\n".repeat(n))), body);
    }
}
#[cfg(feature = "laravel")]
#[test]
fn inbound() -> Result<(), regex::Error> {
    use laravel_rust_email_reply_parser::from_env;
    let env = [("REPLY_HEADER", "^(Desk:)$"), ("REPLY_SIGNATURE", "^END$")]
        .into_iter()
        .collect();
    let p = from_env(&env)?;
    for body in [
        "OK\nEND\nTeam",
        "OK\n\nDesk:\n> old",
        "OK\n\nOn Monday wrote:\n> old",
    ] {
        assert_eq!(p.parse(body).visible_text(), "OK");
    }
    Ok(())
}

#[test]
fn missing_body() {
    use laravel_rust_email_reply_parser::{Fragment, read};
    let missing = Email::default();
    assert!(missing.fragments.is_empty());
    assert_eq!(missing.visible_text(), "");
    let empty = read("");
    assert_eq!(empty.fragments.len(), 1);
    assert!(empty.fragments[0].is_empty() && empty.fragments[0].hidden);
    let space = Fragment {
        content: b" ".to_vec(),
        ..Fragment::default()
    };
    assert!(!space.is_empty());
}
