# Extract an inbound reply

Install the package for Laravel for Rust 0.7.

```sh
cargo add laravel-rust-email-reply-parser@0.1
```

Fetch a message with [laravel-rust-imap](https://github.com/bowerbird-si/laravel-rust-imap), then use [laravel-rust-mail-mime](https://github.com/bowerbird-si/laravel-rust-mail-mime) to decode its plain text part. Both steps are optional if the inbound handler already supplies text. Neither package is a dependency.

Pass that text as `body` in the following example. The ticket comment should contain only “Tuesday works.”

```rust
//! Extract a reply from the decoded plain text part of inbound mail.
use laravel_rust_email_reply_parser::parse_reply;

fn main() {
    let body = "Tuesday works.\n\nOn Monday, Desk wrote:\n> When?";
    assert_eq!(parse_reply(body), "Tuesday works.");
}
```

## Application settings

Call `from_env(&env)` with a Laravel `config::Env`. Disable default features for the framework-free parser. Set `REPLY_HEADER` to `^(Desk:)$` to recognize an additional header. Set `REPLY_SIGNATURE` to `^END$` to replace the standard signature markers. Check the returned error at startup and reuse the configured parser across messages.

Call `p.parse(body).visible_text()` in the handler. For a body containing “OK”, “END” and “Team” on separate lines, the result is “OK”.

See [the PHP mapping](migrating-from-php.md) and [input handling](security.md).
