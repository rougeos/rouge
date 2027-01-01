//! The messages as types (com.rougeos.Answers.varlink). A call is parsed
//! straight into them, so that nothing a caller nests is walked and nothing
//! it sends comes back.

use serde::de::value::MapAccessDeserializer;
use serde::de::{MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::value::RawValue;

pub const INTERFACE: &str = "com.rougeos.Answers";
/// The longest call: an app's id of 255 bytes and 32 words, each a folder's
/// with the longest name, written at its longest.
pub const CALL_MAX: usize = 16 << 10;
/// The most words in one call: every word of the image's list, and a no for
/// every folder word that is kept of an app.
pub const WORDS_MAX: usize = 32;
/// The most folder words kept of one app.
pub const FOLDERS_MAX: usize = rouge_peer::folder::KEPT_MAX;
/// The longest reply, as the interface promises it (`the_largest_answer_fits`).
#[cfg(test)]
pub const REPLY_MAX: usize = 1 << 20;
/// The highest revision: every whole number up to it is exact in JavaScript.
pub const REVISION_MAX: u64 = (1 << 53) - 1;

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

/// No `oneway`, `more` or `upgrade`: one call a connection, one reply.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Envelope<'a> {
    method: String,
    #[serde(borrow)]
    parameters: Option<&'a RawValue>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ReadParameters {
    app: Option<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct SaveParameters {
    app: String,
    origin: Origin,
    #[serde(deserialize_with = "objects")]
    answers: Vec<Answer>,
    revision: Option<u64>,
    asked: Option<Object<Asked>>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct SaidParameters {
    user: u32,
    app: String,
    word: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ForgetParameters {
    app: String,
}

fn objects<'de, D: Deserializer<'de>>(d: D) -> Result<Vec<Answer>, D::Error> {
    let v: Vec<Object<Answer>> = Vec::deserialize(d)?;
    Ok(v.into_iter().map(|o| o.0).collect())
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Origin {
    First,
    Alone,
    Settings,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Answer {
    pub word: String,
    pub yes: bool,
}

/// An install of an app, and the build of it.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Asked {
    pub installation: String,
    pub commit: String,
}

impl Asked {
    /// The one as Flatpak writes it (`none` where a file system keeps no
    /// births), the other a SHA-256.
    pub fn is_one(&self) -> bool {
        is_installation(&self.installation) && self.commit.len() == 64 && is_hex(&self.commit)
    }
}

fn is_hex(s: &str) -> bool {
    s.bytes().all(|c| matches!(c, b'0'..=b'9' | b'a'..=b'f'))
}

fn is_installation(s: &str) -> bool {
    let halves = s.split_once('-').is_some_and(|(a, b)| [a, b].iter().all(|h| (1..=16).contains(&h.len()) && is_hex(h)));
    halves || s == "none"
}

/// The app that was chosen for one kind of link (D473): one install of it, or,
/// with no `installation`, the copy that comes with the system.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Chosen {
    pub id: String,
    pub source: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub installation: Option<String>,
}

impl Chosen {
    pub fn is_one(&self) -> bool {
        is_app_id(&self.id)
            && (1..=NAME_MAX).contains(&self.source.len())
            && !self.source.chars().any(char::is_control)
            && self.installation.as_deref().is_none_or(is_installation)
    }
}

#[derive(Debug, Serialize, PartialEq, Eq)]
pub struct Link {
    pub scheme: String,
    #[serde(flatten)]
    pub chosen: Chosen,
}

/// The longest name of a kind of link, and of a source.
const NAME_MAX: usize = 255;

/// A kind of link by its form, as `rouge-apps` takes one: two characters or
/// more, in small letters. Which kinds are the system's own is not judged here.
pub fn is_scheme(s: &str) -> bool {
    (2..=NAME_MAX).contains(&s.len())
        && s.starts_with(|c: char| c.is_ascii_lowercase())
        && s.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'+' | b'-' | b'.'))
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct SchemeParameters {
    scheme: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct SaveLinkParameters {
    scheme: String,
    id: String,
    source: String,
    installation: Option<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct NoParameters {}

#[derive(Debug, PartialEq, Eq)]
pub enum Call {
    Read { app: Option<String> },
    Save { app: String, origin: Origin, answers: Vec<Answer>, revision: Option<u64>, asked: Option<Asked> },
    Forget { app: String },
    ReadLink { scheme: String },
    SaveLink { scheme: String, chosen: Chosen },
    ForgetLink { scheme: String },
    ListLinks,
    /// Root's alone.
    Said { user: u32, app: String, word: String },
}

/// Why a message is not a call, as the error to send.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    NotAllowed,
    BadRequest,
    UnknownWord,
    AlreadyAsked,
    Changed,
    Full,
    Failed,
    /// Varlink's own.
    MethodNotFound,
}

impl Error {
    pub fn reply(self) -> String {
        let name = match self {
            Error::MethodNotFound => "org.varlink.service.MethodNotFound".to_string(),
            e => format!("{INTERFACE}.{e:?}"),
        };
        #[derive(Serialize)]
        struct Reply {
            error: String,
            parameters: Nothing,
        }
        text(&Reply { error: name, parameters: Nothing {} })
    }
}

/// An app's id as Flatpak allows it: at least two parts between dots, none
/// empty, of `[A-Za-z0-9_-]`, at most 255 bytes.
pub fn is_app_id(id: &str) -> bool {
    id.len() <= 255
        && id.split('.').count() >= 2
        && id.split('.').all(|p| !p.is_empty() && p.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_' || c == b'-'))
}

pub fn parse(message: &[u8]) -> Result<Call, Error> {
    let bad = |_| Error::BadRequest;
    let Object(envelope) = serde_json::from_slice::<Object<Envelope>>(message).map_err(bad)?;
    let parameters = envelope.parameters.map_or("{}", RawValue::get);
    let id = |app: String| if is_app_id(&app) { Ok(app) } else { Err(Error::BadRequest) };
    let kind = |scheme: String| if is_scheme(&scheme) { Ok(scheme) } else { Err(Error::BadRequest) };
    let scheme_of = |p: &str| serde_json::from_str::<Object<SchemeParameters>>(p).map_err(bad).and_then(|Object(p)| kind(p.scheme));
    match envelope.method.strip_prefix(INTERFACE).and_then(|m| m.strip_prefix('.')) {
        Some("Read") => {
            let Object(p) = serde_json::from_str::<Object<ReadParameters>>(parameters).map_err(bad)?;
            Ok(Call::Read { app: p.app.map(id).transpose()? })
        }
        Some("Save") => {
            let Object(p) = serde_json::from_str::<Object<SaveParameters>>(parameters).map_err(bad)?;
            let twice = (1..p.answers.len()).any(|i| p.answers[..i].iter().any(|a| a.word == p.answers[i].word));
            let is_blind = p.origin == Origin::Settings && p.revision.is_none();
            let asked = p.asked.map(|o| o.0);
            let is_about = asked.as_ref().map_or(!p.answers.is_empty(), |a| p.origin == Origin::First && a.is_one());
            if !is_about || p.answers.len() > WORDS_MAX || twice || is_blind || p.revision > Some(REVISION_MAX) {
                return Err(Error::BadRequest);
            }
            Ok(Call::Save { app: id(p.app)?, origin: p.origin, answers: p.answers, revision: p.revision, asked })
        }
        Some("Forget") => {
            let Object(p) = serde_json::from_str::<Object<ForgetParameters>>(parameters).map_err(bad)?;
            Ok(Call::Forget { app: id(p.app)? })
        }
        Some("ReadLink") => Ok(Call::ReadLink { scheme: scheme_of(parameters)? }),
        Some("SaveLink") => {
            let Object(p) = serde_json::from_str::<Object<SaveLinkParameters>>(parameters).map_err(bad)?;
            let chosen = Chosen { id: p.id, source: p.source, installation: p.installation };
            if !chosen.is_one() {
                return Err(Error::BadRequest);
            }
            Ok(Call::SaveLink { scheme: kind(p.scheme)?, chosen })
        }
        Some("ForgetLink") => Ok(Call::ForgetLink { scheme: scheme_of(parameters)? }),
        Some("ListLinks") => {
            serde_json::from_str::<Object<NoParameters>>(parameters).map_err(bad)?;
            Ok(Call::ListLinks)
        }
        Some("Said") => {
            let Object(p) = serde_json::from_str::<Object<SaidParameters>>(parameters).map_err(bad)?;
            Ok(Call::Said { user: p.user, app: id(p.app)?, word: p.word })
        }
        _ => Err(Error::MethodNotFound),
    }
}

#[derive(Serialize)]
struct Nothing {}

#[derive(Clone, Copy, Debug, Serialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum State {
    Yes,
    No,
    Unanswered,
}

#[derive(Debug, Serialize, PartialEq, Eq)]
pub struct Kept {
    pub word: String,
    pub state: State,
    pub may_ask: bool,
}

#[derive(Debug, Serialize, PartialEq, Eq)]
pub struct App {
    pub id: String,
    pub words: Vec<Kept>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub asked: Option<Asked>,
}

#[derive(Serialize)]
struct Parameters<T> {
    parameters: T,
}

fn text(v: &impl Serialize) -> String {
    serde_json::to_string(v).expect("strings and booleans")
}

pub fn read_reply(apps: Vec<App>, revision: u64) -> String {
    #[derive(Serialize)]
    struct Apps {
        apps: Vec<App>,
        revision: u64,
    }
    text(&Parameters { parameters: Apps { apps, revision } })
}

pub fn save_reply(app: App, revision: u64) -> String {
    #[derive(Serialize)]
    struct One {
        app: App,
        revision: u64,
    }
    text(&Parameters { parameters: One { app, revision } })
}

pub fn link_reply(link: Option<Link>) -> String {
    #[derive(Serialize)]
    struct One {
        #[serde(skip_serializing_if = "Option::is_none")]
        link: Option<Link>,
    }
    text(&Parameters { parameters: One { link } })
}

pub fn links_reply(links: Vec<Link>) -> String {
    #[derive(Serialize)]
    struct All {
        links: Vec<Link>,
    }
    text(&Parameters { parameters: All { links } })
}

pub fn said_reply(state: State) -> String {
    #[derive(Serialize)]
    struct Said {
        state: State,
    }
    text(&Parameters { parameters: Said { state } })
}

pub fn forget_reply() -> String {
    text(&Parameters { parameters: Nothing {} })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The interface without its comments, each run of spaces as one.
    fn interface() -> String {
        let file = include_str!("../com.rougeos.Answers.varlink");
        let code: Vec<&str> = file.lines().map(|l| l.split('#').next().unwrap()).flat_map(str::split_whitespace).collect();
        code.join(" ")
    }

    fn call(method: &str, parameters: &str) -> Result<Call, Error> {
        parse(format!(r#"{{"method":"com.rougeos.Answers.{method}","parameters":{parameters}}}"#).as_bytes())
    }

    /// The names here are the file's.
    #[test]
    fn the_interface_is_the_files() {
        let i = interface();
        for part in [
            "interface com.rougeos.Answers type",
            "type State (yes, no, unanswered)",
            "type Kept ( word: string, state: State, may_ask: bool )",
            "type Asked ( installation: string, commit: string )",
            "type App ( id: string, words: []Kept, asked: ?Asked )",
            "type Origin (first, alone, settings)",
            "type Answer ( word: string, yes: bool )",
            "method Read(app: ?string) -> (apps: []App, revision: int)",
            "method Save(app: string, origin: Origin, answers: []Answer, revision: ?int, asked: ?Asked) -> (app: App, revision: int)",
            "method Forget(app: string) -> ()",
            "type Link ( scheme: string, id: string, source: string, installation: ?string )",
            "method ReadLink(scheme: string) -> (link: ?Link)",
            "method SaveLink(scheme: string, id: string, source: string, installation: ?string) -> (link: Link)",
            "method ForgetLink(scheme: string) -> ()",
            "method ListLinks() -> (links: []Link)",
            "method Said(user: int, app: string, word: string) -> (state: State)",
        ] {
            assert!(i.contains(part), "{part}");
        }
        use Error::*;
        let ours = [NotAllowed, BadRequest, UnknownWord, AlreadyAsked, Changed, Full, Failed];
        let named: Vec<String> = ours.iter().map(|e| format!("error {e:?} ()")).collect();
        assert_eq!(&i[i.find("error ").unwrap()..], named.join(" "));
        assert_eq!((i.matches("type ").count(), i.matches("method ").count()), (7, 8));
        assert_eq!(said_reply(State::No), r#"{"parameters":{"state":"no"}}"#);
        assert_eq!(Full.reply(), r#"{"error":"com.rougeos.Answers.Full","parameters":{}}"#);
        assert_eq!(MethodNotFound.reply(), r#"{"error":"org.varlink.service.MethodNotFound","parameters":{}}"#);
        let app = |state| App { id: "a.b".into(), words: vec![Kept { word: "w".into(), state, may_ask: true }], asked: None };
        assert_eq!(
            read_reply(vec![app(State::Unanswered)], 3),
            r#"{"parameters":{"apps":[{"id":"a.b","words":[{"word":"w","state":"unanswered","may_ask":true}]}],"revision":3}}"#
        );
        assert_eq!(
            save_reply(app(State::Yes), REVISION_MAX),
            r#"{"parameters":{"app":{"id":"a.b","words":[{"word":"w","state":"yes","may_ask":true}]},"revision":9007199254740991}}"#
        );
        let asked = App { asked: Some(Asked { installation: "1f-2e".into(), commit: "ab".into() }), words: vec![], ..app(State::No) };
        assert_eq!(read_reply(vec![asked], 0), r#"{"parameters":{"apps":[{"id":"a.b","words":[],"asked":{"installation":"1f-2e","commit":"ab"}}],"revision":0}}"#);
        assert_eq!(forget_reply(), r#"{"parameters":{}}"#);
        let link = Link { scheme: "bank".into(), chosen: Chosen { id: "a.b".into(), source: "flathub".into(), installation: None } };
        assert_eq!(link_reply(None), r#"{"parameters":{}}"#);
        assert_eq!(link_reply(Some(link)), r#"{"parameters":{"link":{"scheme":"bank","id":"a.b","source":"flathub"}}}"#);
        assert_eq!(links_reply(vec![]), r#"{"parameters":{"links":[]}}"#);
    }

    #[test]
    fn calls() {
        assert_eq!(call("Read", "{}"), Ok(Call::Read { app: None }));
        assert_eq!(call("Read", r#"{"app":null}"#), Ok(Call::Read { app: None }));
        assert_eq!(parse(br#"{"method":"com.rougeos.Answers.Read"}"#), Ok(Call::Read { app: None }));
        assert_eq!(call("Read", r#"{"app":"a.b"}"#), Ok(Call::Read { app: Some("a.b".into()) }));
        assert_eq!(call("Forget", r#"{"app":"a.b"}"#), Ok(Call::Forget { app: "a.b".into() }));
        assert_eq!(call("Said", r#"{"user":1003,"app":"a.b","word":"w"}"#), Ok(Call::Said { user: 1003, app: "a.b".into(), word: "w".into() }));
        let answers = vec![Answer { word: "w".into(), yes: true }, Answer { word: "v".into(), yes: false }];
        assert_eq!(
            call("Save", r#"{"app":"a.b","origin":"alone","answers":[{"word":"w","yes":true},{"yes":false,"word":"v"}]}"#),
            Ok(Call::Save { app: "a.b".into(), origin: Origin::Alone, answers: answers.clone(), revision: None, asked: None })
        );
        assert_eq!(
            call("Save", r#"{"app":"a.b","origin":"settings","revision":0,"answers":[{"word":"w","yes":true},{"word":"v","yes":false}]}"#),
            Ok(Call::Save { app: "a.b".into(), origin: Origin::Settings, answers, revision: Some(0), asked: None })
        );
        for installation in ["1f-2e", "none", "ffffffffffffffff-ffffffffffffffff"] {
            let asked = Asked { installation: installation.into(), commit: "0f".repeat(32) };
            assert_eq!(
                call("Save", &format!(r#"{{"app":"a.b","origin":"first","answers":[],"asked":{{"installation":"{installation}","commit":"{}"}}}}"#, asked.commit)),
                Ok(Call::Save { app: "a.b".into(), origin: Origin::First, answers: vec![], revision: None, asked: Some(asked) })
            );
        }
    }

    #[test]
    fn calls_about_links() {
        assert_eq!(call("ReadLink", r#"{"scheme":"a-link"}"#), Ok(Call::ReadLink { scheme: "a-link".into() }));
        assert_eq!(call("ForgetLink", r#"{"scheme":"x2"}"#), Ok(Call::ForgetLink { scheme: "x2".into() }));
        assert_eq!(call("ListLinks", "{}"), Ok(Call::ListLinks));
        for (rest, installation) in [("", None), (r#","installation":null"#, None), (r#","installation":"1f-2e""#, Some("1f-2e".to_string()))] {
            let chosen = Chosen { id: "a.b".into(), source: "flathub".into(), installation };
            assert_eq!(
                call("SaveLink", &format!(r#"{{"scheme":"bank","id":"a.b","source":"flathub"{rest}}}"#)),
                Ok(Call::SaveLink { scheme: "bank".into(), chosen })
            );
        }
        let save = |scheme: &str, id: &str, source: &str, rest: &str| format!(r#"{{"scheme":"{scheme}","id":"{id}","source":"{source}"{rest}}}"#);
        for scheme in ["", "x", "Bank", "1x", "a_b", "a:", "a b", &"a".repeat(256)] {
            assert_eq!(call("SaveLink", &save(scheme, "a.b", "s", "")), Err(Error::BadRequest), "{scheme}");
            assert_eq!(call("ReadLink", &format!(r#"{{"scheme":"{scheme}"}}"#)), Err(Error::BadRequest), "{scheme}");
            assert_eq!(call("ForgetLink", &format!(r#"{{"scheme":"{scheme}"}}"#)), Err(Error::BadRequest), "{scheme}");
        }
        for p in [
            save("bank", "a", "s", ""),
            save("bank", "a.b", "", ""),
            save("bank", "a.b", "s\\n", ""),
            save("bank", "a.b", &"s".repeat(256), ""),
            save("bank", "a.b", "s", r#","installation":"1""#),
            save("bank", "a.b", "s", r#","yes":false"#),
            r#"{"scheme":"bank","id":"a.b"}"#.into(),
        ] {
            assert_eq!(call("SaveLink", &p), Err(Error::BadRequest), "{p}");
        }
        assert_eq!(call("ListLinks", r#"{"app":"a.b"}"#), Err(Error::BadRequest));
    }

    #[test]
    fn what_is_no_call() {
        for m in ["Watch", "read", "Read.", ""] {
            assert_eq!(call(m, "{}"), Err(Error::MethodNotFound), "{m}");
        }
        assert_eq!(parse(br#"{"method":"org.varlink.service.GetInfo"}"#), Err(Error::MethodNotFound));
        for m in ["", "[]", "null", "{}", r#"["com.rougeos.Answers.Read",{}]"#, r#"{"method":"com.rougeos.Answers.Read","more":true}"#] {
            assert_eq!(parse(m.as_bytes()), Err(Error::BadRequest), "{m}");
        }
        let long = "a".repeat(254);
        let save = |rest: &str| format!(r#"{{"app":"a.b","origin":"alone",{rest}}}"#);
        let word = |n: usize| (0..n).map(|i| format!(r#"{{"word":"{i}","yes":true}}"#)).collect::<Vec<_>>().join(",");
        assert!(call("Save", &save(&format!(r#""answers":[{}]"#, word(WORDS_MAX)))).is_ok());
        assert_eq!(call("Save", &save(&format!(r#""answers":[{}]"#, word(WORDS_MAX + 1)))), Err(Error::BadRequest));
        // The longest call: every word a folder's, with a name of four-byte
        // letters.
        let folders: Vec<String> = (0..WORDS_MAX).map(|i| format!(r#"{{"word":"folder:rw:xdg-download/{i:02}{}","yes":false}}"#, "\u{1f600}".repeat(49))).collect();
        let longest = format!(r#"{{"method":"com.rougeos.Answers.Save","parameters":{{"app":"a.{}","origin":"settings","revision":{REVISION_MAX},"answers":[{}]}}}}"#, &long[1..], folders.join(","));
        assert!(longest.len() <= CALL_MAX && parse(longest.as_bytes()).is_ok(), "{}", longest.len());
        let first = |installation: &str, digits: usize| format!(r#"{{"asked":{{"installation":"{installation}","commit":"{}"}},"app":"a.b","origin":"first","answers":[]}}"#, "0".repeat(digits));
        assert!(call("Save", &first("1-2", 64)).is_ok());
        for (m, p) in [
            ("Read", "[]".to_string()),
            ("Read", r#"["a.b"]"#.into()),
            ("Read", r#"{"app":"a.b","person":"bob"}"#.into()),
            ("Read", r#"{"app":"a.b","app":"a.c"}"#.into()),
            ("Forget", "{}".into()),
            ("Said", r#"{"app":"a.b","word":"w"}"#.into()),
            ("Said", r#"{"user":-1,"app":"a.b","word":"w"}"#.into()),
            ("Said", r#"{"user":1003,"app":"a","word":"w"}"#.into()),
            ("Forget", r#"{"app":"a"}"#.into()),
            ("Forget", r#"{"app":"../a.b"}"#.into()),
            ("Forget", r#"{"app":".a.b"}"#.into()),
            ("Forget", format!(r#"{{"app":"a.{long}"}}"#)),
            ("Save", save(r#""answers":[]"#)),
            ("Save", save(&format!(r#""answers":[{}]"#, word(WORDS_MAX + 1)))),
            ("Save", save(r#""answers":[{"word":"w","yes":true},{"word":"w","yes":false}]"#)),
            ("Save", save(r#""answers":[["w",true]]"#)),
            ("Save", save(r#""answers":[{"word":"w","yes":"true"}]"#)),
            ("Save", save(r#""answers":[{"word":"w"}]"#)),
            ("Save", save(r#""answers":[{"word":"w","yes":true}],"revision":-1"#)),
            ("Save", save(r#""answers":[{"word":"w","yes":true}],"revision":9007199254740992"#)),
            ("Save", save(r#""answers":[{"word":"w","yes":true}],"revision":1.5"#)),
            ("Save", save(r#""answers":[{"word":"w","yes":true}]"#).replace("alone", "settings")),
            ("Save", save(r#""revision":null,"answers":[{"word":"w","yes":true}]"#).replace("alone", "settings")),
            ("Save", save(&format!(r#""answers":[],"asked":{{"installation":"1-2","commit":"{}"}}"#, "0".repeat(64)))),
            ("Save", first("1-2", 63)),
            ("Save", first("1-2", 64).replace("0\"", "G\"")),
            ("Save", first("1", 64)),
            ("Save", first("1-", 64)),
            ("Save", first("1-2-3", 64)),
            ("Save", first("1-00000000000000000", 64)),
            ("Save", first("../1-2", 64)),
            ("Save", first("1-2", 64).replace("},", r#","more":1},"#)),
            ("Save", r#"{"app":"a.b","origin":"first","answers":[],"asked":["1-2","00"]}"#.into()),
            ("Save", r#"{"app":"a.b","origin":"first","answers":[],"asked":null}"#.into()),
            ("Save", r#"{"app":"a.b","origin":"system","answers":[{"word":"w","yes":true}]}"#.into()),
            ("Save", r#"{"app":"a.b","answers":[{"word":"w","yes":true}]}"#.into()),
        ] {
            assert_eq!(call(m, &p), Err(Error::BadRequest), "{m} {p}");
        }
    }
}
