//! Another app's Open and Save dialogs, for JavaScript (`@rouge-kit/apps`, packages/apps/README.md, "Dialogs for
//! other apps") over `kit_core::file_requests`.

use std::sync::{Arc, LazyLock};

use kit_core::backend::Backend;
use kit_core::file_requests::{Access, Newest, Serves, Settled, requests};
use kit_core::fs::Held;
use napi::{Env, JsDeferred};
use napi::bindgen_prelude::*;
use napi::threadsafe_function::ThreadsafeFunctionCallMode;
use napi_derive::napi;

use crate::fs::NativeHold;

/// JavaScript thread: this app shows the dialogs that `serves` names from now on. `on_event` is given each event
/// as JSON. The number is to stop with; null when the app does so already.
#[napi]
pub fn serve_file_requests(serves: Vec<String>, on_event: Function<String, ()>) -> Result<Option<u32>> {
    let serves = Serves::from_words(&serves).map_err(|word| Error::from_reason(format!("no dialog is called {word}")))?;
    let tell: super::EventFn = on_event.build_threadsafe_function().callee_handled::<false>().build()?;
    Ok(requests().serve(serves, Arc::new(move |event| {
        crate::backend().expect_answer();
        tell.call(event, ThreadsafeFunctionCallMode::NonBlocking);
    })))
}

#[napi]
pub fn stop_file_requests(number: u32) {
    requests().stop(number);
}

/// Answers the event `request` of what `serve_file_requests` gave the number `server`: the request as JSON, and
/// from now on this app's code has it. Null when it ended meanwhile.
#[napi]
pub fn take_file_request(server: u32, id: String) -> Option<String> {
    requests().take(server, &id)
}

/// Answers the event `alive` of `server`: the ids of the requests that it has, and whether the person has the
/// dialog of each. Neither: it could not say.
#[napi]
pub fn list_file_requests(server: u32, question: u32, ids: Option<Vec<String>>, are_waiting: Option<Vec<bool>>) {
    requests().list(question, server, ids.zip(are_waiting).map(|(ids, are_waiting)| ids.into_iter().zip(are_waiting).collect()));
}

/// The app is done with a request: `outcome` is `chosen` (with the choice's `attempt`, the filter in use, and
/// `save` or `read` where the person had that choice), `canceled` or `failed`. A text says what was wrong with
/// the answer.
#[napi]
pub fn settle_file_request(id: String, outcome: String, attempt: Option<u32>, filter: Option<u32>, access: Option<String>) -> Option<String> {
    let access = access.as_deref().and_then(Access::from_word);
    let settled = match (outcome.as_str(), attempt) {
        ("chosen", Some(attempt)) => Settled::Chosen { attempt, filter, access },
        ("canceled", _) => Settled::Canceled,
        _ => Settled::Failed,
    };
    requests().settle(&id, settled).err().map(String::from)
}

/// Lets go of the choice that is held for a request.
#[napi]
pub fn release_choice(id: String) {
    requests().release(&id);
}

/// What the person confirmed. An empty name is the folder itself.
#[napi(object)]
pub struct NativePicked {
    pub folder: Uint8Array,
    pub folder_shown: NativeShown,
    pub names: Vec<Uint8Array>,
    pub shown: Vec<NativeShown>,
    pub are_folders: bool,
    pub may_be_new: bool,
}

/// What the dialog knew of an item: its `identity`, or that nothing had its name (`is_missing`), or neither: it
/// was there and nothing proves which one it is.
#[napi(object)]
pub struct NativeShown {
    pub identity: Option<Uint8Array>,
    pub is_missing: Option<bool>,
}

/// What became of it, by the package's names. `items` are places in what was picked, and `attempt` is the held
/// choice's.
#[napi(object)]
pub struct PinAnswer {
    pub kind: String,
    pub items: Option<Vec<u32>>,
    pub attempt: Option<u32>,
}

fn answer(kind: &str) -> PinAnswer {
    PinAnswer { kind: kind.into(), items: None, attempt: None }
}

type Resolve = Box<dyn FnOnce(Env) -> Result<PinAnswer> + Send>;

/// One `pin_choice` that is to be answered.
struct Pin {
    attempt: u32,
    picked: Picked,
    deferred: JsDeferred<PinAnswer, Resolve>,
}

/// Settles the promise of `attempt`. Whether it is still wanted is asked on JavaScript's thread: its code may
/// have let the choice go after the look.
fn settle(deferred: JsDeferred<PinAnswer, Resolve>, id: &str, attempt: u32, found: PinAnswer) {
    let id = id.to_string();
    deferred.resolve(Box::new(move |_env| Ok(if requests().is_wanted(&id, attempt) { found } else { answer("superseded") })));
}

