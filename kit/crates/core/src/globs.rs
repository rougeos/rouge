//! Shell globs, as the MIME database and the filters of a file dialog write them: `*`, `?` and `[...]`
//! (with `!` or `^` first for the characters not listed, and ranges), every other character itself.
//! Matched against a name, never a path, so `*` matches `/` too. Case counts.

/// The characters that make a text a pattern.
pub const WILDCARDS: [char; 3] = ['*', '?', '['];

/// What a pattern has for one character of a name.
#[derive(Debug)]
enum Place {
    Any,
    One(char),
    Class { is_negated: bool, ranges: Box<[(char, char)]> },
}

impl Place {
    fn takes(&self, c: char) -> bool {
        match self {
            Place::Any => true,
            Place::One(own) => *own == c,
            Place::Class { is_negated, ranges } => ranges.iter().any(|&(from, to)| from <= c && c <= to) != *is_negated,
        }
    }
}

/// A pattern, read once and matched against many names.
#[derive(Debug)]
pub struct Glob {
    /// What stands between its stars: one part where it has none.
    parts: Vec<Vec<Place>>,
}

impl Glob {
    pub fn new(pattern: &str) -> Glob {
        let p: Vec<char> = pattern.chars().collect();
        let mut parts: Vec<Vec<Place>> = vec![Vec::new()];
        // A `[` that nothing closes is itself, and so is every one after it.
        let mut has_classes = true;
        let mut i = 0;
        while i < p.len() {
            let last = parts.len() - 1;
            if p[i] == '*' {
                // Several stars in a row are one.
                if last == 0 || !parts[last].is_empty() {
                    parts.push(Vec::new());
                }
                i += 1;
                continue;
            }
            let class = if p[i] == '[' && has_classes { class_at(&p, i) } else { None };
            has_classes &= p[i] != '[' || class.is_some();
            let (place, next) = class.unwrap_or((if p[i] == '?' { Place::Any } else { Place::One(p[i]) }, i + 1));
            parts[last].push(place);
            i = next;
        }
        Glob { parts }
    }

    /// Whether the whole of `name` matches.
    pub fn matches(&self, name: &[char]) -> bool {
        let [first, rest @ ..] = self.parts.as_slice() else { return name.is_empty() };
        let [middle @ .., last] = rest else { return first.len() == name.len() && takes(first, name) };
        if name.len() < first.len() + last.len() {
            return false;
        }
        let (start, after) = name.split_at(first.len());
        let (mut between, end) = after.split_at(after.len() - last.len());
        if !takes(last, end) || !takes(first, start) {
            return false;
        }
        // The first place where a part fits leaves the most for the parts after it. None of these is
        // empty: `new` takes several stars in a row as one.
        middle.iter().all(|part| {
            let at = between.windows(part.len()).position(|w| takes(part, w));
            if let Some(at) = at {
                between = &between[at + part.len()..];
            }
            at.is_some()
        })
    }
}

/// Whether each place takes its character of `chars`, which has as many.
fn takes(places: &[Place], chars: &[char]) -> bool {
    places.iter().zip(chars).all(|(p, &c)| p.takes(c))
}

/// The `[...]` at `p[start]`, and where the pattern goes on after it; None when nothing closes it.
fn class_at(p: &[char], start: usize) -> Option<(Place, usize)> {
    let is_negated = matches!(p.get(start + 1), Some('!' | '^'));
    let first = start + 1 + usize::from(is_negated);
    let mut ranges = Vec::new();
    let mut i = first;
    while i < p.len() {
        // A `]` that comes first is one of the characters.
        if p[i] == ']' && i > first {
            return Some((Place::Class { is_negated, ranges: ranges.into() }, i + 1));
        }
        if i + 2 < p.len() && p[i + 1] == '-' && p[i + 2] != ']' {
            ranges.push((p[i], p[i + 2]));
            i += 3;
        } else {
            ranges.push((p[i], p[i]));
            i += 1;
        }
    }
    None
}

#[cfg(test)]
pub mod tests {
    use super::*;

    fn matches(pattern: &str, name: &str) -> bool {
        Glob::new(pattern).matches(&name.chars().collect::<Vec<_>>())
    }

