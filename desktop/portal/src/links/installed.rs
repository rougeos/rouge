//! What is asked of rouge-apps (os/docs/apps-service.md): `Links`, which installed apps declare a kind
//! of link, and `List`, whether an app's copy is the system's. The service bounds what it says of each
//! app, so that no one app can spoil an answer for the others; here the answer as a whole is bounded.
use std::path::Path;

use serde::Deserialize;
use serde::de::DeserializeOwned;
use tokio::net::UnixStream;

use rouge_portal::{app::is_app_id, wire};

use super::app::Installed;

/// The longest answer that is read: the service's own most. And the longest install id.
const LONGEST: usize = 1024 * 1024;
const MAX_INSTALLATION: usize = 255;
/// The most apps that an answer names (os/docs/apps-service.md).
const MAX_APPS: usize = 50;

/// One call to the service at `socket`; None where it answers with an error or not as it should. The
/// caller sets the time.
async fn call<T: DeserializeOwned>(socket: &Path, message: &str) -> Option<T> {
    said(&exchange(socket, message).await?)
}

/// One call and its answer, as it came.
pub async fn exchange(socket: &Path, message: &str) -> Option<Vec<u8>> {
    let stream = UnixStream::connect(socket).await.ok()?;
    wire::write(&stream, message.as_bytes()).await.ok()?;
    wire::read(&stream, LONGEST).await.ok()
}

fn said<T: DeserializeOwned>(answer: &[u8]) -> Option<T> {
    #[derive(Deserialize)]
    struct Answer<T> {
        error: Option<String>,
        parameters: Option<T>,
    }
    let Answer { error: None, parameters } = serde_json::from_slice::<Answer<T>>(answer).ok()? else { return None };
    parameters
}

/// `scheme` has been looked at (`app::scheme`): it has no character that JSON writes another way.
pub async fn links(socket: &Path, scheme: &str) -> Option<Vec<Installed>> {
    named(call(socket, &format!(r#"{{"method":"com.rougeos.Apps.Links","parameters":{{"scheme":"{scheme}"}}}}"#)).await?, scheme)
}

/// Whether the copy of `app` that runs is the one that comes with the system.
pub async fn is_of_image(socket: &Path, app: &str) -> bool {
    #[derive(Deserialize)]
    struct List {
        apps: Vec<Copy>,
    }
    #[derive(Deserialize)]
    struct Copy {
        id: String,
        place: String,
    }
    let list: Option<List> = call(socket, r#"{"method":"com.rougeos.Apps.List","parameters":{}}"#).await;
    list.is_some_and(|list| list.apps.iter().any(|copy| copy.id == app && copy.place == "image"))
}

#[derive(Deserialize)]
struct Links {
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

/// Every app is kept, also one of which something does not fit: it is named to the person and cannot
/// be chosen. An answer whose apps cannot be told apart is none.
fn named(said: Links, scheme: &str) -> Option<Vec<Installed>> {
    if said.scheme != scheme || said.kind != "app" || said.apps.len() > MAX_APPS {
        return None;
    }
    let mut apps: Vec<Installed> = Vec::new();
    for app in said.apps {
        if !is_app_id(&app.id) || apps.iter().any(|other| other.id == app.id) {
            return None;
        }
        // An entry is named for its app: any other is not looked at.
        let is_own = |entry: &String| entry.strip_prefix(&app.id).is_some_and(|rest| rest.is_empty() || rest.starts_with('.')) && !entry.contains('/') && !entry.chars().any(char::is_control);
        let entries = app.entries.into_iter().filter(is_own).collect();
        let is_word = |word: &String| !word.is_empty() && word.len() <= MAX_INSTALLATION && !word.chars().any(char::is_control);
        // (Of a place that is not known, nothing says which install it is. The system's copy has none: a
        // record that names one as well says two things, and is taken for neither.)
        let is_of_image = app.place == "image" && app.installation.is_none();
        let installation = app.installation.filter(|word| app.place == "account" && is_word(word));
        apps.push(Installed { id: app.id, name: app.name, source: app.source, installation, is_of_image, entries });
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

    fn read(answer: &str) -> Option<Vec<Installed>> {
        named(said(answer.as_bytes())?, "example")
    }

    #[test]
    fn an_answer_that_is_none_hands_over_nothing() {
        let apps = read(&answer("app", &[APP])).expect("apps");
        assert_eq!(apps.len(), 1);
        assert_eq!((apps[0].installation.as_deref(), apps[0].is_of_image), (Some("1f-2"), false));
        for (what, bad) in [
            ("the system's own, whatever is named", answer("system", &[APP])),
            ("a new word", answer("web", &[APP])),
            ("an error beside an answer", answer("app", &[APP]).replacen('{', r#"{"error":"com.rougeos.Apps.Failed","#, 1)),
            ("another kind", answer("app", &[APP]).replace(r#""scheme":"example""#, r#""scheme":"other""#)),
            ("no app's id", answer("app", &[&APP.replace("org.example.Chat", "Chat")])),
            ("an app twice", answer("app", &[APP, APP])),
            ("no list", r#"{"parameters":{"scheme":"example","kind":"app"}}"#.to_owned()),
            ("nothing", "{}".to_owned()),
            ("no JSON", "yes".to_owned()),
        ] {
            assert_eq!(read(&bad), None, "{what}");
        }
    }

    #[test]
    fn an_app_with_something_that_does_not_fit_stays_named_beside_the_others() {
        let other = APP.replace("org.example.Chat", "org.example.Other");
        let odd = |from: &str, to: &str| {
            let apps = read(&answer("app", &[APP, &other.replace(from, to)])).expect(to);
            assert_eq!(apps.len(), 2, "{to}");
            assert_eq!(apps[0].entries, ["org.example.Chat"]);
            apps[1].clone()
        };
        for entry in [r#"["org.example.Bank"]"#, r#"["org.example.Otherwise"]"#, r#"["org.example.Other./x"]"#, r#"["org.example.Other.\n"]"#] {
            assert_eq!(odd(r#"["org.example.Other"]"#, entry).entries, [""; 0], "{entry}");
        }
        assert_eq!(odd("account", "usb").installation, None);
        assert_eq!(odd("1f-2", "").installation, None);
        assert_eq!(odd("flathub", "").source, "");
        let two_things = odd("account", "image");
        assert_eq!((two_things.is_of_image, two_things.installation), (false, None));
        let image = odd(r#""place":"account","installation":"1f-2""#, r#""place":"image","installation_missing":"not-recorded""#);
        assert_eq!((image.is_of_image, image.installation), (true, None));
        let many: Vec<String> = (0..50).map(|n| APP.replace("org.example.Chat", &format!("org.example.A{n}"))).collect();
        assert_eq!(read(&answer("app", &many.iter().map(String::as_str).collect::<Vec<_>>())).map(|apps| apps.len()), Some(50));
        let more: Vec<String> = (0..51).map(|n| APP.replace("org.example.Chat", &format!("org.example.A{n}"))).collect();
        assert_eq!(read(&answer("app", &more.iter().map(String::as_str).collect::<Vec<_>>())), None, "more than the service names");
        // An app with no name of its own: the service says why there is none.
        let unnamed = APP.replace(r#""name":"Chat""#, r#""name_missing":"not-given""#);
        assert_eq!(read(&answer("app", &[&unnamed])).expect("apps")[0].name, None);
    }
}
