//! A desktop entry, as far as an app's name needs it: its `Name` in the session's language and the
//! window class it says its windows have (the Desktop Entry Specification). And whether it says that
//! its windows are not to be pictured: that it is a web browser, or there for security.
//!
//! Any process of the person can write one, so nothing here trusts it: the bytes are read once
//! from start to end, up to the first group's end, and a line that is not understood is passed
//! over. The caller bounds the bytes (folders.rs); what comes out is bounded here.
use crate::player::clean;

/// The longest name given, in characters: a bound on what is sent, not a look.
pub const MAX_NAME: usize = 64;
/// The longest id: a desktop file's id is a file's name.
pub const MAX_ID: usize = 255;
/// The longest icon, in bytes: a path's most.
const MAX_ICON: usize = 4096;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    /// Cleaned and cut, never empty.
    pub name: String,
    /// `StartupWMClass`: the id its windows have, where that is not the file's own.
    pub window_class: Option<String>,
    /// `Icon` as it is written: a name in a theme, or a path (icons.rs).
    pub icon: Option<String>,
    /// `NoDisplay`: a list of apps to start leaves it out.
    pub is_unlisted: bool,
    /// `Categories` or `MimeType` has one of `UNPICTURED`.
    pub is_unpictured: bool,
}

/// What an entry says of an app whose windows are not to be kept as pictures for the next start
/// (docs/proposals/hidden-from-captures.md): a browser, by its category or by the links it opens, and
/// what is there for security, as most that keep passwords are.
const UNPICTURED: [&[u8]; 4] = [b"WebBrowser", b"Security", b"x-scheme-handler/http", b"x-scheme-handler/https"];

/// What an entry says of its id.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Said {
    App(Entry),
    /// `Hidden`: the app was removed here, whatever a folder further on says of it.
    Removed,
}

/// The languages a name is looked for in, best first, as the specification matches them.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Languages(Vec<String>);

impl Languages {
    /// Of a locale's name (`fr_FR.UTF-8@euro`): with its country and its modifier, with either,
    /// with neither. `C`, `POSIX` and nothing are no language: the plain name is taken.
    pub fn of(locale: &str) -> Languages {
        let (rest, modifier) = locale.split_once('@').map_or((locale, None), |(r, m)| (r, Some(m)));
        let rest = rest.split('.').next().unwrap_or_default();
        let (language, country) = rest.split_once('_').map_or((rest, None), |(l, c)| (l, Some(c)));
        if language.is_empty() || language == "C" || language == "POSIX" {
            return Languages::default();
        }
        let mut all = Vec::new();
        if let (Some(c), Some(m)) = (country, modifier) {
            all.push(format!("{language}_{c}@{m}"));
        }
        if let Some(c) = country {
            all.push(format!("{language}_{c}"));
        }
        if let Some(m) = modifier {
            all.push(format!("{language}@{m}"));
        }
        all.push(language.to_string());
        Languages(all)
    }

    /// The session's, for its messages: `LC_ALL`, `LC_MESSAGES`, then `LANG`, the first that says.
    pub fn of_the_session() -> Languages {
        let said = ["LC_ALL", "LC_MESSAGES", "LANG"].iter().find_map(|v| std::env::var(v).ok().filter(|v| !v.is_empty()));
        Languages::of(&said.unwrap_or_default())
    }

    /// How good a `Name` key is, 0 the best; none for another key or another language.
    fn rank(&self, key: &[u8]) -> Option<usize> {
        let rest = key.strip_prefix(b"Name")?;
        if rest.is_empty() {
            return Some(self.0.len());
        }
        let language = rest.strip_prefix(b"[")?.strip_suffix(b"]")?;
        self.0.iter().position(|l| l.as_bytes() == language)
    }
}

/// Whether `id` can be an app's: what a window can have, as the compositor sends it, so with none
/// of the characters it takes out.
pub fn is_id(id: &str) -> bool {
    let is_taken_out = |c: char| c.is_control() || matches!(c, '\u{2028}' | '\u{2029}' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}');
    !id.is_empty() && id.len() <= MAX_ID && !id.chars().any(is_taken_out)
}

