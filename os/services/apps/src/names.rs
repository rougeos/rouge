//! Asks rouge-apps-names, and takes its answer for what it is: a stranger's
//! text.

use crate::wire::{Maker, Or};
use std::io::Read;
use std::os::unix::fs::OpenOptionsExt;
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::time::Duration;

const TIME: Duration = Duration::from_secs(20);
const ANSWER_MAX: u64 = 64 << 10;
/// The longest name given on, in characters.
const NAME_MAX: usize = 200;

#[derive(serde::Deserialize)]
pub struct Said {
    bundle: String,
    name: Option<String>,
    developer: Option<String>,
    version: Option<String>,
    confirmed: Option<Confirmed>,
}

/// That the source checked who publishes the app, and by what.
#[derive(Debug, Default, PartialEq, Eq, serde::Deserialize)]
struct Confirmed {
    website: Option<String>,
    provider: Option<String>,
    login: Option<String>,
}

impl Confirmed {
    /// The website or the account they were confirmed by, as an address. Only
    /// of letters that cannot be taken for others.
    fn address(&self) -> Option<String> {
        let account = |login: &String| {
            let host = match self.provider.as_deref()? {
                "github" => "github.com",
                "gitlab" => "gitlab.com",
                "gnome" => "gitlab.gnome.org",
                "kde" => "invent.kde.org",
                _ => return None,
            };
            Some(format!("{host}/{login}"))
        };
        let address = self.website.clone().or_else(|| account(self.login.as_ref()?))?;
        let is_plain = |c: char| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_' | '/');
        (address.len() <= 100 && address.chars().all(is_plain)).then_some(address)
    }
}

/// What a catalogue says of an app, or why it does not.
#[derive(Debug, PartialEq, Eq)]
pub struct Names {
    pub name: Or<String>,
    pub developer: Or<String>,
    pub version: Or<String>,
}

impl Names {
    pub fn none(why: &'static str) -> Names {
        Names { name: Err(why), developer: Err(why), version: Err(why) }
    }
}

/// A stranger's text as one short line, or None when there is nothing to see
/// in it. What turns the text around it, or is not seen at all, is taken out;
/// what Persian, emoji and mixed directions need stays.
pub fn clean(text: &str) -> Option<String> {
    clean_to(text, NAME_MAX)
}

/// The same, cut to `most` characters: what is to be seen is looked for in
/// what stays.
pub fn clean_to(text: &str, most: usize) -> Option<String> {
    let is_out = |c: &char| {
        matches!(c, '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}' | '\u{200b}' | '\u{2060}' | '\u{feff}')
            || matches!(c, '\u{ad}' | '\u{34f}' | '\u{61c}' | '\u{2061}'..='\u{2064}' | '\u{206a}'..='\u{206f}' | '\u{e0000}'..='\u{e007f}')
    };
    let text: String = text.chars().filter(|c| !is_out(c)).collect();
    let words: Vec<&str> = text.split(|c: char| c.is_whitespace() || c.is_control()).filter(|w| !w.is_empty()).collect();
    let line: String = words.join(" ").chars().take(most).collect();
    let line = line.trim_end().to_string();
    line.contains(|c| !matches!(c, ' ' | '\u{200c}'..='\u{200f}')).then_some(line)
}

/// What a catalogue says of an app: each build it lists, or why nothing.
pub struct Listed(Or<Vec<Said>>);

impl Listed {
    pub fn none(why: &'static str) -> Listed {
        Listed(Err(why))
    }

    /// Of this build, `app/ID/ARCH/BRANCH`.
    pub fn of(self, build: &str) -> Names {
        let mut listed = match self.0 {
            Ok(listed) => listed,
            Err(why) => return Names::none(why),
        };
        let Some(at) = listed.iter().position(|s| s.bundle == build) else { return Names::none("not-listed") };
        let said = listed.swap_remove(at);
        let given = |text: Option<String>, why| text.as_deref().and_then(clean).ok_or(why);
        Names { name: given(said.name, "not-listed"), developer: given(said.developer, "not-listed"), version: given(said.version, "not-given") }
    }

