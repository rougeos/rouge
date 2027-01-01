//! The messages as types (com.rougeos.Permissions.varlink). A call is parsed
//! straight into them, so that nothing a caller nests is walked.

use rouge_peer::folder;
use serde::de::value::MapAccessDeserializer;
use serde::de::{MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::value::RawValue;

pub const INTERFACE: &str = "com.rougeos.Permissions";
/// The longest call: an app's id of 255 bytes, a token of 256, eight folders
/// with the longest names and three other words.
pub const CALL_MAX: usize = 4096;
/// The most folders that a start names (Flatpak's own most).
const FOLDERS_MAX: usize = 8;
/// The words that the dialog asks about, in the order it shows them.
pub const WORDS: [&str; 4] = [FILES, "notifications", MICROPHONE, REAUTHENTICATION];
/// All of the person's folders; the row of the folders one by one too.
pub const FILES: &str = "files";
/// Its switch always starts off.
pub const MICROPHONE: &str = "microphone";
/// To ask whether it is the person (D475). Its switch starts on for every app.
pub const REAUTHENTICATION: &str = "reauthentication";
/// The words that programs are seen to use (Tell).
const USED: [&str; 1] = [MICROPHONE];

/// An object and nothing else: serde's derived readers also take a struct
/// written as an array, which Varlink does not.
struct Object<T>(T);

impl<'de, T: Deserialize<'de>> Deserialize<'de> for Object<T> {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Object<T>, D::Error> {
        struct V<T>(std::marker::PhantomData<T>);
        impl<'de, T: Deserialize<'de>> Visitor<'de> for V<T> {
            type Value = Object<T>;
            fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
                f.write_str("an object")
            }
            fn visit_map<A: MapAccess<'de>>(self, a: A) -> Result<Object<T>, A::Error> {
                T::deserialize(MapAccessDeserializer::new(a)).map(Object)
            }
        }
        d.deserialize_map(V(std::marker::PhantomData))
    }
}

fn object<'de, T: Deserialize<'de>, D: Deserializer<'de>>(d: D) -> Result<T, D::Error> {
    Object::deserialize(d).map(|o| o.0)
}

fn objects<'de, T: Deserialize<'de>, D: Deserializer<'de>>(d: D) -> Result<Vec<T>, D::Error> {
    Vec::<Object<T>>::deserialize(d).map(|all| all.into_iter().map(|o| o.0).collect())
}

/// `more` and `oneway` where the interface says so.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Envelope<'a> {
    method: String,
    #[serde(borrow)]
    parameters: Option<&'a RawValue>,
    more: Option<bool>,
    oneway: Option<bool>,
}

/// An install of an app and the build of it.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Asked {
    pub installation: String,
    pub commit: String,
}