/// What the entry in `bytes` says, if it is an app's and has a name, or says that it was removed.
pub fn parse(bytes: &[u8], languages: &Languages) -> Option<Said> {
    let mut is_inside = false;
    let mut is_app = false;
    let mut name: Option<(usize, String)> = None;
    let mut window_class = None;
    let mut icon = None;
    let mut is_unlisted = false;
    let mut is_unpictured = false;
    for line in bytes.split(|b| *b == b'\n') {
        let line = line.trim_ascii();
        if line.first() == Some(&b'[') {
            if is_inside {
                break;
            }
            is_inside = line == b"[Desktop Entry]";
            continue;
        }
        if !is_inside || line.first() == Some(&b'#') {
            continue;
        }
        let Some(at) = line.iter().position(|b| *b == b'=') else { continue };
        let (key, value) = (line[..at].trim_ascii_end(), line[at + 1..].trim_ascii_start());
        match key {
            b"Type" => is_app = value == b"Application",
            b"Hidden" if value == b"true" => return Some(Said::Removed),
            b"NoDisplay" => is_unlisted = value == b"true",
            // (Written twice, each of them counts.)
            b"Categories" | b"MimeType" => is_unpictured |= value.split(|b| *b == b';').any(|word| UNPICTURED.iter().any(|w| w.eq_ignore_ascii_case(word.trim_ascii()))),
            b"StartupWMClass" => window_class = text(value).filter(|class| is_id(class)),
            b"Icon" => icon = text(value).filter(|icon| !icon.is_empty() && icon.len() <= MAX_ICON),
            _ => {
                let Some(rank) = languages.rank(key).filter(|rank| name.as_ref().is_none_or(|(best, _)| rank <= best)) else { continue };
                // A name that is empty, or not text, is none: a worse language's stands.
                if let Some(said) = text(value).and_then(|v| clean(&v, MAX_NAME)) {
                    name = Some((rank, said));
                }
            }
        }
    }
    let (_, name) = name.filter(|_| is_app)?;
    Some(Said::App(Entry { name, window_class, icon, is_unlisted, is_unpictured }))
}

