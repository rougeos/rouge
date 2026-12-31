//! The store of kept choices: `ReadLink` and `SaveLink` of rouge-answers, which no app can write to
//! (os/services/answers/com.rougeos.Answers.varlink). The caller sets the time.
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use serde::Deserialize;
use serde_json::json;

use super::app::{Kept, Store, Unanswered};
use super::installed::exchange;

const SOCKET: &str = "/run/rouge-answers/answers";
/// The store is full: the person has chosen all the same.
const FULL: &str = "com.rougeos.Answers.Full";

/// One for the program: its copies remember together.
#[derive(Clone)]
pub struct Answers {
    socket: PathBuf,
    /// The last keeping found the store full.
    is_full: Arc<AtomicBool>,
}

impl Default for Answers {
    fn default() -> Self {
        Self { socket: socket(), is_full: Arc::default() }
    }
}

#[cfg(not(feature = "any-caller"))]
fn socket() -> PathBuf {
    PathBuf::from(SOCKET)
}

/// The checks' build has a stand-in's place where one is named.
#[cfg(feature = "any-caller")]
fn socket() -> PathBuf {
    std::env::var_os("ROUGE_PORTAL_TEST_ANSWERS").map_or_else(|| PathBuf::from(SOCKET), PathBuf::from)
}

#[derive(Deserialize)]
struct Said {
    error: Option<String>,
    parameters: Option<Parameters>,
}

#[derive(Deserialize)]
struct Parameters {
    link: Option<Link>,
}

#[derive(Deserialize)]
struct Link {
    scheme: String,
    id: String,
    source: String,
    installation: Option<String>,
}

impl Answers {
    async fn call(&self, method: &str, parameters: serde_json::Value) -> Result<Said, Unanswered> {
        let message = json!({ "method": format!("com.rougeos.Answers.{method}"), "parameters": parameters }).to_string();
        let answer = exchange(&self.socket, &message).await.ok_or(Unanswered)?;
        serde_json::from_slice(&answer).map_err(|_| Unanswered)
    }
}

/// The choice an answer has for `scheme`: none where it says that nothing was chosen.
fn chosen(said: Said, scheme: &str) -> Result<Option<Kept>, Unanswered> {
    let Said { error: None, parameters: Some(parameters) } = said else { return Err(Unanswered) };
    match parameters.link {
        Some(link) if link.scheme != scheme => Err(Unanswered),
        link => Ok(link.map(|link| Kept { id: link.id, source: link.source, installation: link.installation })),
    }
}

impl Store for Answers {
    async fn kept(&self, scheme: &str) -> Result<Option<Kept>, Unanswered> {
        chosen(self.call("ReadLink", json!({ "scheme": scheme })).await?, scheme)
    }

    async fn keep(&self, scheme: &str, choice: &Kept) -> Result<(), Unanswered> {
        let mut parameters = json!({ "scheme": scheme, "id": choice.id, "source": choice.source });
        if let (Some(installation), Some(fields)) = (&choice.installation, parameters.as_object_mut()) {
            fields.insert("installation".to_owned(), json!(installation));
        }
        let said = self.call("SaveLink", parameters).await?;
        if said.error.as_deref() == Some(FULL) {
            self.is_full.store(true, Ordering::Relaxed);
            return Ok(());
        }
        // (The answer has to say that this very choice is kept.)
        (chosen(said, scheme)?.as_ref() == Some(choice)).then_some(()).ok_or(Unanswered)?;
        self.is_full.store(false, Ordering::Relaxed);
        Ok(())
    }

    fn keeps(&self) -> bool {
        !self.is_full.load(Ordering::Relaxed)
    }

