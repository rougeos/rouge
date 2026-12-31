//! What the person said an app may do, asked of `rouge-answers` (os/services/answers/README.md).
//!
//! Only a "yes" that is about this app, and said once, is a yes. Everything else shows nothing.
use std::io::ErrorKind;
use std::path::PathBuf;
use std::time::Duration;

use serde::Deserialize;
use tokio::net::UnixStream;
use tokio::time::{sleep, timeout};

use crate::rules::Answer;
use rouge_portal::wire;

/// Where the service listens.
pub const SERVICE: &str = "/run/rouge-answers/answers";
/// The service's own word for what this program shows.
const WORD: &str = "notifications";
/// For the answer, with every try.
const PATIENCE: Duration = Duration::from_secs(5);
/// A connection that ends without an answer is none, and is made again after this.
const PAUSE: Duration = Duration::from_millis(250);
/// The answer about one app is some hundred bytes.
const LONGEST: usize = 64 * 1024;

pub async fn ask(service: PathBuf, app: String) -> Answer {
    let answer = async {
        loop {
            match once(&service, &app).await {
                Ok(answer) => return read(&answer, &app),
                // One that is too long.
                Err(error) if error.kind() == ErrorKind::InvalidData => return Answer::Unknown,
                Err(_) => sleep(PAUSE).await,
            }
        }
    };
    timeout(PATIENCE, answer).await.unwrap_or(Answer::Unknown)
}

async fn once(service: &PathBuf, app: &str) -> std::io::Result<Vec<u8>> {
    let stream = UnixStream::connect(service).await?;
    // An app's id has no character that JSON writes another way (`is_app_id`).
    wire::write(&stream, format!(r#"{{"method":"com.rougeos.Answers.Read","parameters":{{"app":"{app}"}}}}"#).as_bytes()).await?;
    wire::read(&stream, LONGEST).await
}

#[derive(Deserialize)]
struct Reply {
    error: Option<String>,
    parameters: Option<Parameters>,
}

#[derive(Deserialize)]
struct Parameters {
    #[serde(default)]
    apps: Vec<App>,
}

#[derive(Deserialize)]
struct App {
    id: String,
    words: Vec<Word>,
}

#[derive(Deserialize)]
struct Word {
    word: String,
    state: String,
}

fn read(answer: &[u8], app: &str) -> Answer {
    let Ok(Reply { error: None, parameters: Some(Parameters { apps }) }) = serde_json::from_slice(answer) else { return Answer::Unknown };
    let [about] = apps.as_slice() else { return Answer::Unknown };
    let said: Vec<&str> = about.words.iter().filter(|word| word.word == WORD).map(|word| word.state.as_str()).collect();
    match said.as_slice() {
        _ if about.id != app => Answer::Unknown,
        ["yes"] => Answer::Yes,
        // Nobody is asked yet, so a person who was never asked has not said yes (docs/notifications.md,
        // section 4).
        ["no" | "unanswered"] => Answer::No,
        _ => Answer::Unknown,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_plain_yes_is_one() {
        let word = |word: &str, state: &str| format!(r#"{{"word":"{word}","state":"{state}","may_ask":true}}"#);
        let reply = |id: &str, words: &[String]| format!(r#"{{"parameters":{{"apps":[{{"id":"{id}","words":[{}]}}],"revision":3}}}}"#, words.join(","));
        let yes = || word("notifications", "yes");
        for (answer, expected) in [
            (reply("a.b", &[yes()]), Answer::Yes),
            (reply("a.b", &[word("camera", "no"), yes()]), Answer::Yes),
            (reply("a.b", &[word("notifications", "no")]), Answer::No),
            (reply("a.b", &[word("notifications", "unanswered")]), Answer::No),
            (reply("a.b", &[word("notifications", "perhaps")]), Answer::Unknown),
            (reply("a.b", &[word("camera", "yes")]), Answer::Unknown),
            (reply("a.b", &[]), Answer::Unknown),
            (reply("a.b", &[yes(), word("notifications", "no")]), Answer::Unknown),
            (reply("a.b", &[yes(), yes()]), Answer::Unknown),
            (reply("a.c", &[yes()]), Answer::Unknown),
            (r#"{"parameters":{"apps":[],"revision":3}}"#.into(), Answer::Unknown),
            (reply("a.b", &[yes()]).replace("}]}", r#"}]},{"id":"a.b","words":[]}"#), Answer::Unknown),
            (r#"{"error":"com.rougeos.Answers.Failed","parameters":{}}"#.into(), Answer::Unknown),
            (reply("a.b", &[yes()]).replacen('{', r#"{"error":"com.rougeos.Answers.Failed","#, 1), Answer::Unknown),
            (r#"{"parameters":{}}"#.into(), Answer::Unknown),
            ("{}".into(), Answer::Unknown),
            ("yes".into(), Answer::Unknown),
            (String::new(), Answer::Unknown),
        ] {
            assert_eq!(read(answer.as_bytes(), "a.b"), expected, "{answer}");
        }
    }
}
