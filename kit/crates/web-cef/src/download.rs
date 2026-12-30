//! Chromium's download callbacks run on its UI thread. The item's number belongs to its profile,
//! so it is looked up with its page, never used as the number on the line. Only callbacks are kept:
//! Chromium lends the item for the duration of one call.

use std::cell::{Cell, RefCell};
use std::collections::HashMap;

use cef::*;
use kit_web::line::message::ToApp;
use kit_web::serve::DOWNLOADS;

use crate::{SERVED, say, string};

struct Transfer {
    page: u32,
    item: u32,
    /// Dropping this without calling it refuses the download, with no default folder or dialog.
    before: Option<BeforeDownloadCallback>,
    stop: Option<DownloadItemCallback>,
    is_stopping: bool,
}

thread_local! {
    static NEXT: Cell<u64> = const { Cell::new(1) };
    static TRANSFERS: RefCell<HashMap<u64, Transfer>> = RefCell::default();
    /// Chromium stops reporting on an item when the browser is destroyed. These pages have already
    /// closed as far as the app is concerned.
    static CLOSING: RefCell<HashMap<u32, Browser>> = RefCell::default();
}

wrap_download_handler! {
    pub struct Handler { page: u32 }
    impl DownloadHandler {
        fn can_download(&self, _browser: Option<&mut Browser>, _url: Option<&CefString>, _method: Option<&CefString>) -> ::std::os::raw::c_int {
            i32::from(has_room())
        }

        fn on_before_download(
            &self,
            _browser: Option<&mut Browser>,
            item: Option<&mut DownloadItem>,
            suggested_name: Option<&CefString>,
            callback: Option<&mut BeforeDownloadCallback>,
        ) -> ::std::os::raw::c_int {
            let (Some(item), Some(callback)) = (item, callback) else { return 1 };
            if !has_room() || item.is_valid() == 0 || item.is_in_progress() == 0 {
                return 1;
            }
            let download = NEXT.with(|n| n.replace(n.get() + 1));
            let name = suggested_name.map(ToString::to_string).unwrap_or_default();
            let offer = ToApp::Download { page: self.page, download, address: string(&item.url()), name };
            if SERVED.get().is_some_and(|s| s.say(offer, vec![])) {
                let transfer = Transfer { page: self.page, item: item.id(), before: Some(callback.clone()), stop: None, is_stopping: false };
                TRANSFERS.with(|t| t.borrow_mut().insert(download, transfer));
            }
            1
        }

        fn on_download_updated(&self, _browser: Option<&mut Browser>, item: Option<&mut DownloadItem>, callback: Option<&mut DownloadItemCallback>) {
            let Some(item) = item.filter(|i| i.is_valid() != 0) else { return };
            let id = item.id();
            let download = TRANSFERS.with(|t| t.borrow().iter().find_map(|(n, t)| (t.page == self.page && t.item == id).then_some(*n)));
            let Some(download) = download else { return };
            if item.is_in_progress() == 0 {
                finish(download, item.is_complete() != 0);
            } else if let Some(callback) = callback {
                // A cancel can arrive before the first update.
                let stopping = TRANSFERS.with(|t| {
                    let mut all = t.borrow_mut();
                    let Some(t) = all.get_mut(&download) else { return false };
                    t.stop = Some(callback.clone());
                    t.is_stopping
                });
                if stopping {
                    callback.cancel();
                }
            }
        }
    }
}

fn has_room() -> bool {
    SERVED.get().is_some_and(|s| s.takes_downloads()) && TRANSFERS.with(|t| t.borrow().len() < DOWNLOADS)
}

pub fn save(download: u64, path: &str) {
    let before = TRANSFERS.with(|t| t.borrow_mut().get_mut(&download)?.before.take());
    if let Some(before) = before {
        before.cont(Some(&path.into()), 0);
    } else {
        // The site interrupted it before the app chose.
        say(ToApp::Downloaded { download, saved: false });
    }
}

pub fn cancel(download: u64) {
    let stop = TRANSFERS.with(|t| {
        let mut all = t.borrow_mut();
        let item = all.get_mut(&download)?;
        item.is_stopping = true;
        Some((item.before.is_some(), item.stop.clone()))
    });
    match stop {
        Some((true, _)) => finish(download, false),
        Some((false, Some(callback))) => callback.cancel(),
        _ => {}
    }
}

fn finish(download: u64, saved: bool) {
    let Some(item) = TRANSFERS.with(|t| t.borrow_mut().remove(&download)) else { return };
    if item.before.is_none() {
        say(ToApp::Downloaded { download, saved: saved && !item.is_stopping });
    }
    let page = item.page;
    drop(item);
    if !has_transfer(page) {
        let browser = CLOSING.with(|c| c.borrow().get(&page).cloned());
        if let Some(host) = browser.and_then(|b| b.host()) {
            host.close_browser(1);
        }
    }
}

fn has_transfer(page: u32) -> bool {
    TRANSFERS.with(|t| t.borrow().values().any(|v| v.page == page))
}

pub fn keep_for_save(page: u32, browser: &Browser) -> bool {
    if !has_transfer(page) {
        return false;
    }
    CLOSING.with(|c| c.borrow_mut().insert(page, browser.clone()));
    true
}

pub fn has_closing() -> bool {
    CLOSING.with(|c| !c.borrow().is_empty())
}

/// No more callbacks will come for this browser, even if Chromium had to close it early.
pub fn closed(page: u32) {
    let held = CLOSING.with(|c| c.borrow_mut().remove(&page));
    drop(held);
    let lost: Vec<_> = TRANSFERS.with(|t| t.borrow().iter().filter_map(|(n, v)| (v.page == page).then_some(*n)).collect());
    lost.into_iter().for_each(|n| finish(n, false));
}

/// The app is going away. Release all callbacks before shutting down Chromium and finish closing
/// every browser, including those whose pages are already gone.
pub fn end() {
    drop(TRANSFERS.with(|t| std::mem::take(&mut *t.borrow_mut())));
    let held: Vec<_> = CLOSING.with(|c| c.borrow().values().cloned().collect());
    held.into_iter().filter_map(|b| b.host()).for_each(|host| host.close_browser(1));
}
