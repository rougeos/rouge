//! Opening a file in another app for JavaScript (`@rouge-kit/apps`, packages/apps/README.md) over
//! `kit_core::apps`. Each request runs on a thread of its own, neither the interface thread nor one
//! of Node's pool: it may wait for a disk, an app's start and its answer. Its promise settles on the
//! JavaScript thread that asked.

use std::ffi::OsString;
use std::os::unix::ffi::OsStringExt;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use kit_core::apps::{self, App, Candidates, DefaultFrom, GivenUp, Outcome, Places, Reason, RefusedBy, Request, Unreadable};
use kit_core::backend::Backend;
use kit_core::stuck::Stuck;
use napi::Env;
use napi::bindgen_prelude::*;
use napi_derive::napi;

/// An app, as the package gives it to a caller.
#[napi(object)]
pub struct FoundApp {
    pub id: String,
    pub name: String,
}

impl From<App> for FoundApp {
    fn from(app: App) -> FoundApp {
        FoundApp { id: app.id, name: app.name }
    }
}

/// What became of a request, as the package reads it: `kind` is one of its results' and says which
/// of the others are set. `errno`: the system's own number for a file that cannot be read, which
/// the package names; none, its disk did not answer (`isTimedOut`) or the app could not read it.
#[napi(object)]
#[derive(Default)]
pub struct AppsAnswer {
    pub kind: String,
    pub file_kind: Option<String>,
    pub app: Option<FoundApp>,
    pub apps: Option<Vec<FoundApp>>,
    pub default_id: Option<String>,
    pub default_from: Option<String>,
    pub reason: Option<String>,
    pub errno: Option<i32>,
    pub is_timed_out: Option<bool>,
}

fn answer(kind: &str) -> AppsAnswer {
    AppsAnswer { kind: kind.into(), ..Default::default() }
}

fn of_app(kind: &str, app: App) -> AppsAnswer {
    AppsAnswer { app: Some(app.into()), ..answer(kind) }
}

fn reason(reason: Reason) -> Option<String> {
    Some(
        match reason {
            Reason::NoDefault => "noDefault",
            Reason::SavedAppUnavailable => "savedAppUnavailable",
            Reason::ChoicesUnreadable => "choicesUnreadable",
        }
        .into(),
    )
}

fn from(from: DefaultFrom) -> String {
    match from {
        DefaultFrom::Person => "person",
        DefaultFrom::System => "system",
        DefaultFrom::OnlyApp => "onlyApp",
    }
    .into()
}

impl From<Outcome> for AppsAnswer {
    fn from(outcome: Outcome) -> AppsAnswer {
        match outcome {
            Outcome::Delivered(app) => of_app("delivered", app),
            Outcome::Canceled => answer("canceled"),
            Outcome::NeedsChoice { kind, apps, reason: why } => AppsAnswer {
                file_kind: Some(kind),
                apps: Some(apps.into_iter().map(FoundApp::from).collect()),
                reason: reason(why),
                ..answer("needsChoice")
            },
            Outcome::NoApp { kind, reason: why } => AppsAnswer { file_kind: Some(kind), reason: reason(why), ..answer("noApp") },
            Outcome::FileMissing => answer("fileMissing"),
            Outcome::FileUnreadable(why) => AppsAnswer {
                errno: if let Unreadable::Error(errno) = why { Some(errno) } else { None },
                is_timed_out: Some(why == Unreadable::TimedOut),
                ..answer("fileUnreadable")
            },
            Outcome::AppMissing => answer("appMissing"),
            Outcome::KindNotOpened { app, kind } => AppsAnswer { file_kind: Some(kind), ..of_app("kindNotOpened", app) },
            Outcome::NameNotCarried(app) => of_app("nameNotCarried", app),
            Outcome::Refused(RefusedBy::App(app)) => AppsAnswer { reason: Some("byApp".into()), ..of_app("refused", app) },
            Outcome::Refused(RefusedBy::NotInHome(app)) => AppsAnswer { reason: Some("notInHome".into()), ..of_app("refused", app) },
            Outcome::Refused(RefusedBy::TemporaryFolder) => AppsAnswer { reason: Some("temporaryFolder".into()), ..answer("refused") },
            Outcome::Refused(RefusedBy::Sandbox) => AppsAnswer { reason: Some("sandboxed".into()), ..answer("refused") },
            Outcome::NoAnswer(app) => of_app("noAnswer", app),
            Outcome::StartFailed(app) => of_app("startFailed", app),
        }
    }
}

