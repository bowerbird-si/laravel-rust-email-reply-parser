//! Extract a reply from the decoded plain text part of inbound mail.
use laravel_rust_email_reply_parser::parse_reply;

fn main() {
    let body = "Tuesday works.\n\nOn Monday, Desk wrote:\n> When?";
    assert_eq!(parse_reply(body), "Tuesday works.");
}
