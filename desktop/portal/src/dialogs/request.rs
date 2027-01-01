//! What an app asks for, in the front end's words: read, bounded, cleaned, and put into the words
//! that Files is asked in. No input or output, and nothing is looked up.
//!
//! What is only a hint is left out when it is wrong. A filter or a name to save cannot be left out:
//! without it the dialog would be another one than the app asked for.
use std::collections::HashMap;
use std::fmt;

use zbus::Message;
use zbus::zvariant::{DeserializeDict, OwnedObjectPath, Type, Value};

/// The app's own words and the names of filters, for the screen.
const MAX_TEXT: usize = 256;
/// One name in a folder, and an app's id.
const MAX_NAME: usize = 255;
const MAX_PATH: usize = 4095;
const MAX_HANDLE: usize = 256;
const MAX_FILTERS: usize = 256;
/// The patterns and types of all filters together.
const MAX_KINDS: usize = 2048;

/// A filter as the portal has it: a name, and patterns (0) or types (1).
pub type Filter = (String, Vec<(u32, String)>);
/// An extra menu: its id, its label, its values each with a label, and the value to begin with.
type Menu = (String, String, Vec<(String, String)>, String);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    OpenFiles,
    OpenFolders,
    Save,
}

#[derive(Debug, Default, DeserializeDict, Type)]
#[zvariant(signature = "dict", crate = "zbus::zvariant")]
struct Options {
    modal: Option<bool>,
    accept_label: Option<String>,
    multiple: Option<bool>,
    directory: Option<bool>,
    filters: Option<Vec<Filter>>,
    current_filter: Option<Filter>,
    choices: Option<Vec<Menu>>,
    current_name: Option<String>,
    current_folder: Option<Vec<u8>>,
    current_file: Option<Vec<u8>>,
}

/// Where the front end's paths for requests begin.
const CALLERS: &str = "/org/freedesktop/portal/desktop/request/";

/// One request that can be put to Files.
pub struct Request {
    pub kind: Kind,
    /// The path that stands for it at the front end.
    pub handle: String,
    /// The asking app's id. Empty: it has none, or one that is no name.
    pub app: String,
    pub allows_several: bool,
    /// As the app sent them: one of them goes back to it, letter for letter.
    filters: Vec<Filter>,
    /// A value for each of the app's extra menus.
    menus: Vec<(String, String)>,
    /// What Files is told beside the kind.
    details: HashMap<&'static str, Value<'static>>,
}

/// What says which request it is. The rest is for Files alone, a window's handle above all, and in no
/// log.
impl fmt::Debug for Request {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Request").field("kind", &self.kind).field("handle", &self.handle).field("app", &self.app).finish_non_exhaustive()
    }
}

impl Request {
    /// An error says which rule it breaks, in our words.
    pub fn read(kind: Kind, call: &Message) -> Result<Self, &'static str> {
        let body = call.body();
        let (handle, app, parent, title, options): (OwnedObjectPath, String, String, String, Options) =
            body.deserialize().map_err(|_| "it is not as the interface has it, or too long")?;
        let kind = if kind == Kind::OpenFiles && options.directory == Some(true) { Kind::OpenFolders } else { kind };
        let (filters, filter) = chosen_filters(options.filters.unwrap_or_default(), options.current_filter)?;
        let app = if is_name(app.as_bytes()) { app } else { String::new() };
        let allows_several = kind != Kind::Save && options.multiple == Some(true);

