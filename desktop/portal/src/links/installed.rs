//! rouge-apps' `Links`: which installed apps declare a kind of link (os/docs/apps-service.md). The
//! answer is taken whole or not at all: whatever does not fit hands over nothing.
use std::path::Path;

use serde::Deserialize;
use tokio::net::UnixStream;

use rouge_portal::{app::is_app_id, wire};

use super::app::Installed;

/// The longest answer that is read, the most apps and entries in it, and the longest of its words.
const LONGEST: usize = 256 * 1024;
const MAX_APPS: usize = 32;
const MAX_ENTRIES: usize = 64;
const MAX_WORD: usize = 255;

/// Asks the service at `socket`; `scheme` has been looked at (`app::scheme`). The caller sets the time.
pub async fn ask(socket: &Path, scheme: &str) -> Option<Vec<Installed>> {
    let stream = UnixStream::connect(socket).await.ok()?;
    // A kind of link has no character that JSON writes another way.
    wire::write(&stream, format!(r#"{{"method":"com.rougeos.Apps.Links","parameters":{{"scheme":"{scheme}"}}}}"#).as_bytes()).await.ok()?;
    read(&wire::read(&stream, LONGEST).await.ok()?, scheme)
}

#[derive(Deserialize)]
struct Answer {
    error: Option<String>,
    parameters: Option<Parameters>,
}

#[derive(Deserialize)]
struct Parameters {
    scheme: String,
    kind: String,
    apps: Vec<App>,
}

#[derive(Deserialize)]
struct App {
    id: String,
    name: Option<String>,
    source: String,
    place: String,
    installation: Option<String>,
    entries: Vec<String>,
}

fn read(answer: &[u8], scheme: &str) -> Option<Vec<Installed>> {
    let Answer { error: None, parameters: Some(said) } = serde_json::from_slice(answer).ok()? else { return None };
    if said.scheme != scheme || said.kind != "app" || said.apps.len() > MAX_APPS {
        return None;
    }
    let is_word = |word: &str| !word.is_empty() && word.len() <= MAX_WORD && !word.chars().any(char::is_control);
    let mut apps: Vec<Installed> = Vec::new();
    for app in said.apps {
        // An entry is named for its app.
        let is_own = |entry: &String| entry.strip_prefix(&app.id).is_some_and(|rest| rest.is_empty() || rest.starts_with('.')) && is_word(entry) && !entry.contains('/');
        let is_fit = is_app_id(&app.id)
            && apps.iter().all(|other| other.id != app.id)
            && is_word(&app.source)
            && matches!(app.place.as_str(), "account" | "image")
            && app.installation.as_deref().is_none_or(is_word)
            && app.entries.len() <= MAX_ENTRIES
            && app.entries.iter().all(is_own);
        if !is_fit {
            return None;
        }
        let is_of_image = app.place == "image";
        apps.push(Installed { id: app.id, name: app.name, source: app.source, installation: app.installation, is_of_image, entries: app.entries });
    }
    Some(apps)
}

#[cfg(test)]
mod tests {
    use super::*;

    const APP: &str = r#"{"id":"org.example.Chat","name":"Chat","source":"flathub","place":"account","installation":"1f-2","entries":["org.example.Chat"]}"#;

    fn answer(kind: &str, apps: &[&str]) -> String {
        format!(r#"{{"parameters":{{"scheme":"example","kind":"{kind}","apps":[{}]}}}}"#, apps.join(","))
    }

    #[test]
    fn the_answer_is_taken_whole_or_not_at_all() {
        let apps = read(answer("app", &[APP]).as_bytes(), "example").expect("apps");
        assert_eq!(apps.len(), 1);
        assert_eq!((apps[0].installation.as_deref(), apps[0].is_of_image), (Some("1f-2"), false));
        let other = APP.replace("org.example.Chat", "org.example.Other");
        assert_eq!(read(answer("app", &[APP, &other]).as_bytes(), "example").map(|apps| apps.len()), Some(2));
        let many: Vec<String> = (0..33).map(|n| APP.replace("org.example.Chat", &format!("org.example.A{n}"))).collect();
        let many: Vec<&str> = many.iter().map(String::as_str).collect();
        for (what, bad) in [
            ("the system's own, whatever is named", answer("system", &[APP])),
            ("a new word", answer("web", &[APP])),
            ("an error", answer("app", &[APP]).replacen('{', r#"{"error":"com.rougeos.Apps.Failed","#, 1)),
            ("another kind", answer("app", &[APP]).replace(r#""scheme":"example""#, r#""scheme":"other""#)),
            ("another's entry", answer("app", &[&APP.replace(r#"["org.example.Chat"]"#, r#"["org.example.Bank"]"#)])),
            ("a longer name's entry", answer("app", &[&APP.replace(r#"["org.example.Chat"]"#, r#"["org.example.Chatter"]"#)])),
            ("a path", answer("app", &[&APP.replace(r#"["org.example.Chat"]"#, r#"["org.example.Chat./x"]"#)])),
            ("no app's id", answer("app", &[&APP.replace("org.example.Chat", "Chat")])),
            ("an app twice", answer("app", &[APP, APP])),
            ("an unknown place", answer("app", &[&APP.replace("account", "usb")])),
            ("no source", answer("app", &[&APP.replace("flathub", "")])),
            ("too many apps", answer("app", &many)),
            ("no list", r#"{"parameters":{"scheme":"example","kind":"app"}}"#.to_owned()),
            ("nothing", "{}".to_owned()),
            ("no JSON", "yes".to_owned()),
        ] {
            assert_eq!(read(bad.as_bytes(), "example"), None, "{what}");
        }
    }
}
