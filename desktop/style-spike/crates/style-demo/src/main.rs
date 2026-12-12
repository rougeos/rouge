//! Utility classes on Dioxus Native (Blitz).
//!
//! `rouge-style-demo [--dark] [--css FILE] [--size WxH] [--dump-html]`
//!
//! - The stylesheet is generated at build time from the class names in `src/` (build.rs,
//!   crate `kit-style`) and embedded. `--css FILE` loads another stylesheet instead (for
//!   example the Tailwind CLI's output, to compare).
//! - `--dump-html` builds the document without a window and prints its HTML, for rendering
//!   the same DOM in a browser.
//! - Dev mode: with `KIT_CSS_WATCH=DIR` set, a thread watches the sources under DIR,
//!   regenerates the stylesheet in-process when one changes, and swaps the `<style>` text.
//!   A class that was not in the stylesheet then appears without a restart.

mod screen;

use dioxus_native::prelude::*;
use dioxus_native::{Config, LogicalSize, RendererKind, WindowAttributes};
use futures_util::StreamExt;
use std::time::{Duration, Instant, SystemTime};

const KIT_CSS: &str = include_str!(concat!(env!("OUT_DIR"), "/kit.css"));

#[derive(Clone)]
struct Args {
    dark: bool,
    css: Option<String>,
}

fn main() {
    let mut args = Args { dark: false, css: None };
    let mut size = (1280.0, 960.0);
    let mut dump = false;
    let mut it = std::env::args().skip(1);
    while let Some(a) = it.next() {
        match a.as_str() {
            "--dark" => args.dark = true,
            "--css" => args.css = Some(std::fs::read_to_string(it.next().expect("--css FILE")).expect("read css")),
            "--size" => {
                let s = it.next().expect("--size WxH");
                let (w, h) = s.split_once('x').expect("WxH");
                size = (w.parse().unwrap(), h.parse().unwrap());
            }
            "--dump-html" => dump = true,
            other => panic!("unknown argument {other}"),
        }
    }
    if dump {
        return dump_html(args);
    }
    let window = WindowAttributes::default()
        .with_title("Utility classes on Blitz")
        .with_surface_size(LogicalSize::new(size.0, size.1));
    dioxus_native::launch_cfg(
        app,
        vec![Box::new(move || Box::new(args.clone()) as Box<dyn std::any::Any>)],
        vec![Box::new(RendererKind::from_env()), Box::new(Config::new().with_window_attributes(window))],
    );
}

/// Build the document headlessly and print the app's DOM as HTML (no stylesheet inside).
fn dump_html(args: Args) {
    use dioxus_native_dom::{DioxusDocument, DocumentConfig};
    let mut vdom = VirtualDom::new(body_only);
    vdom.insert_any_root_context(Box::new(args));
    let mut doc = DioxusDocument::new(vdom, DocumentConfig::default());
    doc.initial_build();
    let inner = doc.inner.borrow();
    println!("{}", inner.root_element().outer_html());
}

fn body_only() -> Element {
    let args = use_context::<Args>();
    let mut dark = use_signal(|| args.dark);
    rsx! { screen::Screen { dark: dark(), on_toggle: move |_| dark.toggle() } }
}

fn app() -> Element {
    let args = use_context::<Args>();
    let mut dark = use_signal(|| args.dark);
    let mut css = use_signal(|| args.css.clone().unwrap_or_else(|| KIT_CSS.to_string()));

    // Dev mode: regenerate the stylesheet in-process when a source changes.
    use_hook(|| {
        let Ok(dir) = std::env::var("KIT_CSS_WATCH") else { return };
        let (tx, mut rx) = futures_channel::mpsc::unbounded::<String>();
        std::thread::spawn(move || {
            let dir = std::path::PathBuf::from(dir);
            let mut last = newest_mtime(&dir);
            loop {
                std::thread::sleep(Duration::from_millis(50));
                let m = newest_mtime(&dir);
                if m > last {
                    last = m;
                    let t = Instant::now();
                    let new = kit_style::generate_for_dir(&dir);
                    eprintln!("kit-style: regenerated {} bytes in {:?}", new.len(), t.elapsed());
                    if tx.unbounded_send(new).is_err() {
                        return;
                    }
                }
            }
        });
        spawn(async move {
            while let Some(new) = rx.next().await {
                if *css.peek() != new {
                    css.set(new);
                }
            }
        });
    });

    // A plain <style> element in the tree, not `document::Style`: the latter is inserted
    // into <head> once and does not follow later changes of its text, so a regenerated
    // stylesheet never reached the screen. A normal element's text change does.
    rsx! {
        style { {css()} }
        screen::Screen { dark: dark(), on_toggle: move |_| dark.toggle() }
    }
}

fn newest_mtime(dir: &std::path::Path) -> SystemTime {
    kit_style::read_sources(dir)
        .iter()
        .filter_map(|(p, _)| std::fs::metadata(p).and_then(|m| m.modified()).ok())
        .max()
        .unwrap_or(SystemTime::UNIX_EPOCH)
}
