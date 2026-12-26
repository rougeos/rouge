//! "Show in Files", for JavaScript (`@rouge-kit/apps`, packages/apps/README.md) over
//! `kit_core::show_requests`: the one who asks ([`show_in_files`]), and Files, which answers.

use std::sync::Arc;

use kit_core::apps::{self, UnderWay};
use kit_core::backend::Backend;
use kit_core::show_requests::{self, Answer, requests};
use napi::Env;
use napi::bindgen_prelude::*;
use napi::threadsafe_function::ThreadsafeFunctionCallMode;
use napi_derive::napi;

use crate::apps::{OpenRequest, disks, for_press, on_a_thread_or};

/// What Files answered, in the package's words: a kind, and its reason or "".
#[napi(object)]
pub struct ShowAnswer {
    pub kind: String,
    pub reason: String,
}

impl From<Answer> for ShowAnswer {
    fn from(answer: Answer) -> ShowAnswer {
        let (kind, reason) = answer.words();
        ShowAnswer { kind: kind.into(), reason: reason.into() }
    }
}

/// JavaScript thread: asks Files to show the item. `folder` is from Home. `request` was made for one.
/// The package has checked the fields; Files checks them again.
#[napi(ts_return_type = "Promise<ShowAnswer>")]
pub fn show_in_files<'a>(
    env: &'a Env,
    folder: Uint8Array,
    name: Uint8Array,
    folder_identity: Uint8Array,
    item_identity: Uint8Array,
    request: &OpenRequest,
) -> Result<Object<'a>> {
    let item = show_requests::read(folder.to_vec(), name.to_vec(), folder_identity.to_vec(), item_identity.to_vec()).map_err(Error::from_reason)?;
    if !request.0.claim(1) {
        return Err(Error::from_reason("the request was used already, or not made for one item"));
    }
    for_press(&request.0, Some(apps::FILES));
    let (request, deliver) = (request.0.clone(), crate::backend().apps());
    let under_way = UnderWay::begin();
    // A thread that cannot be started says nothing of the item: no rejection.
    on_a_thread_or(env, Some(ShowAnswer::from(show_requests::Answer::NoAnswer)), move |places| {
        let _under_way = under_way;
        ShowAnswer::from(apps::show_item(&item, places, disks(), deliver, &request))
    })
}

/// A request as Files' code is given it.
#[napi(object)]
pub struct ShowAsked {
    pub folder: Uint8Array,
    pub name: Uint8Array,
    pub folder_identity: Uint8Array,
    pub item_identity: Uint8Array,
}

/// JavaScript thread: this app answers requests from now on. `on_event` is given each event as JSON.
/// The number is to stop with; null when the app does so already.
#[napi]
pub fn serve_show_requests(on_event: Function<String, ()>) -> Result<Option<u32>> {
    let tell: super::EventFn = on_event.build_threadsafe_function().callee_handled::<false>().build()?;
    Ok(requests().serve(Arc::new(move |event| {
        crate::backend().expect_answer();
        tell.call(event, ThreadsafeFunctionCallMode::NonBlocking);
    })))
}

#[napi]
pub fn stop_show_requests(number: u32) {
    requests().stop(number);
}

/// Answers the event `request` of what `serve_show_requests` gave the number `server`, and from now
/// on this app's code has it. Null when it ended meanwhile.
#[napi]
pub fn take_show_request(server: u32, id: u32) -> Option<ShowAsked> {
    requests().take(server, id).map(|asked| ShowAsked {
        folder: asked.folder.into(),
        name: asked.name.into(),
        folder_identity: asked.folder_identity.into(),
        item_identity: asked.item_identity.into(),
    })
}

/// The window comes forward for the request `id`: the one called `window`, or the one used last. False,
/// and nothing is done, once the request has ended or its time is over.
#[napi]
pub fn come_forward_to_show(id: u32, window: Option<String>) -> bool {
    if !requests().is_waited_for(id) {
        return false;
    }
    crate::backend().come_forward(window, Box::new(move || requests().press(id)));
    true
}

/// The app is done with a request: `kind` and `reason` in the package's words. Anything else says
/// nothing of it.
#[napi]
pub fn answer_show_request(id: u32, kind: String, reason: String) {
    requests().answer(id, Answer::from_words(&kind, &reason));
}
