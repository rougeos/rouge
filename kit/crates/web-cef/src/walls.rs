//! Whether the engine can shut its pages in here, on Linux, and what is told where it cannot
//! (`docs/web-view.md`, "What shuts a page in").

use std::collections::HashMap;
use std::path::Path;
use std::process::{Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use kit_web::line::message::{Cause, Ended, Life, ToApp, ToEngine};
use kit_web::serve::Served;

pub enum Walls {
    /// Chromium shuts each page's process in.
    Up,
    /// A development run on a system that gives Chromium no way: pages run open, and that is said.
    Down,
    /// In a package with no way: no page is shown, and each is told why.
    None(&'static str),
}

/// What a page of an engine with no way is told.
const REFUSED: &str = "this package gives the web engine no way to shut pages in, so it shows none";
/// What a page is told when the helper is there and Flatpak does not give it the smaller sandbox.
const DENIED: &str = "the web engine could not get a smaller sandbox to shut pages in, so it shows none";
const UPDATED: &str = "the web engine was updated while this app was open: restart the app; until then it cannot shut pages in";

/// How long the smaller sandbox may take. The framework waits 5 s for the engine's first word
/// (`kit_web::engine::ANSWER`).
const TRIES_FOR: Duration = Duration::from_secs(4);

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
        if unsafe { libc::access(helper.as_ptr(), libc::X_OK) } != 0 {
            return Walls::None(REFUSED);
        }
        // Flatpak starts a smaller sandbox with the newest of an extension's files, not with this app's.
        let beside = Path::new(beside);
        if beside.join(".updated").exists() || beside.parent().is_some_and(|p| p.join(".updated").exists()) {
            return Walls::None(UPDATED);
        }
        return if has_smaller_sandbox() { Walls::Up } else { Walls::None(DENIED) };
    }
    // Chromium does not start as root with its walls on.
    // SAFETY: no arguments.
    let is_root = unsafe { libc::geteuid() } == 0;
    let is_told_off = flags.split_whitespace().any(|f| f.trim_start_matches("--") == "no-sandbox");
    if is_root || is_told_off || !has_namespaces() { Walls::Down } else { Walls::Up }
}

/// Whether Flatpak gives a smaller sandbox that holds this very program. Without it Chromium, which asks only
/// whether a helper is there, waits for a process that never comes, and a page stays empty with nothing said.
fn has_smaller_sandbox() -> bool {
    let Ok(program) = std::env::current_exe() else { return false };
    let mut ask = Command::new("flatpak-spawn");
    ask.args(["--sandbox", "--no-network", "--watch-bus", "/usr/bin/test", "-x"]).arg(program);
    // The helper's own libraries are for Chromium's processes, not for this one.
    ask.env_remove("LD_PRELOAD").stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
    let Ok(mut child) = ask.spawn() else { return false };
    let end = Instant::now() + TRIES_FOR;
    loop {
        match child.try_wait() {
            Ok(Some(status)) => return status.success(),
            Ok(None) if Instant::now() < end => thread::sleep(Duration::from_millis(5)),
            _ => {
                child.kill().ok();
                child.wait().ok();
                return false;
            }
        }
    }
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
pub fn refuse(served: &Served, why: &str) {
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
            served.say(ToApp::LoadFailed { page, address: address.clone(), reason: why.into() }, vec![]);
        }
        thread::park();
    }
}
