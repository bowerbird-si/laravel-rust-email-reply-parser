#![no_main]
use laravel_rust_email_reply_parser::Parser;
use libfuzzer_sys::fuzz_target;

fuzz_target!(|body: &[u8]| {
    let mut p = Parser::default();
    if p.set_quote_headers_regex(&["(?ms)^(Reply.+?:)$"]).is_ok() && p.set_signature_regex("^END$").is_ok() {
        assert_eq!(p.parse(body), p.parse(body));
    }
});
