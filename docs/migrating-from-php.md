# Migrating from PHP

| PHP 2.10.0 | Rust |
| --- | --- |
| `EmailReplyParser::read` | `read` |
| `EmailReplyParser::parseReply` | `parse_reply` |
| `EmailParser::parse` | `Parser::default().parse` |
| `getQuoteHeadersRegex / setQuoteHeadersRegex` | `quote_headers_regex / set_quote_headers_regex` |
| `getSignatureRegex / setSignatureRegex` | `signature_regex / set_signature_regex` |
| `createEmail / FragmentDTO` | `Parser::set_builder / FragmentDto::build` |
| `Email::getFragments / getVisibleText` | `fragments / visible_text` |
| `getContent / __toString` | `content / Display` |
| `isHidden / isSignature / isQuoted / isEmpty` | `hidden / signature / quoted / is_empty` |

The parser normalizes CRLF and CR to LF. For each of 21 patterns in order it folds every literal copy of the first matching capture onto one line. It reads upward, keeping hidden parts in reading order. A line starting with `>` is quoted. A signature closes when the parser reaches a preceding line. A marker on the first line can remain visible.

The defaults recognize English, French, Spanish, Catalan, Italian, Russian, Ukrainian, Dutch, Polish, Scandinavian, German, Chinese, Korean and Japanese headers and numeric dates. Mobile footers, dashes, underscores and rows of at least 30 equals signs can start signatures. Whitespace alone and the string `0` can act as separators. A fragment is empty only when removing LF leaves zero bytes.

The default expressions keep their PHP spelling. Custom headers and signatures use Rust regex syntax without PHP delimiters. Invalid expressions return an error. Use a first capture for wrapped headers. Custom expressions start in byte mode. Use `(?u)` for Unicode matching. Native matching does not reproduce PHP runtime PCRE resource limits.

The API takes text or bytes. For a missing body, construct an empty email. An empty string produces one hidden fragment. Use `visible_bytes()` to preserve malformed UTF-8. Text output substitutes U+FFFD.