impl Asked {
    /// As rouge-answers takes it, which keeps it: the one as Flatpak writes it
    /// (`none` where a file system keeps no births), the other a SHA-256.
    pub fn is_one(&self) -> bool {
        let is_hex = |s: &str| s.bytes().all(|c| matches!(c, b'0'..=b'9' | b'a'..=b'f'));
        let halves = self.installation.split_once('-').is_some_and(|(a, b)| [a, b].iter().all(|h| (1..=16).contains(&h.len()) && is_hex(h)));
        (halves || self.installation == "none") && self.commit.len() == 64 && is_hex(&self.commit)
    }
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Start {
    pub app: String,
    pub words: Vec<String>,
    #[serde(deserialize_with = "object")]
    pub asked: Asked,
    pub token: Option<String>,
    pub may_ask: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Said {
    pub word: String,
    pub yes: bool,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Number {
    number: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct AnswerParameters {
    number: String,
    #[serde(deserialize_with = "objects")]
    answers: Vec<Said>,
}

/// The strongest first.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "lowercase")]
pub enum State {
    Open,
    Waiting,
    Refused,
}

/// One recording, as the rule beside the sound server tells it.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Recording {
    pub number: i64,
    pub word: String,
    pub state: Option<State>,
    pub app: Option<String>,
    pub name: Option<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct TellParameters {
    #[serde(rename = "use")]
    recording: Option<Object<Recording>>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct None {}

#[derive(Debug, PartialEq, Eq)]
pub enum Call {
    Watch { more: bool },
    Shown { number: String },
    Answer { number: String, answers: Vec<Said> },
    Close { number: String },
    Start { start: Start, more: bool },
    Uses { more: bool },
    Tell(Option<Recording>),
}

/// Why a call is not answered, as the error to send.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    NotAllowed,
    BadRequest,
    Gone,
    Failed,
    /// Varlink's own.
    MethodNotFound,
}

impl Error {
    pub fn reply(self) -> Vec<u8> {
        let name = match self {
            Error::MethodNotFound => "org.varlink.service.MethodNotFound".to_string(),
            e => format!("{INTERFACE}.{e:?}"),
        };
        serde_json::json!({"error": name, "parameters": {}}).to_string().into_bytes()
    }
}

/// An app's id as Flatpak allows it: at least two parts between dots, none
/// empty, of `[A-Za-z0-9_-]`, at most 255 bytes.
fn is_app_id(id: &str) -> bool {
    id.len() <= 255
        && id.split('.').count() >= 2
        && id.split('.').all(|p| !p.is_empty() && p.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_' || c == b'-'))
}

fn has_twice<T: PartialEq>(all: &[T]) -> bool {
    (1..all.len()).any(|i| all[..i].contains(&all[i]))
}

pub fn parse(message: &[u8]) -> Result<Call, Error> {
    fn read<T: for<'a> Deserialize<'a>>(parameters: &str) -> Result<T, Error> {
        serde_json::from_str::<Object<T>>(parameters).map(|o| o.0).map_err(|_| Error::BadRequest)
    }
    let Object(envelope) = serde_json::from_slice::<Object<Envelope>>(message).map_err(|_| Error::BadRequest)?;
    let parameters = envelope.parameters.map_or("{}", RawValue::get);
    let more = envelope.more == Some(true);
    // One that wants no answer is a Tell, and a Tell is one of those.
    if (envelope.oneway == Some(true)) != (envelope.method == format!("{INTERFACE}.Tell")) || (more && envelope.oneway == Some(true)) {
        return Err(Error::BadRequest);
    }
    match envelope.method.strip_prefix(INTERFACE).and_then(|m| m.strip_prefix('.')) {
        Some("Watch") => read::<None>(parameters).map(|_| Call::Watch { more }),
        Some("Uses") => read::<None>(parameters).map(|_| Call::Uses { more }),
        Some("Tell") => {
            let recording = read::<TellParameters>(parameters)?.recording.map(|r| r.0);
            let is_right = |r: &Recording| USED.contains(&r.word.as_str()) && r.app.as_deref().is_none_or(is_app_id);
            recording.iter().all(is_right).then_some(Call::Tell(recording)).ok_or(Error::BadRequest)
        }
        Some("Shown") => read::<Number>(parameters).map(|p| Call::Shown { number: p.number }),
        Some("Close") => read::<Number>(parameters).map(|p| Call::Close { number: p.number }),
        Some("Answer") => {
            let p: AnswerParameters = read(parameters)?;
            let words: Vec<&str> = p.answers.iter().map(|a| a.word.as_str()).collect();
            if has_twice(&words) {
                return Err(Error::BadRequest);
            }
            Ok(Call::Answer { number: p.number, answers: p.answers })
        }
        Some("Start") => {
            let start: Start = read(parameters)?;
            let is_token = |t: &String| (1..=256).contains(&t.len()) && t.bytes().all(|c| c.is_ascii_graphic());
            let is_start = is_app_id(&start.app) && start.asked.is_one();
            // Some folders, or `files` for all of them: never both.
            let folders = start.words.iter().filter(|w| folder::parse(w).is_some()).count();
            let are_words = start.words.iter().all(|w| WORDS.contains(&w.as_str()) || folder::parse(w).is_some())
                && folders <= FOLDERS_MAX
                && (folders == 0 || !start.words.iter().any(|w| w == FILES));
            if !is_start || !are_words || has_twice(&start.words) || !start.token.iter().all(is_token) {
                return Err(Error::BadRequest);
            }
            Ok(Call::Start { start, more })
        }
        _ => Err(Error::MethodNotFound),
    }
}

#[derive(Clone, Copy, Debug, Serialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    First,
    Update,
    Alone,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Maker {
    Ours,
    Confirmed,
    NotConfirmed,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum NameFrom {
    Source,
    App,
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
pub struct Permission {
    pub word: String,
    pub on: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    /// On `files` alone: the folders that are asked about, where they are not
    /// all of them. Never empty.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub folders: Option<Vec<Folder>>,
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
pub struct Folder {
    pub name: String,
    pub level: Level,
}

#[derive(Clone, Copy, Debug, Serialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Level {
    Read,
    Write,
}

/// What a program does with a word, for the sign.
#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
pub struct Use {
    pub word: String,
    pub state: State,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub app: Option<String>,
    pub name: String,
    pub since: i64,
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
pub struct Question {
    pub number: String,
    pub kind: Kind,
    pub id: String,
    pub name: String,
    pub name_from: NameFrom,
    pub source: String,
    pub maker: Maker,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub publisher: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_packaged_by_source: Option<bool>,
    pub risks: Vec<&'static str>,
    pub running: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub token: Option<String>,
    pub permissions: Vec<Permission>,
}

/// What a start gets.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Now {
    Waiting,
    Go,
    Closed,
    NobodyToAsk,
}

#[derive(Serialize)]
struct Reply<T> {
    parameters: T,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    continues: bool,
}

fn reply(parameters: impl Serialize, continues: bool) -> Vec<u8> {
    serde_json::to_vec(&Reply { parameters, continues }).expect("texts and booleans")
}

pub fn done() -> Vec<u8> {
    reply(serde_json::json!({}), false)
}

pub fn watch_reply(question: Option<&Question>, more: bool) -> Vec<u8> {
    #[derive(Serialize)]
    struct Shown<'a> {
        #[serde(skip_serializing_if = "Option::is_none")]
        question: Option<&'a Question>,
    }
    reply(Shown { question }, more)
}

pub fn uses_reply(uses: &[Use], more: bool) -> Vec<u8> {
    reply(serde_json::json!({"uses": uses}), more)
}

pub fn start_reply(now: Now) -> Vec<u8> {
    let parameters = match now {
        Now::Waiting => serde_json::json!({"now": "waiting"}),
        Now::Go => serde_json::json!({"now": "go"}),
        Now::Closed => serde_json::json!({"now": "stop", "why": "closed"}),
        Now::NobodyToAsk => serde_json::json!({"now": "stop", "why": "nobody-to-ask"}),
    };
    reply(parameters, now == Now::Waiting)
}

#[cfg(test)]
pub mod tests {
    use super::*;

    pub fn start(app: &str) -> Start {
        Start {
            app: app.into(),
            words: vec!["files".into(), "notifications".into()],
            asked: Asked { installation: "1f-2".into(), commit: "0f".repeat(32) },
            token: None,
            may_ask: true,
        }
    }

    pub fn question(app: &str) -> Question {
        Question {
            number: String::new(),
            kind: Kind::First,
            id: app.into(),
            name: "The App".into(),
            name_from: NameFrom::Source,
            source: "Flathub".into(),
            maker: Maker::NotConfirmed,
            publisher: None,
            is_packaged_by_source: None,
            risks: vec!["maker-not-confirmed"],
            running: false,
            token: None,
            permissions: vec![Permission { word: "files".into(), on: false, reason: None, folders: None }],
        }
    }

    fn call(method: &str, parameters: &str) -> Result<Call, Error> {
        parse(format!(r#"{{"method":"com.rougeos.Permissions.{method}","parameters":{parameters}}}"#).as_bytes())
    }

    /// The names here are the file's: a test on the image has it checked by
    /// varlinkctl.
    #[test]
    fn the_interface_is_the_files() {
        let file = include_str!("../com.rougeos.Permissions.varlink");
        let code: Vec<&str> = file.lines().map(|l| l.split('#').next().unwrap()).flat_map(str::split_whitespace).collect();
        let i = code.join(" ");
        for part in [
            "interface com.rougeos.Permissions ",
            "type Kind (first, update, alone)",
            "type Folder ( name: string, level: (read, write) )",
            "type Permission ( word: string, on: bool, reason: ?string, folders: ?[]Folder )",
            "type Question ( number: string, kind: Kind, id: string, name: string, name_from: (source, app), source: string, \
             maker: (ours, confirmed, not_confirmed), publisher: ?string, is_packaged_by_source: ?bool, risks: []string, running: bool, token: ?string, permissions: []Permission )",
            "type Said ( word: string, yes: bool )",
            "method Watch() -> (question: ?Question)",
            "method Shown(number: string) -> ()",
            "method Answer(number: string, answers: []Said) -> ()",
            "method Close(number: string) -> ()",
            "type Asked ( installation: string, commit: string )",
            "type Use ( word: string, state: (open, waiting, refused), app: ?string, name: string, since: int )",
            "method Uses() -> (uses: []Use)",
            "type Recording ( number: int, word: string, state: ?(open, waiting, refused), app: ?string, name: ?string )",
            "method Tell(use: ?Recording) -> ()",
            "method Start(app: string, words: []string, asked: Asked, token: ?string, may_ask: bool) -> ( now: (waiting, go, stop), why: ?string )",
            "error NotAllowed ()",
            "error BadRequest ()",
            "error Gone ()",
            "error Failed ()",
        ] {
            assert!(i.contains(part), "{part}\n{i}");
        }
        let count = |word: &str| i.matches(&format!("{word} ")).count();
        assert_eq!((count("method"), count("type"), count("error")), (7, 8, 4));
    }

    #[test]
    fn calls_are_read() {
        let start_with = |more: &str| format!(r#"{{"app":"a.b.C","words":["files","notifications"],"asked":{{"installation":"1f-2","commit":"{}"}},"may_ask":true{more}}}"#, "0f".repeat(32));
        assert_eq!(call("Start", &start_with("")), Ok(Call::Start { start: start("a.b.C"), more: false }));
        let with = Start { token: Some("a-token".into()), ..start("a.b.C") };
        assert_eq!(call("Start", &start_with(r#","token":"a-token""#)), Ok(Call::Start { start: with, more: false }));
        assert_eq!(parse(br#"{"method":"com.rougeos.Permissions.Watch","more":true}"#), Ok(Call::Watch { more: true }));
        assert_eq!(call("Watch", "{}"), Ok(Call::Watch { more: false }));
        assert_eq!(call("Shown", r#"{"number":"1-2"}"#), Ok(Call::Shown { number: "1-2".into() }));
        assert_eq!(call("Close", r#"{"number":"1-2"}"#), Ok(Call::Close { number: "1-2".into() }));
        let said = vec![Said { word: "files".into(), yes: true }];
        assert_eq!(call("Answer", r#"{"number":"1","answers":[{"word":"files","yes":true}]}"#), Ok(Call::Answer { number: "1".into(), answers: said }));
        assert_eq!(call("Answer", r#"{"number":"1","answers":[]}"#), Ok(Call::Answer { number: "1".into(), answers: vec![] }));

        let tell = |parameters: &str| parse(format!(r#"{{"method":"com.rougeos.Permissions.Tell","oneway":true,"parameters":{parameters}}}"#).as_bytes());
        let recording = |state, app: Option<&str>, name: Option<&str>| Recording { number: 7, word: "microphone".into(), state, app: app.map(String::from), name: name.map(String::from) };
        assert_eq!(tell("{}"), Ok(Call::Tell(None)));
        assert_eq!(tell(r#"{"use":{"number":7,"word":"microphone"}}"#), Ok(Call::Tell(Some(recording(None, None, None)))));
        assert_eq!(tell(r#"{"use":{"number":7,"word":"microphone","state":"waiting","app":"a.b.C","name":"x"}}"#), Ok(Call::Tell(Some(recording(Some(State::Waiting), Some("a.b.C"), Some("x"))))));
        for bad in [r#"{"use":{"number":7,"word":"files"}}"#, r#"{"use":{"number":7,"word":"microphone","app":"x"}}"#, r#"{"use":{"word":"microphone"}}"#, r#"{"use":{"number":7,"word":"microphone","state":"on"}}"#, r#"{"use":[7,"microphone"]}"#, r#"{"x":1}"#] {
            assert_eq!(tell(bad), Err(Error::BadRequest), "{bad}");
        }
        // It has no answer, and nothing else does without one.
        assert_eq!(call("Tell", "{}"), Err(Error::BadRequest));
        assert_eq!(parse(br#"{"method":"com.rougeos.Permissions.Tell","oneway":true,"more":true}"#), Err(Error::BadRequest));
        assert_eq!(parse(br#"{"method":"com.rougeos.Permissions.Uses","more":true}"#), Ok(Call::Uses { more: true }));

        // Folders one by one, the longest names there are, in the longest call.
        let folders: Vec<String> = (0..FOLDERS_MAX).map(|i| format!("folder:rw:xdg-download/{i}{}", "\u{1f600}".repeat(50))).chain(["notifications".into(), "reauthentication".into()]).collect();
        let longest = start_with(&format!(r#","token":"{}""#, "x".repeat(256)))
            .replace("a.b.C", &format!("a.{}", "b".repeat(253)))
            .replace(r#"["files","notifications"]"#, &serde_json::to_string(&folders).unwrap());
        assert!(longest.len() < CALL_MAX - 100, "{}", longest.len());
        assert!(matches!(call("Start", &longest), Ok(Call::Start { start, .. }) if start.words == folders));
        let many: Vec<String> = (0..=FOLDERS_MAX).map(|i| format!("folder:rw:xdg-download/{i}")).collect();

        let bad = [
            ("Start", start_with("").replace(r#"["files","notifications"]"#, &serde_json::to_string(&many).unwrap())),
            ("Start", start_with("").replace("\"notifications\"", "\"folder:rw:xdg-download\"")),
            ("Start", start_with("").replace("\"files\"", "\"folder:rw:user\"")),
            ("Start", start_with("").replace("\"files\"", "\"folder:rw:xdg-download/..\"")),
            ("Start", start_with("").replace("\"files\"", "\"folder:rw:xdg-download\",\"folder:rw:xdg-download\"")),
            ("Start", start_with("").replace("a.b.C", "../a.b")),
            ("Start", start_with("").replace("a.b.C", "app")),
            ("Start", start_with("").replace("\"files\"", "\"notifications\"")),
            ("Start", start_with("").replace("\"files\"", "\"network\"")),
            ("Start", start_with("").replace(",\"may_ask\":true", "")),
            ("Start", start_with(r#","more":1"#)),
            ("Start", start_with(r#","token":"a b""#)),
            ("Start", start_with(r#","token":"""#)),
            ("Start", start_with("").replace("1f-2", "1f")),
            ("Start", start_with("").replace("1f-2", "1f-2 ")),
            ("Start", start_with("").replace("1f-2", "1F-2")),
            ("Start", start_with("").replace("0f0f", "0f0")),
            ("Start", start_with("").replace("0f0f", "0g0f")),
            ("Start", start_with(&format!(r#","token":"{}""#, "x".repeat(257)))),
            ("Start", start_with("").replace(r#"{"installation":"#, "[").replace(r#""},"#, r#""],"#)),
            ("Answer", r#"{"number":"1","answers":[{"word":"files","yes":true},{"word":"files","yes":false}]}"#.into()),
            ("Answer", r#"{"number":"1","answers":[["files",true]]}"#.into()),
            ("Answer", r#"{"number":"1"}"#.into()),
            ("Shown", r#"{"number":1}"#.into()),
            ("Shown", "[\"1\"]".into()),
            ("Watch", r#"{"x":1}"#.into()),
        ];
        for (method, parameters) in bad {
            assert_eq!(call(method, &parameters), Err(Error::BadRequest), "{method} {parameters}");
        }
        assert_eq!(call("Ask", "{}"), Err(Error::MethodNotFound));
        for none in [&b""[..], b"x", b"[]", br#"{"method":"com.rougeos.Permissions.Watch","oneway":true}"#] {
            assert_eq!(parse(none), Err(Error::BadRequest));
        }
    }

    #[test]
    fn replies_are_written() {
        let text = |v: Vec<u8>| String::from_utf8(v).unwrap();
        assert_eq!(text(watch_reply(None, true)), r#"{"parameters":{},"continues":true}"#);
        let full = Question { number: "1-2".into(), publisher: Some("jan.ai".into()), maker: Maker::Confirmed, risks: vec![], token: Some("t".into()), ..question("a.b.C") };
        assert_eq!(
            text(watch_reply(Some(&full), false)),
            concat!(
                r#"{"parameters":{"question":{"number":"1-2","kind":"first","id":"a.b.C","name":"The App","name_from":"source","source":"Flathub","#,
                r#""maker":"confirmed","publisher":"jan.ai","risks":[],"running":false,"token":"t","permissions":[{"word":"files","on":false}]}}}"#
            )
        );
        assert!(text(watch_reply(Some(&question("a.b.C")), false)).contains(r#""maker":"not_confirmed","risks":["maker-not-confirmed"],"running":false,"permissions""#));
        let mut why = question("a.b.C");
        why.kind = Kind::Alone;
        why.permissions[0].reason = Some("To talk".into());
        assert!(text(watch_reply(Some(&why), false)).contains(r#""kind":"alone""#));
        assert!(text(watch_reply(Some(&why), false)).contains(r#"{"word":"files","on":false,"reason":"To talk"}"#));
        why.permissions[0].folders = Some(vec![Folder { name: "xdg-download".into(), level: Level::Write }, Folder { name: "files".into(), level: Level::Read }]);
        assert!(text(watch_reply(Some(&why), false)).contains(r#""folders":[{"name":"xdg-download","level":"write"},{"name":"files","level":"read"}]}"#));
        let mut one = Use { word: "microphone".into(), state: State::Open, app: Some("a.b.C".into()), name: String::new(), since: 5 };
        assert_eq!(text(uses_reply(&[], true)), r#"{"parameters":{"uses":[]},"continues":true}"#);
        assert!(text(uses_reply(std::slice::from_ref(&one), false)).contains(r#""app":"a.b.C""#));
        (one.app, one.name) = (None, "x".into());
        let said: serde_json::Value = serde_json::from_slice(&uses_reply(&[one], false)).unwrap();
        assert_eq!(said, serde_json::json!({"parameters": {"uses": [{"word": "microphone", "state": "open", "name": "x", "since": 5}]}}));
        let starts = [Now::Waiting, Now::Go, Now::Closed, Now::NobodyToAsk].map(|n| text(start_reply(n)));
        assert_eq!(starts, [
            r#"{"parameters":{"now":"waiting"},"continues":true}"#,
            r#"{"parameters":{"now":"go"}}"#,
            r#"{"parameters":{"now":"stop","why":"closed"}}"#,
            r#"{"parameters":{"now":"stop","why":"nobody-to-ask"}}"#,
        ]);
        assert_eq!((text(done()), text(Error::Gone.reply())), (r#"{"parameters":{}}"#.into(), r#"{"error":"com.rougeos.Permissions.Gone","parameters":{}}"#.into()));
    }
}
