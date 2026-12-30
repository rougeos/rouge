//! Menus that a package declares for an app that shows none (`menus.json`, T2542): the format, its rules and the rows
//! that the bar is handed. The format is kit/docs/proposals/declared-menus.md; the rules here are its "validator's rules".
//! No word of a file is ever in a rule's text, which goes to the log.
use std::collections::{BTreeMap, BTreeSet};

use serde_json::{Map, Value as Json, json};

/// The longest file.
pub const MOST_BYTES: u64 = 64 * 1024;
/// The longest desktop entry: it has its translations.
pub const MOST_ENTRY_BYTES: u64 = 256 * 1024;
pub const ENTRY_TOO_LARGE: &str = "the desktop entry is more than 256 KB";
pub const ENTRY_UNREADABLE: &str = "the desktop entry cannot be read";
const MENUS: usize = 8;
const ROWS: usize = 200;
/// A menu, a submenu, and one more.
const DEPTH: usize = 3;
const TITLE: usize = 64;
const LANGUAGES: usize = 64;
const ACTION: usize = 64;
/// The keys a shortcut may end with, beside a letter, a digit and `F1` to `F12`.
const KEYS: [&str; 18] = [
    "Left", "Right", "Up", "Down", "Home", "End", "PageUp", "PageDown", "Tab", "Delete", "plus", "minus", "equal", "comma", "period", "slash",
    "bracketleft", "bracketright",
];
pub const TOO_LARGE: &str = "the file is more than 64 KB";

/// A rule that a file breaks, and where in it: by numbers only.
#[derive(Debug, PartialEq)]
pub struct Broken {
    pub at: String,
    pub rule: &'static str,
}

impl std::fmt::Display for Broken {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if self.at.is_empty() { f.write_str(self.rule) } else { write!(f, "{}: {}", self.at, self.rule) }
    }
}

/// What the app's desktop entry says that the rules and the rows need.
#[derive(Debug, Default)]
pub struct Entry {
    /// Its name, in every language it has one.
    names: Vec<String>,
    actions: BTreeSet<String>,
}

impl Entry {
    /// None for one with no name in it: it is broken.
    pub fn read(bytes: &[u8]) -> Option<Entry> {
        let mut entry = Entry::default();
        let mut is_main = false;
        for line in String::from_utf8_lossy(bytes).lines().map(str::trim) {
            if let Some(group) = line.strip_prefix('[').and_then(|line| line.strip_suffix(']')) {
                is_main = group == "Desktop Entry";
                if let Some(action) = group.strip_prefix("Desktop Action ") {
                    entry.actions.insert(action.to_string());
                }
            } else if is_main && let Some((key, value)) = line.split_once('=') {
                let key = key.trim_end();
                if key == "Name" || (key.starts_with("Name[") && key.ends_with(']')) {
                    entry.names.push(value.trim_start().to_lowercase());
                }
            }
        }
        (!entry.names.is_empty()).then_some(entry)
    }
}

/// Texts by language tag.
type Titles = BTreeMap<String, String>;

#[derive(Debug)]
enum Row {
    Separator,
    Menu(Titles, Vec<Row>),
    Command { title: Titles, shortcut: Option<Vec<String>>, action: Option<String>, is_switch: bool },
}

/// A file that keeps every rule.
#[derive(Debug)]
pub struct Menus(Vec<(Titles, Vec<Row>)>);

struct Check<'e> {
    entry: Option<&'e Entry>,
    /// An `action` that the entry lacks breaks a rule: for a package's build. The desktop leaves such a row out.
    is_build: bool,
    broken: Vec<Broken>,
    rows: usize,
}