        let mut details: HashMap<&'static str, Value<'static>> = HashMap::new();
        details.insert("app", app.clone().into());
        details.insert("modal", options.modal.unwrap_or(true).into());
        if parent.strip_prefix("wayland:").is_some_and(|handle| !handle.is_empty()) && parent.len() <= MAX_HANDLE {
            details.insert("parent", parent.into());
        }
        for (key, text) in [("title", Some(title)), ("accept", options.accept_label.as_deref().map(unmarked))] {
            if let Some(text) = text.map(|text| cleaned(&text)).filter(|text| !text.is_empty()) {
                details.insert(key, text.into());
            }
        }
        if let Some(folder) = options.current_folder.and_then(path) {
            details.insert("folder", folder.into());
        }
        if !filters.is_empty() {
            let shown: Vec<Filter> = filters.iter().map(|(name, kinds)| (cleaned(name), kinds.clone())).collect();
            details.insert("filters", shown.into());
        }
        if let Some(filter) = filter {
            details.insert("filter", filter.into());
        }
        match kind {
            Kind::OpenFiles | Kind::OpenFolders => {
                details.insert("picks", if kind == Kind::OpenFolders { "folders" } else { "files" }.into());
                details.insert("several", allows_several.into());
            }
            Kind::Save => {
                if let Some(name) = options.current_name.map(|name| cleaned(&name)).filter(|name| is_name(name.as_bytes())) {
                    details.insert("name", name.into());
                }
                if let Some(file) = options.current_file.and_then(path) {
                    details.insert("file", file.into());
                }
            }
        }
        let menus = options.choices.unwrap_or_default().into_iter().map(first_value).collect();
        Ok(Self { kind, handle: handle.to_string(), app, allows_several, filters, menus, details })
    }

    /// Whether the app named no window of its own for the dialog, and there is something to find one
    /// by: its id, or who asked.
    pub fn needs_parent(&self) -> bool {
        !self.details.contains_key("parent") && (!self.app.is_empty() || self.caller().is_some())
    }

    /// The bus name of the connection that asked the front end, which wrote it into the request's
    /// path (`.../request/SENDER/TOKEN`, with the colon gone and each dot an underscore). The app
    /// chooses the token only, and nobody but the front end is heard here (dialogs.rs).
    pub fn caller(&self) -> Option<String> {
        let (sender, _token) = self.handle.strip_prefix(CALLERS)?.split_once('/')?;
        let is_number = |part: &str| !part.is_empty() && part.bytes().all(|b| b.is_ascii_digit());
        (sender.split('_').count() == 2 && sender.split('_').all(is_number)).then(|| format!(":{}", sender.replace('_', ".")))
    }

    /// What its requests are counted by, as to how often it asks: the app's id; for a program
    /// without one, its connection to the bus. No id holds a slash.
    pub fn asker(&self) -> String {
        match self.caller() {
            Some(caller) if self.app.is_empty() => format!("/{caller}"),
            _ => self.app.clone(),
        }
    }

    /// The window that the compositor names for it, by its handle.
    pub fn set_parent(&mut self, handle: &str) {
        if !handle.is_empty() {
            self.details.insert("parent", format!("wayland:{handle}").into());
        }
    }

    /// The dialog is to offer the choice between saving and reading only. It begins with saving, for no
    /// app can ask for the other.
    pub fn offer_access(&mut self) {
        self.details.insert("access", "save".into());
    }

    /// The kind and the details, as Files is asked.
    pub fn for_files(&self) -> (&'static str, &HashMap<&'static str, Value<'static>>) {
        let kind = match self.kind {
            Kind::OpenFiles | Kind::OpenFolders => "open",
            Kind::Save => "save",
        };
        (kind, &self.details)
    }

    /// What the app is told beside the files.
    pub fn results(&self, uris: Vec<String>, is_writable: bool, filter: Option<u32>) -> HashMap<&'static str, Value<'static>> {
        let mut results: HashMap<&'static str, Value<'static>> = HashMap::new();
        results.insert("uris", uris.into());
        if self.kind != Kind::Save {
            // Left out, it would mean yes to the front end.
            results.insert("writable", is_writable.into());
        }
        if let Some(filter) = filter.and_then(|index| self.filters.get(usize::try_from(index).ok()?)) {
            results.insert("current_filter", filter.clone().into());
        }
        if !self.menus.is_empty() {
            results.insert("choices", self.menus.clone().into());
        }
        results
    }
}