/// A value of the type string, its escapes read.
fn text(value: &[u8]) -> Option<String> {
    let value = std::str::from_utf8(value).ok()?;
    let mut out = String::with_capacity(value.len());
    let mut chars = value.chars();
    while let Some(c) = chars.next() {
        if c != '\\' {
            out.push(c);
            continue;
        }
        match chars.next() {
            Some('s') => out.push(' '),
            Some('n') => out.push('\n'),
            Some('t') => out.push('\t'),
            Some('r') => out.push('\r'),
            Some('\\') => out.push('\\'),
            Some(other) => out.extend(['\\', other]),
            None => out.push('\\'),
        }
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use std::time::{Duration, Instant};

    use super::*;

    fn name(text: &str, locale: &str) -> Option<String> {
        app(text.as_bytes(), locale).map(|e| e.name)
    }

    fn app(bytes: &[u8], locale: &str) -> Option<Entry> {
        match parse(bytes, &Languages::of(locale)) {
            Some(Said::App(entry)) => Some(entry),
            _ => None,
        }
    }

    const CALENDAR: &str = "# a comment\n\n[Desktop Entry]\nType=Application\nGenericName=Planner\nName=Calendar\nName[fr]=Agenda\n\
        Name[fr_CA]=Agenda du Canada\nName[sr@latin]=Kalendar\nIcon=org.example.Calendar\nIcon[fr]=no\nStartupWMClass=calendar-window\nNoDisplay=true\n\
        [Desktop Action new]\nName=New Event\nStartupWMClass=other\n";

    #[test]
    fn a_name_in_the_sessions_language() {
        for (locale, want) in [
            ("", "Calendar"), ("C", "Calendar"), ("C.UTF-8", "Calendar"), ("POSIX", "Calendar"), ("en_US.UTF-8", "Calendar"),
            ("fr_FR.UTF-8", "Agenda"), ("fr_CA.UTF-8", "Agenda du Canada"), ("fr_CA@euro", "Agenda du Canada"), ("fr", "Agenda"),
            ("sr_RS@latin", "Kalendar"), ("sr_RS", "Calendar"), ("de_DE.UTF-8", "Calendar"),
        ] {
            assert_eq!(name(CALENDAR, locale).as_deref(), Some(want), "{locale}");
        }
        let calendar = app(CALENDAR.as_bytes(), "fr").unwrap();
        assert_eq!((calendar.window_class.as_deref(), calendar.icon.as_deref()), (Some("calendar-window"), Some("org.example.Calendar")));
    }

    #[test]
    fn the_languages_of_a_locale_best_first() {
        assert_eq!(Languages::of("fr_FR.UTF-8@euro").0, ["fr_FR@euro", "fr_FR", "fr@euro", "fr"]);
        assert_eq!(Languages::of("_FR").0, [""; 0]);
    }

    #[test]
    fn what_names_no_app() {
        let with = |lines: &str| name(&format!("[Desktop Entry]\n{lines}"), "fr");
        assert_eq!(with("Type=Application\nName=A"), Some("A".into()));
        for lines in [
            "Type=Link\nName=A", "Name=A", "Type=Application", "Type=Application\nName=", "Type=Application\nName= \\t \n",
            "Type=Application\nName[de]=A", "Type=Application\nGenericName=A",
            "Type=Application\nName=\u{202e}\u{2066}", "Type=Application\nName", "[Desktop Entry]\nType=Application\nName=A",
        ] {
            assert_eq!(with(lines), None, "{lines:?}");
        }
        assert_eq!(name("Type=Application\nName=A", ""), None, "no group");
        assert_eq!(name("", ""), None);
        // Removed, with nothing else said or with all of it.
        for lines in ["Hidden=true", "Type=Application\nName=A\nHidden=true"] {
            assert_eq!(parse(format!("[Desktop Entry]\n{lines}").as_bytes(), &Languages::default()), Some(Said::Removed));
        }
        assert_eq!(with("Type=Application\nName=A\nHidden=false\n[Other]\nHidden=true"), Some("A".into()));
    }

    #[test]
    fn a_translation_that_says_nothing_leaves_the_plain_name() {
        for value in ["", "  ", "\\n", "\u{202e}"] {
            for text in [format!("Name[fr]={value}\nName=Notes"), format!("Name=Notes\nName[fr]={value}")] {
                assert_eq!(name(&format!("[Desktop Entry]\nType=Application\n{text}\n"), "fr_FR").as_deref(), Some("Notes"), "{text:?}");
            }
        }
        // Not UTF-8: that value alone is lost.
        let bytes = b"[Desktop Entry]\nType=Application\nName=Notes\nName[fr]=Caf\xe9\n";
        assert_eq!(app(bytes, "fr").unwrap().name, "Notes");
    }

    #[test]
    fn what_says_that_its_windows_are_not_to_be_pictured() {
        let says = |lines: &str| app(format!("[Desktop Entry]\nType=Application\nName=A\n{lines}\n[Desktop Action new]\nCategories=Security;\n").as_bytes(), "").unwrap().is_unpictured;
        for lines in ["Categories=Network;WebBrowser;", "Categories=Security", "Categories = Utility ; security ;", "MimeType=text/html;x-scheme-handler/https;",
                      "MimeType=x-scheme-handler/HTTP", "Categories=Security;\nCategories=Utility;"] {
            assert!(says(lines), "{lines:?}");
        }
        for lines in ["", "Categories=", "Categories=Network;WebDevelopment;", "Categories=X-Security;", "MimeType=x-scheme-handler/httpx;text/html;", "Keywords=Security;WebBrowser;",
                      "Categories[fr]=Security;"] {
            assert!(!says(lines), "{lines:?}");
        }
    }

    #[test]
    fn a_name_is_cleaned_and_cut() {
        let one = |value: &str| name(&format!("[Desktop Entry]\r\nType=Application\r\nName = {value}\r\n"), "");
        assert_eq!(one("A\\sB\\\\C\\q").as_deref(), Some("A B\\C\\q"));
        assert_eq!(one("A\\nB\u{0}C\u{85}D\u{2028}E\u{202e}F\\").as_deref(), Some("A B C D EF\\"));
        assert_eq!(one(&"é".repeat(500)).unwrap(), "é".repeat(MAX_NAME));
        assert_eq!(one("a = b").as_deref(), Some("a = b"));
    }

    #[test]
    fn an_id_is_what_a_window_can_have() {
        assert!(is_id("org.example.App") && is_id("Code - Next") && is_id("é") && is_id(&"x".repeat(MAX_ID)));
        for bad in ["", "a\u{0}b", "a\nb", "a\u{202e}b", "a\u{2028}", &"x".repeat(MAX_ID + 1)] {
            assert!(!is_id(bad), "{bad:?}");
        }
    }

    /// A small generator of numbers, the same at every run: the crates have none.
    struct Random(u64);

    impl Random {
        fn below(&mut self, n: usize) -> usize {
            self.0 ^= self.0 << 13;
            self.0 ^= self.0 >> 7;
            self.0 ^= self.0 << 17;
            (self.0 >> 11) as usize % n
        }

        fn pick<'a, T: ?Sized>(&mut self, all: &[&'a T]) -> &'a T {
            all[self.below(all.len())]
        }
    }

    /// Whatever the bytes: an answer, and one that holds to its bounds.
    #[test]
    fn hostile_entries_give_a_bounded_name_or_none() {
        const PIECES: [&[u8]; 34] = [
            b"[Desktop Entry]", b"[Desktop Entry", b"[", b"]", b"Type=Application", b"Type", b"Name", b"Name=", b"Name[fr]=", b"Name[fr", b"Name[]=",
            b"Name[fr_FR@x]=", b"StartupWMClass=", b"Hidden=", b"true", b"=", b"==", b"\n", b"\n\n", b"\r\n", b"\r", b" ", b"\t", b"\\", b"\\n", b"\\s",
            b"#", b"\0", b"\xff\xfe", b"\xe2\x80", b"\xe2\x80\xae", b"\xf0\x9f\x8e\xb5", b"a", b"abcdefghijklmnopqrstuvwxyz",
        ];
        let mut r = Random(0x9e37_79b9_7f4a_7c15);
        let languages = Languages::of("fr_FR@x");
        let mut named = 0;
        for round in 0..200_000 {
            // Half of them begin as an entry does, so that the rest is read as its keys.
            let mut bytes = if round % 2 == 0 { b"[Desktop Entry]\nType=Application\nName=".to_vec() } else { Vec::new() };
            for _ in 0..r.below(40) {
                bytes.extend_from_slice(r.pick(&PIECES));
            }
            let Some(Said::App(e)) = parse(&bytes, &languages) else { continue };
            named += 1;
            assert!(!e.name.is_empty() && e.name.chars().count() <= MAX_NAME && e.name.trim() == e.name, "{:?}", e.name);
            assert_eq!(clean(&e.name, MAX_NAME).as_deref(), Some(&e.name[..]), "clean already");
            assert!(e.window_class.as_deref().is_none_or(is_id));
        }
        assert!(named > 20_000, "{named} of them had a name: the rest of the test says little");
    }

    /// What is around an entry's own keys changes nothing of what they say.
    #[test]
    fn lines_not_understood_change_nothing() {
        const NOISE: [&str; 9] = ["", "#Name=No", "Nam=No", "name=No", "Name[de]=No", "Name[fr=No", "X-Name=No", "no equals sign", "=No"];
        let mut r = Random(7);
        for _ in 0..20_000 {
            let mut lines = Vec::new();
            for own in ["[Desktop Entry]", "Name[fr]=Agenda", "Type=Application", "Name=Calendar", "StartupWMClass=w", "[Other]"] {
                for _ in 0..r.below(4) {
                    lines.push(r.pick(&NOISE));
                }
                lines.push(own);
            }
            lines.push("Name[fr]=Another");
            let text = lines.join("\n");
            assert_eq!(app(text.as_bytes(), "fr"), Some(Entry { name: "Agenda".into(), window_class: Some("w".into()), icon: None, is_unlisted: false, is_unpictured: false }), "{text}");
        }
    }

    /// The largest files the family reads, each made to be the slowest of its kind: read in well
    /// under the bound, which is wide for a loaded machine (README.md has the measured times). Each
    /// ends with a name, which shows that it was read to its end.
    #[test]
    fn the_worst_files_are_read_in_a_bounded_time() {
        const SIZE: usize = 256 * 1024;
        let head = "[Desktop Entry]\nType=Application\n";
        let filled = |piece: &str| format!("{head}{}\nName=Last\n", piece.repeat(SIZE / piece.len()));
        for (what, text, want) in [
            ("a line with no end", filled("x"), "Last"),
            ("a value with no end", format!("{head}Name={}\nName=Last", "\\n".repeat(SIZE / 2)), "Last"),
            ("names, each better than nothing", filled("Name[fr]=x\n"), "x"),
            ("keys", filled("a=\n"), "Last"),
            ("groups before the entry", format!("{}{head}Name=Last", "[a]\n".repeat(SIZE / 4)), "Last"),
            ("empty lines", filled("\n"), "Last"),
            ("zeros", filled("\0"), "Last"),
        ] {
            let t = Instant::now();
            let got = name(&text, "fr_FR.UTF-8@euro");
            let took = t.elapsed();
            println!("entry: {what}: {took:?}");
            assert_eq!(got.as_deref(), Some(want), "{what}");
            assert!(took < Duration::from_millis(100), "{what}: {took:?}");
        }
    }
}