impl Check<'_> {
    fn broke(&mut self, at: &str, rule: &'static str) {
        self.broken.push(Broken { at: at.to_string(), rule });
    }

    fn only(&mut self, of: &Map<String, Json>, names: &[&str], at: &str) {
        if of.keys().any(|key| !names.contains(&key.as_str())) {
            self.broke(at, "it has a name that the format does not have here");
        }
    }

    fn titles(&mut self, told: Option<&Json>, at: &str) -> Titles {
        let Some(told) = told.and_then(Json::as_object) else {
            self.broke(at, "a title is a map from a language tag to text");
            return Titles::new();
        };
        if !told.contains_key("en") {
            self.broke(at, "a title has no `en`");
        }
        if told.len() > LANGUAGES {
            self.broke(at, "a title has more than 64 languages");
        }
        let mut titles = Titles::new();
        for (tag, text) in told {
            if !is_tag(tag) {
                self.broke(at, "a title's language is no language tag");
            }
            match text.as_str() {
                None => self.broke(at, "a title is a map from a language tag to text"),
                Some(text) if text.is_empty() || text.chars().count() > TITLE => self.broke(at, "a title is 1 to 64 characters"),
                Some(text) if text.chars().any(is_refused) => self.broke(at, "a title has a control, line, direction or invisible character"),
                Some(text) if bare(text).is_empty() => self.broke(at, "a title is blank"),
                Some(text) => {
                    titles.insert(tag.clone(), text.to_string());
                }
            }
        }
        titles
    }

    /// The rows of a menu that is `depth` menus deep.
    fn items(&mut self, told: Option<&Json>, depth: usize, at: &str) -> Vec<Row> {
        let Some(told) = told.and_then(Json::as_array).filter(|told| !told.is_empty()) else {
            self.broke(at, "a menu is empty");
            return Vec::new();
        };
        let mut rows = Vec::new();
        let mut is_after_line = true;
        for (i, told) in told.iter().enumerate() {
            let at = format!("{at}.items[{i}]");
            self.rows += 1;
            if self.rows > ROWS {
                if self.rows == ROWS + 1 {
                    self.broke(&at, "the menus have more than 200 rows");
                }
                break;
            }
            let Some(row) = told.as_object() else {
                self.broke(&at, "a row is an object");
                continue;
            };
            let is_line = row.contains_key("isSeparator");
            if is_line && is_after_line {
                self.broke(&at, "a separator is first or after another one");
            }
            is_after_line = is_line;
            if is_line {
                self.only(row, &["isSeparator"], &at);
                if row["isSeparator"] != true {
                    self.broke(&at, "`isSeparator` is `true`");
                }
                rows.push(Row::Separator);
            } else if row.contains_key("items") {
                self.only(row, &["title", "items"], &at);
                let title = self.titles(row.get("title"), &at);
                if depth >= DEPTH {
                    self.broke(&at, "menus are more than a menu, a submenu and one more deep");
                    continue;
                }
                let items = self.items(row.get("items"), depth + 1, &at);
                rows.push(Row::Menu(title, items));
            } else {
                rows.push(self.command(row, &at));
            }
        }
        if told.last().is_some_and(|row| row.get("isSeparator").is_some()) {
            self.broke(at, "a separator is last");
        }
        rows
    }

    fn command(&mut self, row: &Map<String, Json>, at: &str) -> Row {
        self.only(row, &["title", "shortcut", "action", "isSwitch"], at);
        let title = self.titles(row.get("title"), at);
        if row.contains_key("shortcut") == row.contains_key("action") {
            self.broke(at, "a command has exactly one of `shortcut` and `action`");
        }
        let shortcut = row.get("shortcut").and_then(|told| self.shortcut(told, at));
        let action = row.get("action").and_then(|told| {
            let is_name = |name: &&str| !name.is_empty() && name.len() <= ACTION && name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-');
            let name = told.as_str().filter(is_name);
            match (name, self.entry) {
                (None, _) => self.broke(at, "an `action` is a name of letters, digits and `-`"),
                (Some(name), Some(entry)) if self.is_build && !entry.actions.contains(name) => self.broke(at, "the desktop entry has no such action"),
                _ => {}
            }
            name.map(str::to_string)
        });
        let is_switch = match row.get("isSwitch") {
            None => false,
            Some(told) => told.as_bool().unwrap_or_else(|| {
                self.broke(at, "`isSwitch` is `true` or `false`");
                false
            }),
        };
        Row::Command { title, shortcut, action, is_switch }
    }

    fn shortcut(&mut self, told: &Json, at: &str) -> Option<Vec<String>> {
        let keys: Option<Vec<&str>> = told.as_array().and_then(|keys| keys.iter().map(Json::as_str).collect());
        let Some((key, modifiers)) = keys.as_deref().and_then(<[&str]>::split_last) else {
            self.broke(at, "a shortcut is a list of modifiers and one key");
            return None;
        };
        let has = |name: &str| modifiers.contains(&name);
        let is_alt_alone = has("Alt") && !has("Control");
        let are_modifiers = modifiers.iter().enumerate().all(|(i, m)| ["Control", "Alt", "Shift"].contains(m) && !modifiers[..i].contains(m));
        let f = key.strip_prefix('F').and_then(|n| n.parse::<u8>().ok().filter(|f| (1..=12).contains(f) && n == f.to_string()));
        let is_key = f.is_some() || KEYS.contains(key) || matches!(key.as_bytes(), [b'A'..=b'Z' | b'0'..=b'9']);
        if !are_modifiers || !is_key {
            self.broke(at, "a shortcut is `Control`, `Alt` and `Shift`, each once, then one key of the list");
        } else if f.is_none() && !has("Control") && !has("Alt") {
            self.broke(at, "a shortcut needs `Control` or `Alt` unless its key is `F1` to `F12`");
        } else if (is_alt_alone && (*key == "Tab" || f == Some(4)))
            || (has("Control") && has("Alt") && (f.is_some() || *key == "Delete"))
            || (modifiers == ["Control"] && f == Some(3))
        {
            self.broke(at, "a shortcut is one of the desktop's own");
        } else if modifiers == ["Control"] && *key == "Q" {
            self.broke(at, "`Control-Q` is Quit, which is there already");
        }
        keys.map(|keys| keys.into_iter().map(str::to_string).collect())
    }

    fn file(&mut self, told: &Json) -> Vec<(Titles, Vec<Row>)> {
        let Some(file) = told.as_object() else {
            self.broke("", "the file is an object");
            return Vec::new();
        };
        self.only(file, &["version", "menus"], "");
        if file.get("version").and_then(Json::as_u64) != Some(1) {
            self.broke("", "`version` is 1");
        }
        let Some(menus) = file.get("menus").and_then(Json::as_array).filter(|menus| !menus.is_empty()) else {
            self.broke("", "`menus` is a list of one menu or more");
            return Vec::new();
        };
        if menus.len() > MENUS {
            self.broke("", "there are more than 8 top menus");
        }
        let mut all = Vec::new();
        for (i, menu) in menus.iter().take(MENUS).enumerate() {
            let at = format!("menus[{i}]");
            let Some(menu) = menu.as_object() else {
                self.broke(&at, "a menu is an object");
                continue;
            };
            self.only(menu, &["title", "items"], &at);
            let title = self.titles(menu.get("title"), &at);
            let names = self.entry.map(|entry| &entry.names[..]).unwrap_or_default();
            if title.values().any(|title| names.iter().any(|name| bare(name) == bare(title))) {
                self.broke(&at, "a top menu has the app's own name");
            }
            let items = self.items(menu.get("items"), 1, &at);
            all.push((title, items));
        }
        all
    }
}

