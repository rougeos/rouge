//! Opening files in other apps, and starting an app, for JavaScript (`@rouge-kit/apps`, packages/apps/README.md) over
//! `kit_core::apps`. Each request runs on a thread of its own, neither the interface thread nor one
//! of Node's pool: it may wait for a disk, an app's start and its answer. Its promise settles on the
//! JavaScript thread that asked.

use std::ffi::OsString;
use std::os::unix::ffi::OsStringExt;
use std::path::PathBuf;
use std::sync::{Arc, Mutex, OnceLock, PoisonError};

use kit_core::apps::kinds::{self, Group, KindApps, Unavailable};
use kit_core::apps::save::{self, Saved};
use kit_core::apps::{self, App, Candidates, DefaultFrom, Disks, Outcome, Places, Reason, PressAsk, RefusedBy, Request, Unreadable};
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
            Outcome::ClosedBeforeDelivery => answer("closedBeforeDelivery"),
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

/// The apps for one kind of file or for all, or why nothing can be said (`unavailable`).
#[napi(object)]
pub struct KindsAnswer {
    pub unavailable: Option<String>,
    pub kinds: Vec<KindAnswer>,
}

/// A kind: what it is of, what to show of it, and `found`, what is said of a file of it.
#[napi(object)]
pub struct KindAnswer {
    pub group: String,
    pub name: Option<String>,
    pub name_language: Option<String>,
    pub extensions: Vec<String>,
    pub found: AppsAnswer,
}

impl From<KindApps> for KindAnswer {
    fn from(KindApps { group, name, extensions, found }: KindApps) -> KindAnswer {
        let group = match group {
            Group::Web => "web",
            Group::Mail => "mail",
            Group::File => "file",
        };
        let (name, name_language) = name.map_or((None, None), |name| (Some(name.text), name.language));
        KindAnswer { group: group.into(), name, name_language, extensions, found: Ok(found).into() }
    }
}

/// One request to open files, or to start an app, made before it and kept by the caller to give it up. It
/// serves once: used again, it would give the first one's answers.
#[napi]
pub struct OpenRequest(pub(crate) Request);

#[napi]
impl OpenRequest {
    /// For `files` of them; one to start an app.
    #[napi(constructor)]
    pub fn new(files: u32) -> OpenRequest {
        OpenRequest(Request::new(files as usize))
    }

    /// For a press taken earlier, not for the one the app answers now. One that was used already is
    /// no press: never the latest instead, which would take the keyboard from what came since.
    #[napi]
    pub fn press(&self, press: &TakenPress) {
        let taken = press.0.lock().unwrap_or_else(PoisonError::into_inner).take();
        self.0.for_press(taken.unwrap_or_else(|| Box::new(|_| std::sync::mpsc::channel().1)));
    }

    /// No press goes with it, not even the one the app answers now: what opens comes up behind.
    #[napi]
    pub fn without_press(&self) {
        // (A token that never comes.)
        self.0.without_press();
    }

    /// Of an open: in a new window (`kit_core::apps::Request::in_new_window`).
    #[napi]
    pub fn in_new_window(&self) {
        self.0.in_new_window();
    }

    /// Of a start: the app runs already (`kit_core::apps::Request::runs_already`).
    #[napi]
    pub fn runs_already(&self) {
        self.0.runs_already();
    }

    /// Gives the request up: what became of each file, in their order.
    #[napi]
    pub fn give_up(&self) -> Vec<AppsAnswer> {
        self.0.give_up().into_iter().map(AppsAnswer::from).collect()
    }
}

/// Reads left waiting on a dead disk, counted over the process's requests.
pub(crate) fn disks() -> &'static Disks {
    static DISKS: OnceLock<Disks> = OnceLock::new();
    DISKS.get_or_init(Disks::default)
}

/// `ask` on a thread of its own, its answer the promise's. The session's variables are read here,
/// on the JavaScript thread, the one that may change them.
pub(crate) fn on_a_thread<T: ToNapiValue + Send + 'static>(env: &Env, ask: impl FnOnce(&Places) -> T + Send + 'static) -> Result<Object<'_>> {
    on_a_thread_or(env, None, ask)
}

