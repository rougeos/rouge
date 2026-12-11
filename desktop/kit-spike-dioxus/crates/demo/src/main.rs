//! Dioxus Native demo for the UI framework comparison.
//!
//! `rouge-dx-demo [--renderer gpu|cpu] [--db PATH] [--tab NAME]`
//! The renderer can also come from `ROUGE_RENDERER`.

mod basics;
mod model;
mod tasks;
mod text;
mod visual;

use dioxus_native::prelude::*;
use dioxus_native::{Config, DioxusNativeWindowRenderer, LogicalSize, RendererKind, WindowAttributes};
use livedb::{use_livedb_provider, use_query_one};

const CSS: &str = include_str!("style.css");

#[derive(Clone)]
struct Args {
    db: String,
    tab: Option<String>,
}

fn main() {
    let mut renderer = RendererKind::from_env();
    let mut db = std::env::var("ROUGE_DB").unwrap_or_else(|_| "/tmp/rouge-dx-demo.sqlite".into());
    let mut tab = None;
    let mut size = (1280.0, 800.0);
    let mut it = std::env::args().skip(1);
    while let Some(a) = it.next() {
        match a.as_str() {
            "--renderer" => {
                renderer = match it.next().as_deref() {
                    Some("cpu") => RendererKind::Cpu,
                    _ => RendererKind::Gpu,
                }
            }
            "--db" => db = it.next().expect("--db PATH"),
            "--tab" => tab = it.next(),
            "--size" => {
                let s = it.next().expect("--size WxH");
                let (w, h) = s.split_once('x').expect("WxH");
                size = (w.parse().unwrap(), h.parse().unwrap());
            }
            other => panic!("unknown argument {other}"),
        }
    }
    eprintln!("renderer: {renderer:?}, db: {db}");
    let args = Args { db, tab };
    let window = WindowAttributes::default()
        .with_title("Dioxus Native spike")
        .with_surface_size(LogicalSize::new(size.0, size.1));
    dioxus_native::launch_cfg(
        app,
        vec![Box::new(move || Box::new(args.clone()) as Box<dyn std::any::Any>)],
        vec![Box::new(renderer), Box::new(Config::new().with_window_attributes(window))],
    );
}

fn app() -> Element {
    let args = use_context::<Args>();
    let db = use_livedb_provider(|| {
        let db = model::open(&args.db);
        if let Some(tab) = &args.tab {
            model::set_tab(&db, tab);
        }
        db
    });
    let ui = use_query_one(Some(model::ui_query())).expect("ui_state row");
    let renderer = try_consume_context::<DioxusNativeWindowRenderer>()
        .map(|r| format!("{:?}", r.kind()))
        .unwrap_or_default();

    let tabs = [
        ("basics", "Basics"),
        ("tasks", "Tasks (SQLite)"),
        ("big", "10,000 rows"),
        ("text", "Text & i18n"),
        ("visual", "Visual"),
    ];
    rsx! {
        document::Style { {CSS} }
        div { class: "shell",
            nav { class: "sidebar", aria_label: "Sections",
                div { class: "brand", "Dioxus Native" }
                for (key, label) in tabs {
                    button {
                        key: "{key}",
                        id: "tab-{key}",
                        class: if ui.tab == key { "nav active" } else { "nav" },
                        onclick: {
                            let db = db.clone();
                            move |_| model::set_tab(&db, key)
                        },
                        "{label}"
                    }
                }
                div { class: "renderer", "Renderer: {renderer}" }
            }
            main { class: "content",
                match ui.tab.as_str() {
                    "tasks" => rsx! { tasks::TasksScreen {} },
                    "big" => rsx! { tasks::BigList {} },
                    "text" => rsx! { text::TextScreen {} },
                    "visual" => rsx! { visual::VisualScreen {} },
                    _ => rsx! { basics::Basics {} },
                }
            }
        }
    }
}
