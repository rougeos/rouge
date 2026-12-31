//! The desktop's folder dialog, for JavaScript (`chooseFolder` and `folderChooser` of
//! `@rouge-kit/system`; T2943), over `kit_core::folder_choice` and the backend's bus.

use std::sync::{Arc, Mutex, PoisonError};

use kit_core::backend::Backend;
use kit_core::folder_choice::{Asked, Chosen, Request};
use napi::bindgen_prelude::*;
use napi::threadsafe_function::ThreadsafeFunctionCallMode;
use napi::{Env, Status};
use napi_derive::napi;

/// What came of a request, in the package's words. `folder` with `chosen` alone.
#[napi(object)]
pub struct FolderAnswer {
    pub kind: String,
    pub folder: Option<Uint8Array>,
}

impl From<Chosen> for FolderAnswer {
    fn from(chosen: Chosen) -> FolderAnswer {
        let kind = chosen.kind().into();
        let folder = match chosen {
            Chosen::Folder(path) => Some(path.into()),
            _ => None,
        };
        FolderAnswer { kind, folder }
    }
}

/// One request, made before it and kept by the caller to give it up.
#[napi]
pub struct FolderRequest(Arc<Request>);

#[napi]
impl FolderRequest {
    #[napi(constructor)]
    #[allow(clippy::new_without_default)]
    pub fn new() -> FolderRequest {
        FolderRequest(Request::new())
    }

    /// The dialog goes, and the answer is `canceled`.
    #[napi]
    pub fn give_up(&self) {
        self.0.give_up();
    }
}

/// JavaScript thread: asks for a folder. Settles when the person is done, however long that takes.
/// `request` serves once.
#[napi(ts_return_type = "Promise<FolderAnswer>")]
pub fn choose_folder<'a>(env: &'a Env, title: String, folder: Option<Uint8Array>, request: &FolderRequest) -> Result<Object<'a>> {
    type Resolve = Box<dyn FnOnce(Env) -> Result<FolderAnswer> + Send>;
    let (deferred, promise) = env.create_deferred::<FolderAnswer, Resolve>()?;
    let answer = move |chosen: Chosen| deferred.resolve(Box::new(move |_env| Ok(FolderAnswer::from(chosen))));
    let request = Arc::clone(&request.0);
    if request.is_given_up() {
        answer(Chosen::Canceled);
    } else if !request.begin() {
        answer(Chosen::Busy);
    } else {
        let asked = Asked { title, folder: folder.map(|folder| folder.to_vec()) };
        crate::backend().choose_folder(asked, request, Box::new(answer));
    }
    Ok(promise)
}

/// Ends the following of whether there is a dialog.
#[napi]
pub struct FolderChooserWatch(Mutex<Option<Box<dyn FnOnce() + Send>>>);

#[napi]
impl FolderChooserWatch {
    #[napi]
    pub fn stop(&self) {
        if let Some(stop) = self.0.lock().unwrap_or_else(PoisonError::into_inner).take() {
            stop();
        }
    }
}

/// JavaScript thread: tells `on_value` whether a folder dialog can be had, once and again when that
/// changes, until `stop`. The process does not wait for it to end.
#[napi]
pub fn follow_folder_chooser(on_value: Function<bool, ()>) -> Result<FolderChooserWatch> {
    let tell = on_value.build_threadsafe_function::<bool>().callee_handled::<false>().weak::<true>().build()?;
    let stop = crate::backend().follow_folder_chooser(Box::new(move |is_available| {
        let _: Status = tell.call(is_available, ThreadsafeFunctionCallMode::NonBlocking);
    }));
    Ok(FolderChooserWatch(Mutex::new(Some(stop))))
}