/// The file's menus, or every rule that it breaks. `entry`: the app's desktop entry, where it is at hand.
pub fn check(bytes: &[u8], entry: Option<&Entry>, is_build: bool) -> Result<Menus, Vec<Broken>> {
    let alone = |rule| Err(vec![Broken { at: String::new(), rule }]);
    if bytes.len() as u64 > MOST_BYTES {
        return alone(TOO_LARGE);
    }
    let Ok(told) = serde_json::from_slice::<Json>(bytes) else { return alone("the file is not JSON in UTF-8") };
    let mut check = Check { entry, is_build, broken: Vec::new(), rows: 0 };
    let menus = check.file(&told);
    if check.broken.is_empty() { Ok(Menus(menus)) } else { Err(check.broken) }
}

/// A language tag as the format has it: `^[a-z]{2,3}(-[A-Za-z0-9]{2,8})*$`.
fn is_tag(tag: &str) -> bool {
    let mut parts = tag.split('-');
    let language = parts.next().unwrap_or_default();
    (2..=3).contains(&language.len())
        && language.bytes().all(|b| b.is_ascii_lowercase())
        && parts.all(|part| (2..=8).contains(&part.len()) && part.bytes().all(|b| b.is_ascii_alphanumeric()))
}

/// Control, line and direction characters, and those that nobody sees. (The two joiners stay: some scripts need them.)
fn is_refused(c: char) -> bool {
    c.is_control()
        || matches!(c, '\u{2028}' | '\u{2029}' | '\u{61c}' | '\u{200e}' | '\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}')
        || matches!(c, '\u{ad}' | '\u{180e}' | '\u{200b}' | '\u{2060}'..='\u{2064}' | '\u{feff}')
}