/// The filters to show, and the place of the one to begin with.
fn chosen_filters(filters: Vec<Filter>, current: Option<Filter>) -> Result<(Vec<Filter>, Option<u32>), &'static str> {
    // One filter and no list: that one is always applied.
    let filters = if filters.is_empty() { current.iter().cloned().collect() } else { filters };
    let mut kinds = filters.iter().flat_map(|(_, kinds)| kinds);
    if filters.len() > MAX_FILTERS || kinds.clone().count() > MAX_KINDS {
        return Err("too many filters");
    }
    if !kinds.all(|(kind, text)| *kind <= 1 && text.len() <= MAX_NAME) {
        return Err("a filter that is no pattern and no type, or too long");
    }
    let place = current.and_then(|current| filters.iter().position(|filter| *filter == current));
    Ok((filters, place.and_then(|place| u32::try_from(place).ok())))
}

/// The value an extra menu begins with. One with no values of its own is a check mark.
fn first_value((id, _, values, first): Menu) -> (String, String) {
    let first = match values.into_iter().next() {
        _ if !first.is_empty() => first,
        Some((value, _)) => value,
        None => "false".into(),
    };
    (id, first)
}

/// Whether it can be one name in a folder.
pub fn is_name(name: &[u8]) -> bool {
    !name.is_empty() && name.len() <= MAX_NAME && name != b"." && name != b".." && !name.contains(&b'/') && !name.contains(&0)
}

/// A whole path. The portal ends it with a zero byte.
fn path(mut path: Vec<u8>) -> Option<Vec<u8>> {
    if path.last() == Some(&0) {
        path.pop();
    }
    (path.first() == Some(&b'/') && path.len() <= MAX_PATH && !path.contains(&0)).then_some(path)
}

/// A button's word without the mark (`_`) before the letter that is its key. Two stand for one.
fn unmarked(text: &str) -> String {
    let mut letters = text.chars();
    std::iter::from_fn(|| letters.next().and_then(|letter| if letter == '_' { letters.next() } else { Some(letter) })).collect()
}

/// An app's own words for the screen: one line, with nothing in it that hides or turns the rest.
fn cleaned(text: &str) -> String {
    let mut clean = String::new();
    for letter in text.chars() {
        let letter = match letter {
            '\n' | '\r' | '\t' | '\u{b}' | '\u{c}' | '\u{85}' | '\u{2028}' | '\u{2029}' => ' ',
            // What sets the direction of writing.
            '\u{61c}' | '\u{200e}' | '\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}' => continue,
            _ if letter.is_control() => continue,
            _ => letter,
        };
        if clean.len().saturating_add(letter.len_utf8()) > MAX_TEXT {
            break;
        }
        clean.push(letter);
    }
    clean.trim().into()
}

#[cfg(test)]
pub mod tests {
    use super::*;

    pub fn call(options: HashMap<&str, Value<'_>>) -> Message {
        with(("org.example.App", "wayland:abc", "Attach", options))
    }

