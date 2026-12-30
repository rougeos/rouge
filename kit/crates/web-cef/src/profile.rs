//! The stores of the app's profiles: each has cookies, site data and a cache of its own, shared with no other
//! (docs/web-view.md, "Profiles"). All of it on Chromium's own thread.
//!
//! A named one is a folder in the engine's folder. It has to be directly in it: Chromium takes no other path,
//! and then keeps the store in memory with no word of it. A private one has no path, and Chromium then gives
//! each a store of its own in memory, which goes with it.

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::sync::OnceLock;

use cef::*;
use kit_web::line::message::Profile;

/// Where the engine keeps its files.
static FOLDER: OnceLock<String> = OnceLock::new();

/// One that pages are in.
struct Store {
    /// Told apart from an earlier one of the same profile, which may still say that it is ready.
    serial: u32,
    context: Option<RequestContext>,
    is_ready: bool,
    pages: usize,
    /// Pages that wait for it to be ready.
    waiting: Vec<u32>,
}

thread_local! {
    /// Never borrowed during a call into Chromium, which may call back.
    static STORES: RefCell<HashMap<Profile, Store>> = RefCell::default();
    static SERIAL: Cell<u32> = const { Cell::new(0) };
}

pub fn keeps_in(folder: &str) {
    FOLDER.set(folder.into()).ok();
}

wrap_request_context_handler! {
    struct Ready { profile: Profile, serial: u32 }
    impl RequestContextHandler {
        fn on_request_context_initialized(&self, request_context: Option<&mut RequestContext>) {
            let Some(context) = request_context else { return };
            let waiting = STORES.with(|s| {
                s.borrow_mut().get_mut(&self.profile).filter(|store| store.serial == self.serial).map(|store| {
                    store.is_ready = true;
                    std::mem::take(&mut store.waiting)
                })
            });
            waiting.into_iter().flatten().for_each(|page| crate::start(page, &mut context.clone()));
        }
    }
}

/// Counts a page into its profile, and has it started ([`crate::start`]) as soon as the store takes pages:
/// now, or later.
pub fn join(profile: &Profile, page: u32) {
    let is_there = STORES.with(|s| s.borrow_mut().get_mut(profile).map(|store| store.pages += 1).is_some());
    if !is_there {
        let serial = SERIAL.with(|s| s.replace(s.get() + 1));
        STORES.with(|s| s.borrow_mut().insert(profile.clone(), Store { serial, context: None, is_ready: false, pages: 1, waiting: Vec::new() }));
        let path = profile.name().zip(FOLDER.get()).map_or_else(String::new, |(name, folder)| format!("{folder}/profile-{name}"));
        let settings = RequestContextSettings { cache_path: CefString::from(path.as_str()), ..Default::default() };
        // It may say that it is ready before this returns.
        let context = request_context_create_context(Some(&settings), Some(&mut Ready::new(profile.clone(), serial)));
        STORES.with(|s| {
            if let Some(store) = s.borrow_mut().get_mut(profile) {
                store.context = context;
            }
        });
    }
    let now = STORES.with(|s| {
        let mut stores = s.borrow_mut();
        let store = stores.get_mut(profile)?;
        match (&store.context, store.is_ready) {
            (Some(context), true) => Some(Some(context.clone())),
            (Some(_), false) => {
                store.waiting.push(page);
                None
            }
            (None, _) => Some(None),
        }
    });
    match now {
        Some(Some(mut context)) => crate::start(page, &mut context),
        // No store, so no page: it is never put in another profile's.
        Some(None) => crate::closed(page),
        None => {}
    }
}

/// Counts in a page that one of its pages is about to open, from the moment that it may. False with no store,
/// which is no profile of a page that is there.
pub fn count(profile: &Profile) -> bool {
    STORES.with(|s| s.borrow_mut().get_mut(profile).map(|store| store.pages += 1).is_some())
}

/// Counts in one that was counted back before it came: in the store that is there by now, else in its own.
pub fn count_again(profile: &Profile, context: RequestContext) {
    STORES.with(|s| {
        let mut stores = s.borrow_mut();
        let store = stores.entry(profile.clone()).or_insert_with(|| {
            let serial = SERIAL.with(|s| s.replace(s.get() + 1));
            Store { serial, context: Some(context), is_ready: true, pages: 0, waiting: Vec::new() }
        });
        store.pages += 1;
    });
}

/// A page of it is gone. With the last one the store is let go of: a private one is gone with that, and a
/// named one stays on the disk.
pub fn leave(profile: &Profile) {
    let gone = STORES.with(|s| {
        let mut stores = s.borrow_mut();
        let store = stores.get_mut(profile)?;
        store.pages -= 1;
        (store.pages == 0).then(|| stores.remove(profile)).flatten()
    });
    // Outside the borrow.
    drop(gone);
}

/// Before Chromium shuts down.
pub fn let_go() {
    let all = STORES.with(|s| std::mem::take(&mut *s.borrow_mut()));
    drop(all);
}
