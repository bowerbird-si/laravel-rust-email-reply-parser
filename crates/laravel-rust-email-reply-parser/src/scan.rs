// Port of willdurand/email-reply-parser 2.10.0 (MIT). See NOTICE.

fn word(c: u8) -> bool {
    c.is_ascii_alphanumeric() || c == b'_'
}

// Match the five tempered PCRE expressions. Try the longest prefix
// first. A word boundary can stop the search even before a failing $.
pub(super) fn scan(s: &[u8], index: usize) -> Option<&[u8]> {
    let start = ["On", "Le", "El", "El", "Il"][index].as_bytes();
    let stop = ["wrote", "écrit", "escribió", "ha escrit", "scritto"][index].as_bytes();
    for base in 0..s.len() {
        if base > 0 && s[base - 1] != b'\n' {
            continue;
        }
        for a in (base..=(base + 5).min(s.len())).rev() {
            if !s[a..].starts_with(start) {
                continue;
            }
            let b = a + start.len();
            if index == 1 && s.get(b).copied().is_some_and(word) {
                continue;
            }
            let mut end = None;
            for j in b..(b + 1001).min(s.len()) {
                if !word(s[j - 1])
                    && s[j..].starts_with(start)
                    && !s.get(j + start.len()).copied().is_some_and(word)
                {
                    break;
                }
                if !s[j..].starts_with(stop) {
                    continue;
                }
                let mut k = j + stop.len();
                if matches!(s.get(k), Some(b' ' | 9..=13)) {
                    k += 1
                } else if matches!(index, 0 | 1 | 4) && s[k..].starts_with(b"\xc2\xa0") {
                    k += 2
                }
                if s.get(k) != Some(&b':') {
                    continue;
                }
                if matches!(s.get(k + 1), None | Some(b'\n')) {
                    end = Some(k + 1)
                }
                if word(s[j - 1]) != word(s[j]) {
                    break;
                }
            }
            if let Some(k) = end {
                return Some(&s[a..k]);
            }
        }
    }
    None
}
