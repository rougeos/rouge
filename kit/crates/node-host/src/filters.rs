//! The names of a folder against the filters of a file dialog, for JavaScript (`@rouge-kit/apps`,
//! packages/apps/README.md) over `kit_core::filters`. Each match runs on a thread of its own; its promise
//! settles on the JavaScript thread that asked.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use kit_core::app_kinds::AppKinds;
use kit_core::apps::Places;
use kit_core::filters::{self, Filter};
use kit_core::opens::MimeDb;
use napi::Env;
use napi::bindgen_prelude::*;
use napi_derive::napi;

/// One filter: MIME types and patterns.
#[napi(object)]
pub struct NameFilter {
    pub kinds: Vec<String>,
    pub patterns: Vec<String>,
}

/// Gives a match up. Made before it and kept by the caller.
#[napi]
#[derive(Default)]
pub struct MatchCancel(Arc<AtomicBool>);

#[napi]
impl MatchCancel {
    #[napi(constructor)]
    pub fn new() -> MatchCancel {
        MatchCancel::default()
    }

    #[napi]
    pub fn cancel(&self) {
        self.0.store(true, Ordering::Relaxed);
    }
}

/// JavaScript thread: matches the `count` names of `names`, each ended by a zero byte, against `filters`. The
/// bits of `filters::match_names`; null once given up.
#[napi(ts_return_type = "Promise<Uint8Array | null>")]
pub fn match_filters<'a>(env: &'a Env, names: Uint8Array, count: u32, filters: Vec<NameFilter>, cancel: &MatchCancel) -> Result<Object<'a>> {
    let names = names.to_vec();
    if names.iter().filter(|&&b| b == 0).count() != count as usize || names.last().is_some_and(|&b| b != 0) {
        return Err(Error::from_reason("a file's name holds a zero byte"));
    }
    let filters: Vec<Filter> = filters.into_iter().map(|f| Filter { kinds: f.kinds, patterns: f.patterns }).collect();
    let (places, is_canceled) = (Places::from_env(), cancel.0.clone());
    let (deferred, promise) = env.create_deferred::<Option<Uint8Array>, _>()?;
    std::thread::Builder::new().name("kit-filter".into()).spawn(move || {
        let each = names.split_inclusive(|&b| b == 0).map(|name| &name[..name.len() - 1]);
        let mime = || MimeDb::read(&places.mime).unwrap_or_default();
        let bits = filters::match_names(each, &filters, mime, |db| AppKinds::ask(&places, db), &is_canceled);
        deferred.resolve(move |_env| Ok(bits.map(Uint8Array::from)));
    })?;
    Ok(promise)
}
