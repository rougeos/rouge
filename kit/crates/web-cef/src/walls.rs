//! Whether the engine can shut its pages in here, on Linux, and what is told where it cannot
//! (`docs/web-view.md`, "What shuts a page in").

use std::collections::HashMap;
use std::path::Path;
use std::thread;

use kit_web::line::message::{Cause, Ended, Life, ToApp, ToEngine};
use kit_web::serve::Served;

pub enum Walls {
    /// Chromium shuts each page's process in.
    Up,
    /// A development run on a system that gives Chromium no way: pages run open, and that is said.
    Down,
    /// In a package with no way: no page is shown.
    None,
}

/// What a page of an engine with no way is told.
const REFUSED: &str = "this package gives the web engine no way to shut pages in, so it shows none";

/// Whether this is an app's package.
pub fn is_packaged() -> bool {
    Path::new("/.flatpak-info").exists()
}

/// `beside` is the engine's own folder, `flags` the trial's switches.
pub fn look(beside: &str, flags: &str) -> Walls {
    if is_packaged() {
        // Flatpak gives nothing inside it a namespace, so Chromium has one way left: a helper where its own
        // setuid program would be. This is the question that Chromium itself asks about it.
        let helper = std::ffi::CString::new(format!("{beside}/chrome-sandbox")).unwrap_or_default();
        // SAFETY: a path that ends in a null.
        return if unsafe { libc::access(helper.as_ptr(), libc::X_OK) } == 0 { Walls::Up } else { Walls::None };
    }
    // Chromium does not start as root with its walls on.
    // SAFETY: no arguments.
    let is_root = unsafe { libc::geteuid() } == 0;
    let is_told_off = flags.split_whitespace().any(|f| f.trim_start_matches("--") == "no-sandbox");
    if is_root || is_told_off || !has_namespaces() { Walls::Down } else { Walls::Up }
}

/// Whether a process of ours may make namespaces, as Chromium does: one for users, and others inside it. Some
/// systems allow the first and refuse the rest.
fn has_namespaces() -> bool {
    // SAFETY: the copy makes two system calls and ends; then it is waited for.
    unsafe {
        match libc::fork() {
            0 => libc::_exit(i32::from(libc::unshare(libc::CLONE_NEWUSER) != 0 || libc::unshare(libc::CLONE_NEWPID | libc::CLONE_NEWNET) != 0)),
            -1 => false,
            copy => {
                let mut status = 0;
                libc::waitpid(copy, &raw mut status, 0) == copy && libc::WIFEXITED(status) && libc::WEXITSTATUS(status) == 0
            }
        }
    }
}

/// The engine's whole life where it shows no page: Chromium is never started. Whoever woke this thread has
/// something for it.
pub fn refuse(served: &Served) {
    let mut addresses = HashMap::new();
    served.hello(vec![]);
    loop {
        for message in served.hear() {
            let page = match message {
                ToEngine::NewPage { page, address, .. } | ToEngine::Go { page, address } => {
                    addresses.insert(page, address);
                    page
                }
                ToEngine::Do { page, .. } => page,
                ToEngine::Close { page } => {
                    addresses.remove(&page);
                    served.say(ToApp::Closed { page }, vec![]);
                    continue;
                }
                ToEngine::StillThere { mark } => {
                    served.say(ToApp::Here { mark }, vec![]);
                    continue;
                }
                ToEngine::End => return,
                _ => continue,
            };
            let Some(address) = addresses.get(&page) else { continue };
            let ended = Some(Ended { cause: Cause::DidNotStart, code: 0 });
            served.say(ToApp::State { page, life: Life::Crashed, address: None, title: String::new(), loading: false, can_back: false, can_forward: false, ended }, vec![]);
            served.say(ToApp::LoadFailed { page, address: address.clone(), reason: REFUSED.into() }, vec![]);
        }
        thread::park();
    }
}