/// A title as it is compared: without the joiners and the spaces around it, in small letters.
fn bare(title: &str) -> String {
    title.replace(['\u{200c}', '\u{200d}'], "").trim().to_lowercase()
}

/// The person's languages as tags, best first, as the desktop's apps find them (@rouge/intl, as gettext does):
/// the list `LANGUAGE` unless the locale is C's, else the locale of `LC_ALL`, `LC_MESSAGES` or `LANG`.
pub fn languages(env: impl Fn(&str) -> Option<String>) -> Vec<String> {
    let said = |name: &str| env(name).filter(|value| !value.is_empty());
    let locale = said("LC_ALL").or_else(|| said("LC_MESSAGES")).or_else(|| said("LANG")).unwrap_or_default();
    let base = |name: &str| name.split(['.', '@']).next().unwrap_or_default().replace('_', "-");
    if matches!(base(&locale).as_str(), "" | "C" | "POSIX") {
        return Vec::new();
    }
    said("LANGUAGE").unwrap_or(locale).split(':').map(base).filter(|tag| !tag.is_empty()).collect()
}

/// For Chinese with no script in its tag: the one that its region is written in.
fn script(tag: &str) -> Option<&'static str> {
    let mut parts = tag.split('-');
    if !parts.next()?.eq_ignore_ascii_case("zh") {
        return None;
    }
    let region = parts.next().unwrap_or_default();
    if region.len() == 4 {
        return None;
    }
    let is_traditional = ["TW", "HK", "MO"].iter().any(|r| region.eq_ignore_ascii_case(r));
    Some(if is_traditional { "zh-Hant" } else { "zh-Hans" })
}

/// The text of the person's language, else of that language with its parts cut from the end one at a time, else English.
fn said<'t>(titles: &'t Titles, languages: &[String]) -> &'t str {
    let of = |wanted: &str| titles.iter().find(|(tag, _)| tag.eq_ignore_ascii_case(wanted)).map(|(_, text)| text);
    languages
        .iter()
        .find_map(|tag| {
            let mut shorter = std::iter::successors(Some(tag.as_str()), |tag| tag.rsplit_once('-').map(|(start, _)| start));
            of(tag).or_else(|| script(tag).and_then(of)).or_else(|| shorter.find_map(of))
        })
        .or_else(|| of("en"))
        .map_or("", String::as_str)
}

impl Menus {
    /// The rows as the bar has them from an app, with every menu's items, numbered from 1. A row of an action that the
    /// entry lacks is left out, with the separators and menus that it leaves without a use.
    pub fn rows(&self, languages: &[String], entry: Option<&Entry>) -> Vec<Json> {
        let mut last = 0;
        let menus = self.0.iter().filter_map(|(title, rows)| menu(title, rows, languages, entry, &mut last));
        menus.collect()
    }
}