/// The same, resolved with `unmade`, where there is one, when the thread cannot be started.
pub(crate) fn on_a_thread_or<T: ToNapiValue + Send + 'static>(env: &Env, unmade: Option<T>, ask: impl FnOnce(&Places) -> T + Send + 'static) -> Result<Object<'_>> {
    type Resolve<T> = Box<dyn FnOnce(Env) -> Result<T> + Send>;
    let (deferred, promise) = env.create_deferred::<T, Resolve<T>>()?;
    // Held here too, so that it can still be resolved when there is no thread to take it.
    let deferred = Arc::new(Mutex::new(Some(deferred)));
    let theirs = Arc::clone(&deferred);
    let places = Places::from_env();
    let spawned = std::thread::Builder::new().name("kit-open".into()).spawn(move || {
        let answer = ask(&places);
        if let Some(deferred) = theirs.lock().unwrap_or_else(PoisonError::into_inner).take() {
            deferred.resolve(Box::new(move |_env| Ok(answer)));
        }
    });
    if let Err(e) = spawned {
        let Some(unmade) = unmade else { return Err(e.into()) };
        if let Some(deferred) = deferred.lock().unwrap_or_else(PoisonError::into_inner).take() {
            deferred.resolve(Box::new(move |_env| Ok(unmade)));
        }
    }
    Ok(promise)
}

fn as_paths(paths: &[Uint8Array]) -> Vec<PathBuf> {
    paths.iter().map(|p| OsString::from_vec(p.to_vec()).into()).collect()
}

/// The person's press, taken to be handed on later (`takePress`). It serves once. Never used, it
/// goes with the object that JavaScript holds.
#[napi]
pub struct TakenPress(Mutex<Option<PressAsk>>);

/// JavaScript thread: takes the press that the app is answering.
#[napi]
pub fn take_press() -> TakenPress {
    TakenPress(Mutex::new(Some(crate::backend().press_token(None, true))))
}

/// Has the app that `request` opens come forward for the press that this one is answering, unless the
/// request was given one taken earlier. The press is taken at once, while it is the person's last.
/// `app`: which one, if the caller says so.
pub(crate) fn for_press(request: &Request, app: Option<&str>) {
    if !request.has_press() {
        // One that runs may have nothing that brings it forward: only its command line reaches it.
        request.for_press(crate::backend().press_token(app, !request.is_of_running()));
    }
}

/// JavaScript thread: opens the files at `paths` (absolute), each in the app `with` or in the default
/// for its kind. One answer for each, in their order. `request` was made for as many.
#[napi(ts_return_type = "Promise<AppsAnswer[]>")]
pub fn open_files<'a>(env: &'a Env, paths: Vec<Uint8Array>, with: Option<String>, request: &OpenRequest) -> Result<Object<'a>> {
    if !request.0.claim(paths.len()) {
        return Err(Error::from_reason("the request was used already, or made for another number of files"));
    }
    for_press(&request.0, with.as_deref());
    let (request, deliver) = (request.0.clone(), crate::backend().apps());
    let paths = as_paths(&paths);
    let under_way = apps::UnderWay::begin();
    on_a_thread(env, move |places| {
        let _under_way = under_way;
        apps::open(&paths, with.as_deref(), places, disks(), deliver, &request).into_iter().map(AppsAnswer::from).collect::<Vec<_>>()
    })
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
    for_press(&request.0, Some(apps::SETTINGS));
    let (request, deliver) = (request.0.clone(), crate::backend().apps());
    let under_way = apps::UnderWay::begin();
    on_a_thread(env, move |places| {
        let _under_way = under_way;
        vec![AppsAnswer::from(apps::open_settings(&link, places, disks(), deliver, &request))]
    })
}

/// JavaScript thread: opens Settings at this app's own page, at its row `row` (empty: none). In a
/// sandbox too. One answer. `request` was made for one.
#[napi(ts_return_type = "Promise<AppsAnswer[]>")]
pub fn open_own_settings<'a>(env: &'a Env, row: String, request: &OpenRequest) -> Result<Object<'a>> {
    if !request.0.claim(1) {
        return Err(Error::from_reason("the request was used already, or not made for one"));
    }
    for_press(&request.0, Some(apps::SETTINGS));
    let (request, deliver) = (request.0.clone(), crate::backend().apps());
    let id = std::env::var("KIT_APP_ID").ok().filter(|id| !id.is_empty());
    let under_way = apps::UnderWay::begin();
    on_a_thread(env, move |places| {
        let _under_way = under_way;
        vec![AppsAnswer::from(apps::open_own_settings(&row, id.as_deref(), places, deliver, &request))]
    })
}