/// JavaScript thread: looks at `picked` again and holds it for the request `id`, off this thread. What the last
/// call for the request held is let go at once.
///
/// `holds` and `places` are what the dialog holds open, the folder first and then the items: each hold, and its
/// place there. They are taken here, so that letting go of one later still reaches the look.
#[napi(ts_return_type = "Promise<PinAnswer>")]
pub fn pin_choice<'a>(
    env: &'a Env,
    id: String,
    picked: NativePicked,
    holds: Option<Vec<Option<ClassInstance<'a, NativeHold>>>>,
    places: Option<Vec<u32>>,
) -> Result<Object<'a>> {
    let places = places.unwrap_or_default();
    // A hold without its place proves nothing.
    let held = holds.unwrap_or_default().iter().enumerate().map(|(at, hold)| hold.as_ref().map(|hold| hold.item(places.get(at).copied()))).collect();
    static PINS: LazyLock<Newest<Pin>> = LazyLock::new(Newest::default);
    let (deferred, promise) = env.create_deferred::<PinAnswer, Resolve>()?;
    let Some(attempt) = requests().attempt(&id) else {
        deferred.resolve(Box::new(|_env| Ok(answer("superseded"))));
        return Ok(promise);
    };
    let picked = with_held(picked.into(), held);
    let left = PINS.give(id.clone(), Pin { attempt, picked, deferred }, |id, Pin { attempt, picked, deferred }| {
        settle(deferred, id, attempt, pin(id, attempt, picked));
    });
    // One that was overtaken, or this one without a thread to look.
    if let Some(Pin { attempt, deferred, .. }) = left {
        settle(deferred, &id, attempt, answer("noAnswer"));
    }
    Ok(promise)
}

#[cfg(target_os = "linux")]
use kit_core::file_requests::choice::Picked;

#[cfg(target_os = "linux")]
impl From<NativePicked> for Picked {
    fn from(picked: NativePicked) -> Picked {
        use kit_core::file_requests::choice::{Shown, files_folder};
        use std::os::unix::ffi::OsStringExt;
        let shown = |shown: NativeShown| match shown {
            NativeShown { identity: Some(identity), .. } => Shown::Identified(identity.to_vec()),
            NativeShown { is_missing: Some(true), .. } => Shown::Missing,
            _ => Shown::Unproven,
        };
        Picked {
            folder: std::ffi::OsString::from_vec(picked.folder.to_vec()).into(),
            folder_shown: shown(picked.folder_shown),
            items: picked.names.iter().map(|name| name.to_vec()).zip(picked.shown.into_iter().map(shown)).collect(),
            are_folders: picked.are_folders,
            files: files_folder(),
            may_be_new: picked.may_be_new,
            held: Vec::new(),
        }
    }
}

#[cfg(target_os = "linux")]
fn with_held(picked: Picked, held: Vec<Option<Held>>) -> Picked {
    Picked { held, ..picked }
}

/// One that is not wanted any more by then is not held, and [`settle`] says so.
#[cfg(target_os = "linux")]
fn pin(id: &str, attempt: u32, picked: Picked) -> PinAnswer {
    use kit_core::file_requests::choice::{Looked, Looks, look};
    static LOOKS: std::sync::OnceLock<Looks> = std::sync::OnceLock::new();
    let folder = picked.folder.clone();
    let is_wanted = || requests().is_wanted(id, attempt);
    let looked = LOOKS.get_or_init(Looks::default).run(&folder, is_wanted, move |turn| look(&picked, || turn.goes_on()));
    let of_items = |kind: &str, items: Vec<u32>| PinAnswer { items: Some(items), ..answer(kind) };
    match looked.flatten() {
        Some(Looked::Same(choice)) => {
            requests().hold(id, attempt, choice);
            PinAnswer { attempt: Some(attempt), ..answer("pinned") }
        }
        Some(Looked::Changed(items)) => of_items("changed", items),
        Some(Looked::NotAllowed(items)) => of_items("notAllowed", items),
        Some(Looked::NotReadable(items)) => of_items("notReadable", items),
        Some(Looked::NameRefused(items)) => of_items("nameRefused", items),
        Some(Looked::NoRoom(items)) => of_items("noRoom", items),
        Some(Looked::RoomUnknown(items)) => of_items("roomUnknown", items),
        Some(Looked::FolderUnavailable) => answer("folderUnavailable"),
        None => answer("noAnswer"),
    }
}

/// Nothing asks for these dialogs elsewhere.
#[cfg(not(target_os = "linux"))]
struct Picked;

#[cfg(not(target_os = "linux"))]
impl From<NativePicked> for Picked {
    fn from(_: NativePicked) -> Picked {
        Picked
    }
}

#[cfg(not(target_os = "linux"))]
fn with_held(picked: Picked, _: Vec<Option<Held>>) -> Picked {
    picked
}

#[cfg(not(target_os = "linux"))]
fn pin(_id: &str, _attempt: u32, _picked: Picked) -> PinAnswer {
    answer("folderUnavailable")
}