    /// Whether the list has the source's mark that the app's maker verified it,
    /// for this build; None when the list was not read or does not name it.
    pub fn has_mark(&self, build: &str) -> Option<bool> {
        self.0.as_ref().ok()?.iter().find(|s| s.bundle == build).map(|s| s.confirmed.is_some())
    }

    /// The name of this build, and whether the source confirmed who publishes
    /// it, with their address if it said one.
    pub fn maker(self, build: &str) -> (Option<String>, Maker, Option<String>) {
        let said = self.0.ok().and_then(|all| all.into_iter().find(|s| s.bundle == build));
        let Some(said) = said else { return (None, Maker::NotConfirmed, None) };
        let maker = if said.confirmed.is_some() { Maker::Confirmed } else { Maker::NotConfirmed };
        (said.name.as_deref().and_then(clean), maker, said.confirmed.and_then(|c| c.address()))
    }
}

/// An app's names, developers and versions from a catalogue's folder.
pub fn ask(helper: &Path, catalogue: &Path, id: &str) -> Listed {
    let file = std::fs::OpenOptions::new().read(true).custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK).open(catalogue.join("appstream.xml.gz"));
    let Ok(file) = file else { return Listed::none("no-catalogue") };
    let said = run(helper, ("ID", id), file, ANSWER_MAX, TIME).map_err(|e| e.to_string());
    let said = said.and_then(|answer| serde_json::from_slice(&answer).map_err(|_| "no answer".into()));
    Listed(said.map_err(|e| {
        rouge_peer::log!("rouge-apps: the catalogue could not be read for {id}: {e}");
        "not-listed"
    }))
}

/// Why the helper gave no answer.
#[derive(Debug)]
pub enum NoAnswer {
    /// It could not be started: nothing is known of the input.
    NotStarted(std::io::Error),
    /// It ran and did not end well: by itself, by a limit or by the time.
    Failed(String),
}

impl std::fmt::Display for NoAnswer {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self {
            NoAnswer::NotStarted(e) => write!(f, "its reader could not be started: {e}"),
            NoAnswer::Failed(how) => write!(f, "its reader failed: {how}"),
        }
    }
}