/// JavaScript thread: starts the app `id`, or has the one that runs come forward. One answer.
/// `request` was made for one.
#[napi(ts_return_type = "Promise<AppsAnswer[]>")]
pub fn start_app<'a>(env: &'a Env, id: String, request: &OpenRequest) -> Result<Object<'a>> {
    if !request.0.claim(1) {
        return Err(Error::from_reason("the request was used already, or not made for one start"));
    }
    for_press(&request.0, Some(&id));
    let (request, deliver) = (request.0.clone(), crate::backend().apps());
    let under_way = apps::UnderWay::begin();
    on_a_thread(env, move |places| {
        let _under_way = under_way;
        vec![AppsAnswer::from(apps::start(&id, places, disks(), deliver, &request))]
    })
}

/// JavaScript thread: asks the image's app `id` for its action `action`, which takes no input, and starts
/// it if it does not run. One answer, of [`start_app`]'s kinds. `request` was made for one.
#[napi(ts_return_type = "Promise<AppsAnswer[]>")]
pub fn ask_app<'a>(env: &'a Env, id: String, action: String, request: &OpenRequest) -> Result<Object<'a>> {
    if !request.0.claim(1) {
        return Err(Error::from_reason("the request was used already, or not made for one start"));
    }
    for_press(&request.0, Some(&id));
    let (request, deliver) = (request.0.clone(), crate::backend().apps());
    let under_way = apps::UnderWay::begin();
    on_a_thread(env, move |places| {
        let _under_way = under_way;
        vec![AppsAnswer::from(apps::ask_action(&id, &action, places, disks(), deliver, &request))]
    })
}

/// JavaScript thread: for each file of `paths` (absolute), the apps for it and the default among them.
#[napi(ts_return_type = "Promise<AppsAnswer[]>")]
pub fn apps_for_files(env: &Env, paths: Vec<Uint8Array>) -> Result<Object<'_>> {
    let paths = as_paths(&paths);
    on_a_thread(env, move |places| apps::candidates(&paths, places, disks()).into_iter().map(AppsAnswer::from).collect::<Vec<_>>())
}

/// JavaScript thread: the apps for `kind`, by any of its names and not trusted: in a list that is empty when
/// the system has no such kind. Null: every kind that an app opens or the person chose one for.
#[napi(ts_return_type = "Promise<KindsAnswer>")]
pub fn apps_for_kinds(env: &Env, kind: Option<String>) -> Result<Object<'_>> {
    on_a_thread(env, move |places| {
        let found = match kind {
            Some(kind) => kinds::for_kind(&kind, places, disks()).map(|found| found.into_iter().collect()),
            None => kinds::openable(places, disks()),
        };
        match found {
            Ok(found) => KindsAnswer { unavailable: None, kinds: found.into_iter().map(KindAnswer::from).collect() },
            Err(why) => KindsAnswer { unavailable: Some(if why == Unavailable::Sandboxed { "sandboxed" } else { "timedOut" }.into()), kinds: Vec::new() },
        }
    })
}

/// What became of a choice, by name. `didOthersChange`: of `saved` and `failed`, whether the choices for other kinds
/// changed meanwhile.
#[napi(object)]
pub struct SaveAnswer {
    pub kind: String,
    pub did_others_change: Option<bool>,
}

/// JavaScript thread: saves the installed app `id` as the one that opens `kind`, by any of its names and not
/// trusted.
#[napi(ts_return_type = "Promise<SaveAnswer>")]
pub fn save_default_app(env: &Env, kind: String, id: String) -> Result<Object<'_>> {
    on_a_thread(env, move |places| {
        let (kind, did_others_change) = match save::save(&kind, &id, places, disks()) {
            Saved::Saved { did_others_change } => ("saved", Some(did_others_change)),
            Saved::UnknownKind => ("unknownKind", None),
            Saved::AppUnavailable => ("appUnavailable", None),
            Saved::ChoicesUnreadable => ("choicesUnreadable", None),
            Saved::Unavailable(Unavailable::Sandboxed) => ("sandboxed", None),
            Saved::Unavailable(Unavailable::TimedOut) => ("timedOut", None),
            Saved::Failed { did_others_change } => ("failed", Some(did_others_change)),
        };
        SaveAnswer { kind: kind.into(), did_others_change }
    })
}
