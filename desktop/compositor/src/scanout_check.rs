//! What the check of scanout.rs needs of the compositor (test/scanout-check.py), in no build but
//! its own (Cargo.toml, `scanout-check`). It writes a line when a frame is handed to the card and
//! when it is on the screen, with what lay over the advised window then, and takes three orders
//! from the environment: `ROUGE_SCANOUT_CHECK_CARD_NODE` (a software device stands for one with a
//! render node, the card's), `..._UNTOLD` (no picture's device is told to the library),
//! `..._FAULT` (the first frame with something over the window is handed on without it),
//! `..._NO_ASK` (the app's way is open whoever is in front), `..._REFUSE=FILE` (with the file
//! there, the next picture's commit fails, and it is removed) and `..._REMADE=FILE` (the same way,
//! the advice is made anew, as at a session's return). `..._SEE` is for test/screens-check.py: a
//! line for each frame handed to a screen, with how much of it is not the lock cover's plain color.

use std::{path::Path, time::Duration};

use smithay::{
    backend::renderer::{element::{Element, Id}, utils::with_renderer_surface_state},
    desktop::{PopupManager, layer_map_for_output},
    wayland::shell::wlr_layer::Layer,
};

use crate::state::Comp;

pub fn is_set(order: &str) -> bool {
    std::env::var_os(format!("ROUGE_SCANOUT_CHECK_{order}")).is_some()
}

/// A frame for the screen `name`, as it is handed over: the part of its pixels, in a hundred,
/// that are not the cover's color (the padlock and the field are a few), and whether "locked"
/// is said then.
pub fn seen(name: &str, said: bool, rgba: Result<Vec<u8>, String>) {
    let cover = crate::lock::COLOR.map(|c| (c * 255.0).round() as u8);
    match rgba {
        Ok(rgba) => {
            let (pixels, _) = rgba.as_chunks::<4>();
            let other = pixels.iter().filter(|p| (0..3).any(|k| p[k].abs_diff(cover[k]) > 3)).count();
            eprintln!("SEEN {name} other={} said={}", other * 100 / pixels.len().max(1), u8::from(said));
        }
        Err(e) => eprintln!("SEEN {name} unread: {e}"),
    }
}

#[derive(Default)]
pub struct Check {
    n: u64,
    /// What lies over the advised window in this pass, by what the compositor has mapped and not
    /// by what the frame was made of.
    over: Vec<String>,
    was_over: bool,
    /// Which of the app's commits is its picture now.
    commit: String,
    /// The element of the advised window's own surface.
    root: Option<Id>,
}

impl Check {
    /// The fault: whatever is above the window left out of the first frame that has something
    /// over it.
    pub fn fault<E: Element>(&mut self, elems: &mut Vec<E>) {
        let first = !self.over.is_empty() && !self.was_over;
        self.was_over = !self.over.is_empty();
        if first
            && is_set("FAULT")
            && let Some(at) = elems.iter().position(|e| Some(e.id()) == self.root.as_ref())
        {
            eprintln!("the check's fault: {at} elements left out");
            elems.drain(..at);
        }
    }

    /// A frame is at the card; true: its commit is to count as refused.
    pub fn queued(&mut self, direct: bool) -> bool {
        self.n += 1;
        let refuse = direct
            && std::env::var_os("ROUGE_SCANOUT_CHECK_REFUSE").is_some_and(|f| Path::new(&f).exists() && std::fs::remove_file(f).is_ok());
        let how = if refuse { "refused" } else { "queued" };
        eprintln!("SCAN {how} n={} direct={} over={} commit={}", self.n, u8::from(direct), self.over.join("+"), self.commit);
        refuse
    }

    pub fn shown(&mut self, at: Duration) {
        eprintln!("SCAN shown n={} t={:.6}", self.n, at.as_secs_f64());
    }
}

impl Comp {
    pub fn scanout_check_pass(&mut self) {
        let mut over = Vec::new();
        if self.lock.cover(self.scale(self.main_screen())).is_some() {
            over.push("cover".to_string());
        }
        for output in self.space.outputs() {
            for layer in layer_map_for_output(output).layers() {
                let drawn = with_renderer_surface_state(layer.wl_surface(), |s| s.buffer().is_some()).unwrap_or(false);
                if drawn && matches!(layer.layer(), Layer::Top | Layer::Overlay) {
                    over.push(format!("layer:{}", layer.namespace()));
                }
            }
        }
        let mut commit = String::new();
        if let Some(window) = self.scanout_told()
            && let Some(tl) = window.toplevel()
        {
            let root = tl.wl_surface();
            self.scanout.check.root = Some(Id::from_wayland_resource(root));
            if PopupManager::popups_for_surface(root).any(|(p, _)| with_renderer_surface_state(p.wl_surface(), |s| s.buffer().is_some()).unwrap_or(false)) {
                over.push("popup".to_string());
            }
            if self.windows_in_sight().next_back() != Some(&window) {
                over.push("window".to_string());
            }
            commit = with_renderer_surface_state(root, |s| format!("{:?}", s.current_commit())).unwrap_or_default().replace(' ', "");
        }
        if std::env::var_os("ROUGE_SCANOUT_CHECK_REMADE").is_some_and(|f| std::fs::remove_file(f).is_ok()) {
            self.scanout.screen_changed();
        }
        self.scanout.check.over = over;
        self.scanout.check.commit = commit;
    }
}