/// What the helper writes of `input`, at most `most` bytes: started with
/// nothing but `what` in its environment, and ended after `time`.
pub fn run(helper: &Path, what: (&str, &str), input: std::fs::File, most: u64, time: Duration) -> Result<Vec<u8>, NoAnswer> {
    let mut child = Command::new(helper).env_clear().env(what.0, what.1).stdin(input).stdout(Stdio::piped()).stderr(Stdio::null()).spawn().map_err(NoAnswer::NotStarted)?;
    let out = child.stdout.take();
    let (read, over) = mpsc::channel::<()>();
    let mut answer = Vec::new();
    let (result, ended) = std::thread::scope(|s| {
        let ended = s.spawn(move || {
            // Ended by the end of its answer or by the time; either way it
            // has nothing more to do.
            let _ = over.recv_timeout(time);
            let _ = child.kill();
            child.wait()
        });
        let result = out.ok_or("no output".to_string()).and_then(|o| o.take(most).read_to_end(&mut answer).map_err(|e| e.to_string()));
        drop(read);
        (result, ended.join())
    });
    result.map_err(NoAnswer::Failed)?;
    match ended {
        Ok(Ok(status)) if status.success() => Ok(answer),
        Ok(Ok(status)) => Err(NoAnswer::Failed(status.to_string())),
        _ => Err(NoAnswer::Failed("how it ended is not known".into())),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_listing_is_the_builds_own() {
        let said = |bundle: &str, name: &str| Said { bundle: bundle.into(), name: Some(name.into()), developer: None, version: None, confirmed: None };
        let two = || Listed(Ok(vec![said("app/a.b.C/x/beta", "Next"), said("app/a.b.C/y/stable", "Other machine"), said("app/a.b.C/x/stable", "Now")]));
        assert_eq!((two().of("app/a.b.C/x/stable").name, two().of("app/a.b.C/x/beta").name), (Ok("Now".into()), Ok("Next".into())));
        assert_eq!(two().of("app/a.b.C/x/old"), Names::none("not-listed"));
        assert_eq!(two().of("app/a.b.C/x/stable"), Names { name: Ok("Now".into()), developer: Err("not-listed"), version: Err("not-given") });
        assert_eq!((Listed(Ok(vec![])).of("app/a.b.C/x/stable"), Listed::none("no-catalogue").of("app/a.b.C/x/stable")), (Names::none("not-listed"), Names::none("no-catalogue")));
    }

    #[test]
    fn who_an_app_is_from() {
        let of = |confirmed: &str| {
            let line = format!(r#"[{{"bundle":"app/a.b.C/x/stable","name":" The\nApp ","developer":null,"version":null,"confirmed":{confirmed}}}]"#);
            Listed(Ok(serde_json::from_str(&line).unwrap())).maker("app/a.b.C/x/stable")
        };
        let app = |maker, address: Option<&str>| (Some("The App".to_string()), maker, address.map(String::from));
        assert_eq!(of("null"), app(Maker::NotConfirmed, None));
        for (said, address) in [
            (r#"{"website":"jan.ai"}"#, Some("jan.ai")),
            (r#"{"provider":"github","login":"some-one"}"#, Some("github.com/some-one")),
            (r#"{"provider":"kde","login":"teams/flathub"}"#, Some("invent.kde.org/teams/flathub")),
            (r#"{"provider":"gnome","login":"World/design"}"#, Some("gitlab.gnome.org/World/design")),
            (r#"{"provider":"gitlab","login":"x_1"}"#, Some("gitlab.com/x_1")),
            // Confirmed, and what by is not said, not known or not plain.
            ("{}", None),
            (r#"{"provider":"another","login":"x"}"#, None),
            (r#"{"provider":"github"}"#, None),
            ("{\"website\":\"j\u{0430}n.ai\"}", None),
            (r#"{"website":"jan.ai other"}"#, None),
        ] {
            assert_eq!(of(said), app(Maker::Confirmed, address), "{said}");
        }
        assert_eq!(of(&format!(r#"{{"website":"{}"}}"#, "a".repeat(101))), app(Maker::Confirmed, None));
        for none in [Listed::none("no-catalogue"), Listed(Ok(vec![]))] {
            assert_eq!(none.maker("app/a.b.C/x/stable"), (None, Maker::NotConfirmed, None));
        }
    }

    #[test]
    fn a_strangers_text_is_one_short_line() {
        assert_eq!(clean("  Maps \n\t of\u{1b}[31m  X\u{0}").as_deref(), Some("Maps of [31m X"));
        assert_eq!(clean(" \n "), None);
        assert_eq!(clean(&"é".repeat(500)).unwrap().chars().count(), NAME_MAX);
        // Nothing turns the text around, and nothing hides in it.
        assert_eq!(clean("a\u{202a}\u{202b}\u{202c}\u{202d}\u{202e}b\u{2066}\u{2067}\u{2068}\u{2069}c\u{200b}\u{2060}\u{feff}d").as_deref(), Some("abcd"));
        for kept in ["می\u{200c}خواهم", "👩\u{200d}🚀", "\u{200f}א\u{200e} b"] {
            assert_eq!(clean(kept).as_deref(), Some(kept));
        }
        assert_eq!(clean("\u{200c}\u{200d} \u{200e}\u{200f}\u{202e}"), None);
        assert_eq!(clean(&("\u{200d}".repeat(NAME_MAX) + "x")), None);
        assert_eq!(clean("a\u{ad}\u{34f}\u{61c}\u{2061}\u{2064}\u{206a}\u{206f}\u{e0000}\u{e0041}\u{e007f}b").as_deref(), Some("ab"));
        // What is to be seen is looked for in what stays after the cut.
        assert_eq!(clean_to(&("\u{200f}".repeat(120) + "x"), 120), None);
        assert_eq!(clean_to("ab cd", 3).as_deref(), Some("ab"));
    }
}