    #[test]
    fn globs_match_as_a_shell_does() {
        assert!(matches("*.txt", "notes.txt"));
        assert!(matches("*.txt", ".txt"));
        assert!(!matches("*.txt", "notes.txt.bak"));
        assert!(!matches("*.txt", "notes.TXT"));
        assert!(matches("*.tar.gz", "a.b.tar.gz"));
        assert!(matches("readme*", "readme"));
        assert!(matches("a?c", "abc"));
        assert!(!matches("a?c", "ac"));
        assert!(matches("*.[0-9]mod", "song.4mod"));
        assert!(!matches("*.[0-9]mod", "song.xmod"));
        assert!(matches("*.[!0-9]x", "a.bx"));
        assert!(!matches("*.[!0-9]x", "a.1x"));
        assert!(matches("[]]", "]"));
        assert!(matches("[]-a]", "_"));
        assert!(matches("a[b", "a[b"));
        assert!(matches("a[b[c", "a[b[c"));
        assert!(matches("", ""));
        assert!(!matches("", "a"));
        assert!(matches("*", ""));
        assert!(matches("***", "abc"));
        assert!(!matches("?", ""));
        assert!(matches("*a*b*c", "xxaxxbxxc"));
        assert!(!matches("*a*b*c", "xxaxxbxx"));
        assert!(!matches("ab*bc", "abc"));
        assert!(matches("*.été", "x.été"));
        // How the toolkits write a pattern for any case.
        for name in ["a.ico", "a.ICO", "a.Ico"] {
            assert!(matches("*.[iI][cC][oO]", name), "{name}");
        }
        assert!(!matches("*.[iI][cC][oO]", "a.icon"));
    }

    /// The numbers of a fixed sequence (xorshift), so that a failure comes again.
    pub struct Numbers(pub u64);

    impl Numbers {
        pub fn below(&mut self, n: usize) -> usize {
            self.0 ^= self.0 << 13;
            self.0 ^= self.0 >> 7;
            self.0 ^= self.0 << 17;
            (self.0 % n as u64) as usize
        }

        pub fn text(&mut self, of: &[&str], most: usize) -> String {
            (0..self.below(most + 1)).map(|_| of[self.below(of.len())]).collect()
        }
    }

    /// The meaning of a pattern with nothing clever in it, and nothing taken from the code above: each star
    /// tried at every length.
    pub fn plainly(p: &[char], n: &[char]) -> bool {
        let Some(&c) = p.first() else { return n.is_empty() };
        if c == '*' {
            return (0..=n.len()).any(|k| plainly(&p[1..], &n[k..]));
        }
        let Some(&own) = n.first() else { return false };
        let is_negated = c == '[' && matches!(p.get(1), Some('!' | '^'));
        let list = 1 + usize::from(is_negated);
        let close = if c == '[' { (list + 1..p.len()).find(|&i| p[i] == ']') } else { None };
        let (is_taken, rest) = match close {
            Some(close) => (is_listed(&p[list..close], own) != is_negated, &p[close + 1..]),
            None => (c == '?' || c == own, &p[1..]),
        };
        is_taken && plainly(rest, &n[1..])
    }

    fn is_listed(list: &[char], c: char) -> bool {
        match list {
            [from, '-', to, rest @ ..] => (*from..=*to).contains(&c) || is_listed(rest, c),
            [one, rest @ ..] => *one == c || is_listed(rest, c),
            [] => false,
        }
    }

    #[test]
    fn a_glob_read_once_says_what_its_pattern_says() {
        let mut numbers = Numbers(942);
        let mut matched = 0;
        for _ in 0..200_000 {
            let pattern = numbers.text(&["a", "b", ".", "*", "*", "?", "[", "]", "!", "-", "[ab]", "[!a]", "[a-c]", "[^a-c]"], 7);
            let name = numbers.text(&["a", "b", "c", ".", "[", "-"], 7);
            let (p, n): (Vec<char>, Vec<char>) = (pattern.chars().collect(), name.chars().collect());
            let is_match = plainly(&p, &n);
            matched += usize::from(is_match);
            assert_eq!(Glob::new(&pattern).matches(&n), is_match, "{pattern:?} against {name:?}");
        }
        assert!(matched > 10_000, "only {matched} matched: the texts are too far apart to say much");
    }
}