fn menu(title: &Titles, rows: &[Row], languages: &[String], entry: Option<&Entry>, last: &mut i32) -> Option<Json> {
    *last += 1;
    let id = *last;
    let mut items: Vec<Json> = Vec::new();
    let mut line = None;
    for row in rows {
        let row = match row {
            Row::Separator => {
                if !items.is_empty() {
                    *last += 1;
                    line = Some(json!({ "id": *last, "isSeparator": true }));
                }
                continue;
            }
            Row::Menu(title, rows) => menu(title, rows, languages, entry, last),
            Row::Command { title, shortcut, action, is_switch } => {
                let is_there = action.as_ref().is_none_or(|action| entry.is_some_and(|entry| entry.actions.contains(action)));
                is_there.then(|| {
                    *last += 1;
                    let mut row = json!({ "id": *last, "title": said(title, languages) });
                    // (`isChord`: choosing it presses the shortcut, which the bar hands to the compositor. Nothing runs
                    // an action yet.)
                    match shortcut {
                        Some(shortcut) => (row["shortcut"], row["isChord"]) = (shortcut.clone().into(), true.into()),
                        None => row["isDisabled"] = true.into(),
                    }
                    if *is_switch {
                        row["mark"] = "checkmark".into();
                    }
                    row
                })
            }
        };
        if let Some(row) = row {
            items.extend(line.take());
            items.push(row);
        }
    }
    (!items.is_empty()).then(|| json!({ "id": id, "title": said(title, languages), "isMenu": true, "items": items }))
}

#[cfg(test)]
mod tests {
    use super::*;

    const PROPOSAL: &str = include_str!("../../../../kit/docs/proposals/declared-menus.md");

    fn en(text: &str) -> Json {
        json!({ "en": text })
    }

    fn command(keys: &[&str]) -> Json {
        json!({ "title": en("A"), "shortcut": keys })
    }

    fn file(items: Vec<Json>) -> Json {
        json!({ "version": 1, "menus": [{ "title": en("File"), "items": items }] })
    }