    fn with((app, parent, title, options): (&str, &str, &str, HashMap<&str, Value<'_>>)) -> Message {
        let handle = OwnedObjectPath::try_from("/org/freedesktop/portal/desktop/request/1_1/a").expect("a path");
        Message::method_call("/a", "OpenFile").expect("a call").build(&(handle, app, parent, title, options)).expect("a message")
    }

    fn text(request: &Request, key: &str) -> Option<String> {
        request.details.get(key).and_then(|value| String::try_from(value.try_clone().expect("a value")).ok())
    }

    fn bytes(request: &Request, key: &str) -> Option<Vec<u8>> {
        request.details.get(key).and_then(|value| Vec::<u8>::try_from(value.try_clone().expect("a value")).ok())
    }

    fn filter(name: &str, kinds: &[(u32, &str)]) -> Filter {
        (name.into(), kinds.iter().map(|(kind, text)| (*kind, (*text).into())).collect())
    }

    #[test]
    fn a_plain_request() {
        let request = Request::read(Kind::OpenFiles, &call(HashMap::new())).expect("a request");
        assert_eq!((request.app.as_str(), request.allows_several), ("org.example.App", false));
        assert_eq!(text(&request, "title").as_deref(), Some("Attach"));
        assert_eq!(text(&request, "parent").as_deref(), Some("wayland:abc"));
        assert_eq!(request.details.get("modal"), Some(&Value::from(true)));
        assert_eq!(request.for_files().0, "open");
        for absent in ["accept", "folder", "filters", "filter", "name", "file"] {
            assert!(!request.details.contains_key(absent), "{absent}");
        }
    }

    #[test]
    fn a_folder_is_asked_for_as_one() {
        let options = || HashMap::from([("directory", Value::from(true)), ("multiple", Value::from(true))]);
        let request = Request::read(Kind::OpenFiles, &call(options())).expect("a request");
        assert_eq!((request.kind, request.for_files().0, text(&request, "picks").as_deref()), (Kind::OpenFolders, "open", Some("folders")));
        assert!(request.allows_several && request.results(Vec::new(), true, None).contains_key("writable"));
        assert_eq!(Request::read(Kind::Save, &call(options())).expect("a request").kind, Kind::Save, "a save knows no such word");
    }

    #[test]
    fn only_a_request_that_names_no_window_is_given_one() {
        let read = |app, parent| Request::read(Kind::OpenFiles, &with((app, parent, "", HashMap::new()))).expect("a request");
        assert!(!read("org.example.App", "wayland:abc").needs_parent(), "it names its own");
        assert!(read("", "").needs_parent(), "no id, but who asked is known");
        let mut nobody = read("", "");
        nobody.handle = "/a".to_string();
        assert!(!nobody.needs_parent(), "no app and nobody who asked");
        assert!(read("org.example.App", "wayland:").needs_parent(), "an empty handle is none");
        let mut request = read("org.example.App", "x11:12");
        assert!(request.needs_parent());
        request.set_parent("");
        assert!(request.needs_parent(), "an empty handle is none");
        request.set_parent("abc");
        assert_eq!(text(&request, "parent").as_deref(), Some("wayland:abc"));
    }

    #[test]
    fn who_asked_is_read_from_the_path_that_the_front_end_wrote() {
        let mut request = Request::read(Kind::OpenFiles, &with(("", "", "", HashMap::new()))).expect("a request");
        for (path, caller) in [
            ("/org/freedesktop/portal/desktop/request/1_42/t1", Some(":1.42")),
            ("/org/freedesktop/portal/desktop/request/1_42", None),
            ("/org/freedesktop/portal/desktop/request/142/t1", None),
            ("/org/freedesktop/portal/desktop/request/1_4_2/t1", None),
            ("/org/freedesktop/portal/desktop/request/1_a/t1", None),
            ("/org/example/request/1_42/t1", None),
        ] {
            request.handle = path.to_string();
            assert_eq!(request.caller().as_deref(), caller, "{path}");
            assert_eq!(request.needs_parent(), caller.is_some(), "{path}");
        }
    }

    #[test]
    fn a_program_with_no_id_is_counted_by_its_connection() {
        let asker = |app, path: &str| {
            let mut request = Request::read(Kind::OpenFiles, &with((app, "", "", HashMap::new()))).expect("a request");
            request.handle = path.to_string();
            request.asker()
        };
        assert_eq!(asker("org.example.App", "/org/freedesktop/portal/desktop/request/1_42/t"), "org.example.App");
        assert_eq!(asker("", "/org/freedesktop/portal/desktop/request/1_42/t"), "/:1.42");
        assert_eq!(asker("", "/org/freedesktop/portal/desktop/request/1_43/t"), "/:1.43");
        assert_eq!(asker("", "/a"), "");
    }

    #[test]
    fn a_windows_handle_is_in_no_log() {
        let mut named = Request::read(Kind::OpenFiles, &with(("org.example.App", "wayland:itsown", "", HashMap::new()))).expect("a request");
        for handle in ["itsown", "given"] {
            let written = format!("{named:?}");
            assert!(written.contains("org.example.App") && !written.contains(handle), "{written}");
            named.set_parent("given");
        }
    }

    #[test]
    fn a_choice_of_rights_begins_with_saving() {
        let mut request = Request::read(Kind::OpenFiles, &call(HashMap::new())).expect("a request");
        assert!(!request.details.contains_key("access"));
        request.offer_access();
        assert_eq!(text(&request, "access").as_deref(), Some("save"));
    }

    #[test]
    fn who_asks_is_one_name() {
        for wrong in ["", ".", "..", "a/b", "../a", &"a".repeat(256)] {
            let request = Request::read(Kind::OpenFiles, &with((wrong, "x11:12", "", HashMap::new()))).expect("a request");
            assert_eq!(request.app, "", "{wrong}");
            assert!(!request.details.contains_key("parent") && !request.details.contains_key("title"));
        }
    }

    #[test]
    fn a_path_loses_the_zero_at_its_end() {
        let long = [b"/".to_vec(), vec![b'a'; 4094]].concat();
        for (sent, kept) in [
            (b"/a b\0".to_vec(), Some(b"/a b".to_vec())),
            (b"/a b".to_vec(), Some(b"/a b".to_vec())),
            (b"/\xff%\0".to_vec(), Some(b"/\xff%".to_vec())),
            ([long.clone(), vec![0]].concat(), Some(long.clone())),
            ([long, b"a\0".to_vec()].concat(), None),
            (b"/a\0b\0".to_vec(), None),
            (b"/a\0\0".to_vec(), None),
            (b"a\0".to_vec(), None),
            (b"\0".to_vec(), None),
            (Vec::new(), None),
        ] {
            let options = HashMap::from([("current_folder", Value::from(sent.clone())), ("current_file", Value::from(sent))]);
            let request = Request::read(Kind::Save, &call(options)).expect("a request");
            assert_eq!(bytes(&request, "folder"), kept);
            assert_eq!(bytes(&request, "file"), kept);
        }
    }

    #[test]
    fn a_suggested_name_is_one_name() {
        for (sent, is_kept) in [("Report.pdf", true), ("a/b", false), ("..", false), ("", false), (&"n".repeat(255), true), (&"n".repeat(256), false)] {
            let request = Request::read(Kind::Save, &call(HashMap::from([("current_name", Value::from(sent))]))).expect("a request");
            assert_eq!(text(&request, "name").is_some(), is_kept, "{sent}");
        }
    }

    #[test]
    fn a_suggested_name_reads_as_it_is_saved() {
        for (sent, kept) in [("Bill\u{202e}fdp.sh", Some("Billfdp.sh")), ("Two\nlines.txt ", Some("Two lines.txt")), ("\u{2066}..", None), ("تقرير.pdf", Some("تقرير.pdf"))] {
            let request = Request::read(Kind::Save, &call(HashMap::from([("current_name", Value::from(sent))]))).expect("a request");
            assert_eq!(text(&request, "name").as_deref(), kept, "{sent:?}");
        }
    }

    #[test]
    fn an_apps_words_are_cleaned() {
        assert_eq!(cleaned("Save\nas\u{202e}gpj.\u{7} "), "Save asgpj.");
        assert_eq!(cleaned("\u{2066}\u{0}\t"), "");
        assert_eq!(cleaned(&"é".repeat(200)).len(), 256);
        assert_eq!(cleaned(&"€".repeat(200)).len(), 255);
    }

    #[test]
    fn a_buttons_word_has_no_mark() {
        for (sent, shown) in [("_Save", Some("Save")), ("Sa_ve", Some("Save")), ("a__b", Some("a_b")), ("Save_", Some("Save")), ("_", None)] {
            let request = Request::read(Kind::Save, &call(HashMap::from([("accept_label", Value::from(sent))]))).expect("a request");
            assert_eq!(text(&request, "accept").as_deref(), shown, "{sent}");
        }
    }

    #[test]
    fn filters_go_out_clean_and_come_back_as_sent() {
        let long = format!("Pictures\n{}", "p".repeat(300));
        let (all, pictures) = (filter("All", &[(0, "*")]), filter(&long, &[(1, "image/*"), (0, "*.png")]));
        let options = HashMap::from([("filters", Value::from(vec![all.clone(), pictures.clone()])), ("current_filter", Value::from(pictures.clone()))]);
        let request = Request::read(Kind::OpenFiles, &call(options)).expect("a request");
        assert_eq!(request.details.get("filter"), Some(&Value::from(1_u32)));
        let shown = request.details.get("filters").expect("filters").to_string();
        assert!(shown.contains("Pictures ppp") && !shown.contains(&"p".repeat(257)), "{shown}");
        let results = request.results(Vec::new(), true, Some(1));
        assert_eq!(results.get("current_filter"), Some(&Value::from(pictures)));
        assert!(!request.results(Vec::new(), true, Some(2)).contains_key("current_filter"));
        assert!(!request.results(Vec::new(), true, None).contains_key("current_filter"));
    }

    #[test]
    fn one_filter_alone_is_always_applied() {
        let only = filter("Text", &[(0, "*.txt")]);
        let request = Request::read(Kind::OpenFiles, &call(HashMap::from([("current_filter", Value::from(only.clone()))]))).expect("a request");
        assert_eq!((request.filters.as_slice(), request.details.get("filter")), ([only.clone()].as_slice(), Some(&Value::from(0_u32))));
        // One that is not in the app's own list says nothing.
        let options = HashMap::from([("filters", Value::from(vec![filter("All", &[(0, "*")])])), ("current_filter", Value::from(only))]);
        let request = Request::read(Kind::OpenFiles, &call(options)).expect("a request");
        assert!(!request.details.contains_key("filter") && request.filters.len() == 1);
    }

    #[test]
    fn a_request_past_the_limits_is_refused() {
        let refused = |filters: Vec<Filter>| Request::read(Kind::OpenFiles, &call(HashMap::from([("filters", Value::from(filters))]))).is_err();
        let kinds = |count: usize| filter("a", &vec![(0, "*.a"); count]);
        assert!(!refused(vec![kinds(1); 256]) && refused(vec![kinds(1); 257]));
        assert!(!refused(vec![kinds(1024); 2]) && refused(vec![kinds(1024), kinds(1025)]));
        assert!(!refused(vec![filter("a", &[(0, &"a".repeat(255))])]) && refused(vec![filter("a", &[(0, &"a".repeat(256))])]));
        assert!(refused(vec![filter("a", &[(2, "a")])]));
        assert!(Request::read(Kind::OpenFiles, &call(HashMap::from([("multiple", Value::from("yes"))]))).is_err());
    }

    #[test]
    fn an_extra_menu_begins_with_the_apps_value() {
        let menu = |values: &[&str], first: &str| -> Menu { ("id".into(), "Label".into(), values.iter().map(|value| ((*value).into(), "l".into())).collect(), first.into()) };
        for (menu, expected) in [(menu(&["utf8", "latin"], "latin"), "latin"), (menu(&["utf8", "latin"], ""), "utf8"), (menu(&[], ""), "false"), (menu(&[], "true"), "true")] {
            assert_eq!(first_value(menu), ("id".to_string(), expected.to_string()));
        }
    }

    #[test]
    fn a_save_never_says_writable() {
        let save = Request::read(Kind::Save, &call(HashMap::new())).expect("a request");
        assert!(!save.results(Vec::new(), true, None).contains_key("writable"));
        let open = Request::read(Kind::OpenFiles, &call(HashMap::new())).expect("a request");
        assert_eq!(open.results(Vec::new(), false, None).get("writable"), Some(&Value::from(false)));
    }
}
