//! Opening files in other apps, and starting an app, for JavaScript (`@rouge-kit/apps`, packages/apps/README.md) over
//! `kit_core::apps`. Each request runs on a thread of its own, neither the interface thread nor one
//! of Node's pool: it may wait for a disk, an app's start and its answer. Its promise settles on the
//! JavaScript thread that asked.

use std::ffi::OsString;
use std::os::unix::ffi::OsStringExt;
use std::path::PathBuf;
use std::sync::OnceLock;

use kit_core::apps::{self, App, Candidates, DefaultFrom, Disks, Outcome, Places, Reason, RefusedBy, Request, Unreadable};
use kit_core::backend::Backend;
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

/// What became of a file, as the package reads it: `kind` is one of its results' and says which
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
            Outcome::Activated(app) => of_app("activated", app),
            Outcome::Started(app) => of_app("started", app),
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
            Outcome::Refused(RefusedBy::TooMany) => AppsAnswer { reason: Some("tooMany".into()), ..answer("refused") },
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

/// One request to open files, or to start an app, made before it and kept by the caller to give it up. It
/// serves once: used again, it would give the first one's answers.
#[napi]
pub struct OpenRequest(Request);

#[napi]
impl OpenRequest {
    /// For `files` of them; one to start an app.
    #[napi(constructor)]
    pub fn new(files: u32) -> OpenRequest {
        OpenRequest(Request::new(files as usize))
    }

    /// Gives the request up: what became of each file, in their order.
    #[napi]
    pub fn give_up(&self) -> Vec<AppsAnswer> {
        self.0.give_up().into_iter().map(AppsAnswer::from).collect()
    }
}

/// Reads left waiting on a dead disk, counted over the process's requests.
fn disks() -> &'static Disks {
    static DISKS: OnceLock<Disks> = OnceLock::new();
    DISKS.get_or_init(Disks::default)
}

/// `ask` on a thread of its own, its answers the promise's. The session's variables are read here,
/// on the JavaScript thread, the one that may change them.
fn on_a_thread<'a>(env: &'a Env, paths: Vec<Uint8Array>, ask: impl FnOnce(&[PathBuf], &Places) -> Vec<AppsAnswer> + Send + 'static) -> Result<Object<'a>> {
    let (deferred, promise) = env.create_deferred::<Vec<AppsAnswer>, _>()?;
    let paths: Vec<PathBuf> = paths.iter().map(|p| OsString::from_vec(p.to_vec()).into()).collect();
    let places = Places::from_env();
    std::thread::Builder::new().name("kit-open".into()).spawn(move || {
        let answers = ask(&paths, &places);
        deferred.resolve(move |_env| Ok(answers));
    })?;
    Ok(promise)
}

/// Has the app that `request` opens come forward for the press that this one is answering. Asked for
/// at once, while that press is the person's last; its answer comes as the files are looked at.
fn for_press(request: &Request) {
    let (tx, rx) = std::sync::mpsc::channel();
    request.for_press(rx);
    crate::backend().press_token(Box::new(move |token| _ = tx.send(token)));
}

/// JavaScript thread: opens the files at `paths` (absolute), each in the app `with` or in the default
/// for its kind. One answer for each, in their order. `request` was made for as many.
#[napi(ts_return_type = "Promise<AppsAnswer[]>")]
pub fn open_files<'a>(env: &'a Env, paths: Vec<Uint8Array>, with: Option<String>, request: &OpenRequest) -> Result<Object<'a>> {
    if !request.0.claim(paths.len()) {
        return Err(Error::from_reason("the request was used already, or made for another number of files"));
    }
    for_press(&request.0);
    let (request, deliver) = (request.0.clone(), crate::backend().apps());
    on_a_thread(env, paths, move |paths, places| apps::open(paths, with.as_deref(), places, disks(), deliver, &request).into_iter().map(AppsAnswer::from).collect())
}

/// JavaScript thread: opens Settings with `link`, one to a page of it. One answer. `request` was made
/// for one.
#[napi(ts_return_type = "Promise<AppsAnswer[]>")]
pub fn open_settings<'a>(env: &'a Env, link: String, request: &OpenRequest) -> Result<Object<'a>> {
    if !apps::is_settings_link(&link) {
        return Err(Error::from_reason("not a link to a page of Settings"));
    }
    if !request.0.claim(1) {
        return Err(Error::from_reason("the request was used already, or not made for one link"));
    }
    for_press(&request.0);
    let (request, deliver) = (request.0.clone(), crate::backend().apps());
    on_a_thread(env, Vec::new(), move |_, places| vec![apps::open_settings(&link, places, disks(), deliver, &request).into()])
}

/// JavaScript thread: starts the app `id`, or has the one that runs come forward. One answer.
/// `request` was made for one.
#[napi(ts_return_type = "Promise<AppsAnswer[]>")]
pub fn start_app<'a>(env: &'a Env, id: String, request: &OpenRequest) -> Result<Object<'a>> {
    if !request.0.claim(1) {
        return Err(Error::from_reason("the request was used already, or not made for one start"));
    }
    for_press(&request.0);
    let (request, deliver) = (request.0.clone(), crate::backend().apps());
    on_a_thread(env, Vec::new(), move |_, places| vec![apps::start(&id, places, disks(), deliver, &request).into()])
}

/// JavaScript thread: for each file of `paths` (absolute), the apps for it and the default among them.
#[napi(ts_return_type = "Promise<AppsAnswer[]>")]
pub fn apps_for_files(env: &Env, paths: Vec<Uint8Array>) -> Result<Object<'_>> {
    on_a_thread(env, paths, |paths, places| apps::candidates(paths, places, disks()).into_iter().map(AppsAnswer::from).collect())
}
