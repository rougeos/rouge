//! T1729, a counting build only: who makes each call that hands work to the card. Put into a copy
//! of the Smithay sources by patch.py; nothing of it is in a build of ours.
//!
//! Off unless `ROUGE_PROBE_OUT` names a file: one line a pass there. A fence made in this pass is
//! told as not yet signaled and an older one as signaled, which is what a card does in a steady
//! run and what a painter without a card does only by chance (`ROUGE_PROBE_NATURAL` leaves it
//! alone). `ROUGE_PROBE_PLANT=1`: one fence more in every pass, to see it counted.

use std::{
    cell::RefCell,
    collections::{BTreeMap, HashMap, HashSet},
    fmt::Write as _,
    io::Write as _,
    sync::OnceLock,
};

use crate::backend::renderer::gles::ffi;

fn out() -> Option<&'static std::fs::File> {
    static OUT: OnceLock<Option<std::fs::File>> = OnceLock::new();
    OUT.get_or_init(|| std::env::var_os("ROUGE_PROBE_OUT").and_then(|p| std::fs::File::create(p).ok())).as_ref()
}

fn natural() -> bool {
    static N: OnceLock<bool> = OnceLock::new();
    *N.get_or_init(|| std::env::var_os("ROUGE_PROBE_NATURAL").is_some())
}

#[derive(Default)]
struct State {
    pass: u64,
    calls: BTreeMap<String, u32>,
    chains: HashMap<Vec<usize>, String>,
    fresh: HashSet<usize>,
    texture: u32,
    sizes: HashMap<u32, (i32, i32)>,
}

thread_local! {
    static STATE: RefCell<State> = RefCell::new(State::default());
}

/// The functions of ours and of the library's painter that lead here, the innermost first.
fn chain(ips: &[usize]) -> String {
    let mut names: Vec<String> = Vec::new();
    for &ip in ips {
        backtrace::resolve(ip as *mut _, |s| {
            let Some(name) = s.name() else { return };
            let name = format!("{name:#}");
            if name.contains("smithay::probe") || !(name.contains("rouge_compositor") || name.contains("smithay::")) {
                return;
            }
            let line = if name.contains("rouge_compositor") { s.lineno().map(|l| format!(":{l}")).unwrap_or_default() } else { String::new() };
            names.push(format!("{name}{line}"));
        });
    }
    names.truncate(12);
    names.join(" <- ")
}

pub fn call(name: &'static str) {
    if out().is_none() {
        return;
    }
    let mut ips = Vec::with_capacity(32);
    backtrace::trace(|f| {
        ips.push(f.ip() as usize);
        ips.len() < 32
    });
    STATE.with_borrow_mut(|s| {
        let chain = s.chains.entry(ips).or_insert_with_key(|ips| chain(ips)).clone();
        let size = s.sizes.get(&s.texture).map_or("?".to_owned(), |(w, h)| format!("{w}x{h}"));
        let size = if name.starts_with("glDraw") || name.ends_with("Sync") { size } else { String::new() };
        *s.calls.entry(format!("{name}|{size}|{chain}")).or_default() += 1;
    });
}

pub fn fenced(sync: usize) {
    STATE.with_borrow_mut(|s| s.fresh.insert(sync));
}

pub fn client_wait(sync: usize) -> Option<u32> {
    if out().is_none() || natural() {
        return None;
    }
    Some(STATE.with_borrow(|s| if s.fresh.contains(&sync) { ffi::TIMEOUT_EXPIRED } else { ffi::ALREADY_SIGNALED }))
}

pub fn bound(texture: u32) {
    if texture != 0 {
        STATE.with_borrow_mut(|s| s.texture = texture);
    }
}

pub fn sized(w: i32, h: i32) {
    STATE.with_borrow_mut(|s| {
        let t = s.texture;
        s.sizes.insert(t, (w, h));
    });
}

/// A pass ends here: what was called since the last end is this pass's.
pub fn boundary(gl: &ffi::Gles2) {
    let Some(mut file) = out() else { return };
    static PLANT: OnceLock<bool> = OnceLock::new();
    if *PLANT.get_or_init(|| std::env::var_os("ROUGE_PROBE_PLANT").is_some()) {
        // SAFETY: the context is current; the fence made here is let go of here.
        unsafe {
            let sync = gl.FenceSync(ffi::SYNC_GPU_COMMANDS_COMPLETE, 0);
            gl.DeleteSync(sync);
        }
    }
    STATE.with_borrow_mut(|s| {
        s.pass += 1;
        let mut line = format!("{}", s.pass);
        for (key, n) in std::mem::take(&mut s.calls) {
            let _ = write!(line, "\t{n}|{key}");
        }
        line.push('\n');
        let _ = file.write_all(line.as_bytes());
        s.fresh.clear();
    });
}