impl From<std::result::Result<Candidates, Outcome>> for AppsAnswer {
    fn from(found: std::result::Result<Candidates, Outcome>) -> AppsAnswer {
        match found {
            Ok(found) => {
                let (default_id, default_from, why) = match found.default {
                    Ok((id, whose)) => (Some(id), Some(from(whose)), None),
                    Err(why) => (None, None, reason(why)),
                };
                AppsAnswer {
                    file_kind: Some(found.kind),
                    apps: Some(found.apps.into_iter().map(FoundApp::from).collect()),
                    default_id,
                    default_from,
                    reason: why,
                    ..answer("apps")
                }
            }
            Err(outcome) => outcome.into(),
        }
    }
}

/// One request to open a file, made before it and kept by the caller to give it up.
#[napi]
pub struct OpenRequest(Request);

#[napi]
impl OpenRequest {
    #[napi(constructor)]
    #[allow(clippy::new_without_default)]
    pub fn new() -> OpenRequest {
        OpenRequest(Request::default())
    }

    /// Gives the request up. Nothing: in time, and nothing is or will be handed over. An app: too
    /// late, it may have the file.
    #[napi]
    pub fn give_up(&self) -> Option<FoundApp> {
        match self.0.give_up() {
            GivenUp::InTime => None,
            GivenUp::TooLate(app) => Some(app.into()),
        }
    }
}

/// Reads left waiting on a dead disk, counted over the process's requests. Many files may be opened
/// at one moment, so each read waits its turn.
fn stuck() -> &'static Stuck {
    static STUCK: OnceLock<Stuck> = OnceLock::new();
    STUCK.get_or_init(Stuck::in_turn)
}

/// `ask` on a thread of its own, its answer the promise's. The session's variables are read here,
/// on the JavaScript thread, the one that may change them.
fn on_a_thread<'a>(env: &'a Env, path: Uint8Array, ask: impl FnOnce(&Path, &Places) -> AppsAnswer + Send + 'static) -> Result<Object<'a>> {
    let (deferred, promise) = env.create_deferred::<AppsAnswer, _>()?;
    let (path, places) = (PathBuf::from(OsString::from_vec(path.to_vec())), Places::from_env());
    std::thread::Builder::new().name("kit-open".into()).spawn(move || {
        let answer = ask(&path, &places);
        deferred.resolve(move |_env| Ok(answer));
    })?;
    Ok(promise)
}

/// JavaScript thread: opens the file at `path` (absolute) in the app `with`, or in the default for
/// its kind.
#[napi(ts_return_type = "Promise<AppsAnswer>")]
pub fn open_file<'a>(env: &'a Env, path: Uint8Array, with: Option<String>, request: &OpenRequest) -> Result<Object<'a>> {
    let (request, deliver) = (request.0.clone(), crate::backend().apps());
    on_a_thread(env, path, move |path, places| apps::open(path, with.as_deref(), places, stuck(), deliver, &request).into())
}

/// JavaScript thread: the apps for the file at `path` (absolute), and the default among them.
#[napi(ts_return_type = "Promise<AppsAnswer>")]
pub fn apps_for_file(env: &Env, path: Uint8Array) -> Result<Object<'_>> {
    on_a_thread(env, path, |path, places| apps::candidates(path, places, stuck()).into())
}
