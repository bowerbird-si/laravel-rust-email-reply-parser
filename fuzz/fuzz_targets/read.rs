#![no_main]
use laravel_rust_email_reply_parser::read;
use libfuzzer_sys::fuzz_target;

fuzz_target!(|body: &[u8]| {
    let mail = read(body);
    for f in mail.fragments {
        assert!(f.hidden || !(f.quoted || f.signature || f.is_empty()));
    }
});