    fn rules(told: &Json) -> Vec<&'static str> {
        check(told.to_string().as_bytes(), None, false).err().unwrap_or_default().iter().map(|b| b.rule).collect()
    }

    #[track_caller]
    fn inside_and_outside(inside: Json, outside: Json, rule: &str) {
        assert_eq!(rules(&inside), Vec::<&str>::new(), "inside: {rule}");
        assert_eq!(rules(&outside), vec![rule], "outside: {rule}");
    }

    #[test]
    fn the_size() {
        let of = |length: usize| {
            let mut text = file(vec![command(&["Control", "T"])]).to_string();
            text.push_str(&" ".repeat(length - text.len()));
            check(text.as_bytes(), None, false).err().map(|broken| broken[0].rule)
        };
        assert_eq!(of(MOST_BYTES as usize), None);
        assert_eq!(of(MOST_BYTES as usize + 1), Some(TOO_LARGE));
    }

    #[test]
    fn menus_rows_and_depth() {
        let menus = |n: usize| json!({ "version": 1, "menus": vec![json!({ "title": en("M"), "items": [command(&["F1"])] }); n] });
        inside_and_outside(menus(8), menus(9), "there are more than 8 top menus");
        // (Over two menus, and a submenu's own row and items count too.)
        let rows = |n: usize| {
            let sub = json!({ "title": en("S"), "items": vec![command(&["F1"]); 99] });
            let second = vec![command(&["F1"]); n - 100];
            json!({ "version": 1, "menus": [{ "title": en("A"), "items": [sub] }, { "title": en("B"), "items": second }] })
        };
        inside_and_outside(rows(200), rows(201), "the menus have more than 200 rows");
        let deep = |n: usize| {
            let mut row = command(&["F1"]);
            for _ in 1..n {
                row = json!({ "title": en("S"), "items": [row] });
            }
            file(vec![row])
        };
        inside_and_outside(deep(3), deep(4), "menus are more than a menu, a submenu and one more deep");
    }

    #[test]
    fn titles_and_languages() {
        let titled = |title: Json| file(vec![json!({ "title": title, "shortcut": ["F1"] })]);
        inside_and_outside(titled(en(&"é".repeat(64))), titled(en(&"é".repeat(65))), "a title is 1 to 64 characters");
        inside_and_outside(titled(en("a")), titled(en("")), "a title is 1 to 64 characters");
        for c in ['\n', '\u{7f}', '\u{85}', '\u{2028}', '\u{202e}', '\u{2066}', '\u{200f}', '\u{61c}'] {
            inside_and_outside(titled(en("a b")), titled(en(&format!("a{c}b"))), "a title has a control, line, direction or invisible character");
        }
        let many = |n: usize| {
            let mut title = Map::from_iter([("en".to_string(), "A".into())]);
            title.extend((1..n).map(|i| (format!("aa-{i:02}"), "A".into())));
            titled(title.into())
        };
        inside_and_outside(many(64), many(65), "a title has more than 64 languages");
        inside_and_outside(titled(json!({ "en": "A", "fr-CA": "A" })), titled(json!({ "fr": "A" })), "a title has no `en`");
        inside_and_outside(titled(json!({ "en": "A", "ast": "A" })), titled(json!({ "en": "A", "fr_CA": "A" })), "a title's language is no language tag");
        inside_and_outside(titled(en("A")), titled(json!("A")), "a title is a map from a language tag to text");
    }

    #[test]
    fn the_shape() {
        let one = command(&["F1"]);
        let line = json!({ "isSeparator": true });
        let rows = |rows: &[&Json]| file(rows.iter().map(|row| (*row).clone()).collect());
        inside_and_outside(rows(&[&one, &line, &one]), rows(&[&line, &one]), "a separator is first or after another one");
        inside_and_outside(rows(&[&one, &line, &one]), rows(&[&one, &line, &line, &one]), "a separator is first or after another one");
        inside_and_outside(rows(&[&one, &line, &one]), rows(&[&one, &line]), "a separator is last");
        inside_and_outside(rows(&[&one]), rows(&[]), "a menu is empty");
        inside_and_outside(rows(&[&one]), rows(&[&json!({ "title": en("S"), "items": [] })]), "a menu is empty");
        inside_and_outside(rows(&[&one, &line, &one]), rows(&[&one, &json!({ "isSeparator": false }), &one]), "`isSeparator` is `true`");
        let one_of = "a command has exactly one of `shortcut` and `action`";
        inside_and_outside(rows(&[&json!({ "title": en("A"), "action": "new-window" })]), rows(&[&json!({ "title": en("A") })]), one_of);
        inside_and_outside(rows(&[&one]), rows(&[&json!({ "title": en("A"), "shortcut": ["F1"], "action": "a" })]), one_of);
        let unknown = "it has a name that the format does not have here";
        inside_and_outside(rows(&[&one]), rows(&[&json!({ "title": en("A"), "shortcut": ["F1"], "isDisabled": true })]), unknown);
        inside_and_outside(rows(&[&one]), rows(&[&json!({ "title": en("A"), "items": [one.clone()], "isSwitch": true })]), unknown);
        let with = |name: &str, value: Json| {
            let mut told = rows(&[&one]);
            told[name] = value;
            told
        };
        inside_and_outside(with("version", json!(1)), with("version", json!(2)), "`version` is 1");
        inside_and_outside(with("version", json!(1)), with("comment", json!("")), unknown);
        let action = |name: String| rows(&[&json!({ "title": en("A"), "action": name })]);
        inside_and_outside(action("a".repeat(64)), action("a".repeat(65)), "an `action` is a name of letters, digits and `-`");
        inside_and_outside(
            rows(&[&json!({ "title": en("A"), "shortcut": ["F1"], "isSwitch": false })]),
            rows(&[&json!({ "title": en("A"), "shortcut": ["F1"], "isSwitch": "yes" })]),
            "`isSwitch` is `true` or `false`",
        );
        assert_eq!(check(b"\xff", None, false).unwrap_err()[0].rule, "the file is not JSON in UTF-8");
        assert_eq!(rules(&json!([])), ["the file is an object"]);
    }

    #[test]
    fn shortcuts() {
        let of = |keys: &[&str]| rules(&file(vec![command(keys)])).first().copied();
        for good in [
            &["Control", "A"][..], &["Alt", "0"], &["F1"], &["Shift", "F12"], &["Control", "Alt", "Shift", "Z"], &["Alt", "Control", "plus"],
            &["Control", "Tab"], &["Control", "F4"], &["Alt", "F3"], &["Control", "Delete"], &["Control", "Shift", "Q"],
            &["Control", "bracketright"],
        ] {
            assert_eq!(of(good), None, "{good:?}");
        }
        for (bad, rule) in [
            (&["A"][..], "needs"), (&["Shift", "A"], "needs"), (&["Tab"], "needs"),
            (&["Alt", "Tab"], "own"), (&["Control", "F3"], "own"), (&["Alt", "F4"], "own"), (&["Alt", "Shift", "Tab"], "own"), (&["Shift", "Alt", "F4"], "own"), (&["Control", "Alt", "F1"], "own"), (&["Control", "Alt", "Delete"], "own"),
            (&["Control", "Alt", "Shift", "F7"], "own"), (&["Control", "Q"], "Quit"),
            (&["Command", "A"], "list"), (&["Control", "Control", "A"], "list"), (&["Control", "a"], "list"), (&["Control", "Escape"], "list"),
            (&["Control", "Return"], "list"), (&["Control", "space"], "list"), (&["Control", "BackSpace"], "list"), (&["F0"], "list"),
            (&["F13"], "list"), (&["F01"], "list"), (&["Control"], "list"), (&["A", "Control"], "list"), (&[], "a list"),
        ] {
            assert!(of(bad).is_some_and(|said| said.contains(rule)), "{bad:?}: {:?}", of(bad));
        }
    }

    #[test]
    fn what_the_entry_says() {
        let entry = Entry::read(b"[Desktop Entry]\nName=Web\nName[fr] = Toile\nGenericName=Browser\n[Desktop Action new-window]\nName=New Window\n").expect("an entry");
        let told = |title: &str, action: &str| {
            let menus = [json!({ "title": en(title), "items": [{ "title": en("A"), "action": action }] })];
            json!({ "version": 1, "menus": menus }).to_string()
        };
        let broken = |text: String, is_build| check(text.as_bytes(), Some(&entry), is_build).err().map(|b| b[0].rule);
        assert_eq!(broken(told("Browser", "new-window"), true), None);
        assert_eq!(broken(told("New Window", "new-window"), true), None);
        for name in ["Web", "web", "Toile"] {
            assert_eq!(broken(told(name, "new-window"), true), Some("a top menu has the app's own name"));
        }
        assert_eq!(broken(told("File", "none"), true), Some("the desktop entry has no such action"));
        assert_eq!(broken(told("File", "none"), false), None);
    }

    #[test]
    fn a_row_of_an_action_that_is_not_there_is_left_out() {
        let lacks = json!({ "title": en("No"), "action": "none" });
        let line = json!({ "isSeparator": true });
        let told = json!({ "version": 1, "menus": [
            { "title": en("Gone"), "items": [lacks] },
            { "title": en("File"), "items": [lacks, line, command(&["F1"]), line, { "title": en("S"), "items": [lacks] }, line, lacks] },
        ] });
        let menus = check(told.to_string().as_bytes(), None, false).unwrap();
        let rows = menus.rows(&[], Some(&Entry::default()));
        assert_eq!(rows.len(), 1, "{rows:?}");
        assert_eq!(rows[0]["title"], "File");
        assert_eq!(rows[0]["items"].as_array().unwrap().len(), 1, "{rows:?}");
    }

    #[test]
    fn the_persons_language() {
        let of = |vars: &[(&str, &str)]| languages(|name| vars.iter().find(|(n, _)| *n == name).map(|(_, v)| v.to_string()));
        assert_eq!(of(&[("LANG", "fr_CA.UTF-8")]), ["fr-CA"]);
        assert_eq!(of(&[("LANG", "de_DE"), ("LC_MESSAGES", "it_IT@euro")]), ["it-IT"]);
        assert_eq!(of(&[("LANG", "de_DE"), ("LANGUAGE", "fr_CH:de")]), ["fr-CH", "de"]);
        assert_eq!(of(&[("LANG", "C.UTF-8"), ("LANGUAGE", "fr")]), Vec::<String>::new());
        let titles: Titles = [("en", "E"), ("fr", "F"), ("fr-CA", "Q"), ("de", "D")].map(|(a, b)| (a.into(), b.into())).into();
        let text = |wanted: &[&str]| said(&titles, &wanted.iter().map(|w| w.to_string()).collect::<Vec<_>>()).to_string();
        for (wanted, got) in [(&["fr-CA"][..], "Q"), (&["fr-ca"], "Q"), (&["fr-BE"], "F"), (&["fr"], "F"), (&["es"], "E"), (&["es", "de-AT"], "D"), (&[], "E")] {
            assert_eq!(text(wanted), got, "{wanted:?}");
        }
        let titles: Titles = [("en", "E"), ("zh", "Z"), ("zh-Hant", "T"), ("zh-Hans", "S")].map(|(a, b)| (a.into(), b.into())).into();
        for (wanted, got) in [("zh-TW", "T"), ("zh-HK", "T"), ("zh-MO", "T"), ("zh-CN", "S"), ("zh-SG", "S")] {
            assert_eq!(said(&titles, &[wanted.to_string()]), got, "{wanted}");
        }
        let bare: Titles = [("en", "E"), ("zh", "Z")].map(|(a, b)| (a.into(), b.into())).into();
        assert_eq!(said(&bare, &["zh-TW".to_string()]), "Z");
        // Cut from the end, one part at a time.
        for (wanted, got) in [("zh-Hans-CN", "S"), ("zh-Hant-TW", "T"), ("zh-Hant-TW-x", "T")] {
            assert_eq!(said(&titles, &[wanted.to_string()]), got, "{wanted}");
        }
    }

    #[test]
    fn a_title_is_something_to_see() {
        let titled = |title: &str| format!(r#"{{"version":1,"menus":[{{"title":{{"en":{title}}},"items":[{{"title":{{"en":"A"}},"shortcut":["F1"]}}]}}]}}"#);
        let of = |title: &str, entry: Option<&Entry>| check(titled(title).as_bytes(), entry, false).err().map(|broken| broken[0].rule);
        let unseen = "a title has a control, line, direction or invisible character";
        for sign in ["00ad", "180e", "200b", "2060", "2064", "feff"] {
            assert_eq!(of(&format!(r#""a\u{sign}b""#), None), Some(unseen), "{sign}");
        }
        for blank in [r#"" ""#, r#""\u200c""#, r#"" \u200d \u00a0""#] {
            assert_eq!(of(blank, None), Some("a title is blank"), "{blank}");
        }
        assert_eq!(of(r#""a\u200cb""#, None), None);
        let entry = Entry::read(b"[Desktop Entry]\nName=Boxed\n").expect("an entry");
        for name in [r#""Boxed""#, r#"" boxed ""#, r#""Box\u200ced\u200d""#] {
            assert_eq!(of(name, Some(&entry)), Some("a top menu has the app's own name"), "{name}");
        }
    }

    /// Both of the document's examples, read whole: every row, and each command a shortcut to press.
    #[test]
    fn the_documents_examples() {
        for (name, rows, commands) in [("Chrome and Chromium", 17, 14), ("Spotify", 10, 9)] {
            let after = PROPOSAL.split_once(&format!("### {name}")).expect(name).1;
            let text = after.split_once("```json\n").expect(name).1.split_once("```").expect(name).0;
            let menus = check(text.as_bytes(), None, true).unwrap_or_else(|broken| panic!("{name}: {broken:?}"));
            let told = menus.rows(&["fr-FR".to_string()], None);
            let all: Vec<&Json> = told.iter().flat_map(|menu| menu["items"].as_array().unwrap()).collect();
            let pressed = all.iter().filter(|row| row["isChord"] == true && row["shortcut"].is_array() && row.get("isDisabled").is_none()).count();
            assert_eq!((all.len(), pressed), (rows, commands), "{name}");
            assert_eq!(told[0]["title"], if name == "Spotify" { "Édition" } else { "Fichier" });
        }
    }
}