    fn try_again(&self) {
        self.is_full.store(false, Ordering::Relaxed);
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::*;

    /// A stand-in for the store: it takes one call, says `answer`, and tells what the call was.
    fn service(socket: &Path, answer: &str) -> tokio::task::JoinHandle<serde_json::Value> {
        let _ = std::fs::remove_file(socket);
        let listener = tokio::net::UnixListener::bind(socket).expect("a socket");
        let answer = answer.to_owned();
        tokio::spawn(async move {
            let (stream, _) = listener.accept().await.expect("a caller");
            let call = rouge_portal::wire::read(&stream, 4096).await.expect("a call");
            rouge_portal::wire::write(&stream, answer.as_bytes()).await.expect("written");
            serde_json::from_slice(&call).expect("JSON")
        })
    }

    #[test]
    fn the_calls_of_the_store_and_their_answers() {
        let folder = std::env::temp_dir().join(format!("rouge-portal-store-{}", std::process::id()));
        std::fs::create_dir_all(&folder).expect("a folder");
        let store = Answers { socket: folder.join("answers"), is_full: Arc::default() };
        let runtime = tokio::runtime::Builder::new_current_thread().enable_all().build().expect("a runtime");
        let link = r#"{"parameters":{"link":{"scheme":"example","id":"org.example.Chat","source":"fl\"at","installation":"1f-2"}}}"#;
        let own = Kept { id: "org.example.Chat".into(), source: "fl\"at".into(), installation: Some("1f-2".into()) };
        let image = Kept { installation: None, ..own.clone() };
        let images = link.replace(r#","installation":"1f-2""#, "");
        runtime.block_on(async {
            assert_eq!(store.kept("example").await, Err(Unanswered), "no store");
            let read = async |answer: &str| {
                let service = service(&store.socket, answer);
                let kept = store.kept("example").await;
                assert_eq!(service.await.expect("a call"), json!({"method":"com.rougeos.Answers.ReadLink","parameters":{"scheme":"example"}}));
                kept
            };
            assert_eq!(read(r#"{"parameters":{}}"#).await, Ok(None));
            assert_eq!(read(link).await, Ok(Some(own.clone())));
            assert_eq!(read(&images).await, Ok(Some(image.clone())));
            for bad in [r#"{"error":"com.rougeos.Answers.Failed","parameters":{}}"#, r#"{"error":"com.rougeos.Answers.Full","parameters":{}}"#, "{}", "no", r#"{"parameters":{"link":{"id":"a.b"}}}"#, &link.replace(r#""scheme":"example""#, r#""scheme":"other""#)] {
                assert_eq!(read(bad).await, Err(Unanswered), "{bad}");
            }

            let keep = async |choice: &Kept, answer: &str| {
                let service = service(&store.socket, answer);
                let kept = store.keep("example", choice).await;
                (kept, service.await.expect("a call"))
            };
            let mut call = json!({"method":"com.rougeos.Answers.SaveLink","parameters":{"scheme":"example","id":"org.example.Chat","source":"fl\"at","installation":"1f-2"}});
            assert_eq!(keep(&own, link).await, (Ok(()), call.clone()));
            assert!(store.keeps());
            assert_eq!(keep(&own, r#"{"error":"com.rougeos.Answers.Full","parameters":{}}"#).await.0, Ok(()), "full");
            assert!(!store.clone().keeps(), "known to be full, by every copy");
            store.try_again();
            assert!(store.keeps());
            assert_eq!(keep(&own, r#"{"error":"com.rougeos.Answers.Full","parameters":{}}"#).await.0, Ok(()));
            assert_eq!(keep(&own, link).await.0, Ok(()));
            assert!(store.keeps(), "and not once a choice is kept again");
            for bad in ["Failed", "NotAllowed", "BadRequest", "SomethingNew"] {
                assert_eq!(keep(&own, &format!(r#"{{"error":"com.rougeos.Answers.{bad}","parameters":{{}}}}"#)).await.0, Err(Unanswered), "{bad}");
            }
            assert_eq!(keep(&own, r#"{"parameters":{}}"#).await.0, Err(Unanswered), "nothing says that it is kept");
            assert_eq!(keep(&own, &images).await.0, Err(Unanswered), "another choice is kept");
            call["parameters"].as_object_mut().expect("fields").remove("installation");
            assert_eq!(keep(&image, &images).await, (Ok(()), call), "the system's copy has no install");
        });
        std::fs::remove_dir_all(folder).expect("removed");
    }
}
