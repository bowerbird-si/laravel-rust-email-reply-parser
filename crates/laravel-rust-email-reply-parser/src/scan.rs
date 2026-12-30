// Port of willdurand/email-reply-parser 2.10.0 (MIT). See NOTICE.

use memchr::memmem::Finder;

fn word(c: u8) -> bool {
    c.is_ascii_alphanumeric() || c == b'_'
}

// One "wrote:" that can end a header or stop the search.
struct Closing {
    // Where the verb starts.
    at: usize,
    // After the colon, when the line ends there.
    end: Option<usize>,
    // Starts at a word boundary, which stops the search.
    word: bool,
    // The last separate start word before `at`.
    start: Option<usize>,
}

// List the closings in reading order, so scan visits each part of the body once.
fn closings(s: &[u8], start: &[u8], stop: &[u8], space: bool) -> Vec<Closing> {
    let mut out = Vec::new();
    let (starts, stops) = (Finder::new(start), Finder::new(stop));
    let mut starts = starts
        .find_iter(s)
        .filter(|&i| (i == 0 || !word(s[i - 1])) && !s.get(i + start.len()).copied().is_some_and(word))
        .peekable();
    let mut last = None;
    for j in stops.find_iter(s) {
        let mut k = j + stop.len();
        if matches!(s.get(k), Some(b' ' | 9..=13)) {
            k += 1
        } else if space && s[k..].starts_with(b"\xc2\xa0") {
            k += 2
        }
        if j == 0 || s.get(k) != Some(&b':') {
            continue;
        }
        let end = matches!(s.get(k + 1), None | Some(b'\n')).then_some(k + 1);
        let word = word(s[j - 1]) != word(s[j]);
        if end.is_none() && !word {
            continue;
        }
        while let Some(i) = starts.next_if(|&i| i < j) {
            last = Some(i)
        }
        out.push(Closing {
            at: j,
            end,
            word,
            start: last,
        });
    }
    out
}

// Match the five tempered PCRE expressions. Try the longest prefix
// first. A word boundary can stop the search even before a failing $.
pub(super) fn scan(s: &[u8], index: usize) -> Option<&[u8]> {
    let start = ["On", "Le", "El", "El", "Il"][index].as_bytes();
    let stop = ["wrote", "écrit", "escribió", "ha escrit", "scritto"][index].as_bytes();
    let all = closings(s, start, stop, matches!(index, 0 | 1 | 4));
    let mut ends = all.as_slice();
    for base in 0..s.len() {
        if ends.is_empty() {
            break;
        }
        if base > 0 && s[base - 1] != b'\n' {
            continue;
        }
        while let [first, rest @ ..] = ends
            && first.at < base + start.len()
        {
            ends = rest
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
            for c in ends.iter().skip_while(|c| c.at < b) {
                if c.at > b + 1000 || c.start.is_some_and(|i| i >= b) {
                    break;
                }
                end = c.end.or(end);
                if c.word {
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
