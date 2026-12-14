//! The proof demo, on Day 0.8.3 with the GTK 4 backend. One binary; `DEMO_SCREEN` picks the
//! screen: basics, tasks, big, text, visual, panel.
use std::rc::Rc;
use std::sync::atomic::Ordering;

use day::prelude::*;
use day::reactive::{Effect, Memo};

pub mod data;
#[cfg(feature = "gtk")]
mod native;

use data::{Db, QUERY_RUNS, ROW_BINDINGS_RUN, Task};

day::resources!();

pub fn window_options() -> WindowOptions {
    let mut options = res::window_options();
    options.title_fn = Some(|| res::str::app_title().format());
    if screen() == "panel" {
        options.chrome = day::WindowChrome::Frameless;
        options = options.size(1920.0, 44.0);
    }
    options
}

/// A Day GTK app takes its GApplication id from `DAY_APP_ID` at run time (the `day` CLI sets
/// it), else a fixed default shared by every Day app, and GApplication is single-instance per
/// id. The benchmark starts several instances, so each gets its own id.
pub fn bench_app_id() {
    if std::env::var_os("DAY_APP_ID").is_none() {
        if let Ok(name) = std::env::var("KIT_AGENT_NAME") {
            let clean: String = name
                .chars()
                .map(|c| if c.is_ascii_alphanumeric() { c } else { '_' })
                .collect();
            // SAFETY: called first thing in main, before any thread exists.
            unsafe { std::env::set_var("DAY_APP_ID", format!("dev.spike.day.i{clean}")) };
        }
    }
}

fn screen() -> String {
    std::env::var("DEMO_SCREEN").unwrap_or_else(|_| "basics".into())
}

pub fn root() -> AnyPiece {
    match screen().as_str() {
        "tasks" => tasks_screen().any(),
        "big" => big_screen().any(),
        "text" => text_screen().any(),
        "visual" => visual_screen().any(),
        "panel" => panel_screen().any(),
        _ => basics_screen().any(),
    }
}

// ---------------------------------------------------------------------------------------------
// 2. Basics: a counter, a text field, derived state, an async load, a list.

fn basics_screen() -> impl Piece {
    let count = Signal::new(0i64);
    let name = Signal::new(String::new());
    let upper = Memo::new(move || name.with(|s| s.to_uppercase()));
    let loaded: Signal<Option<String>> = Signal::new(None);
    let loading = Signal::new(false);
    let fruits = [
        "Apple", "Apricot", "Banana", "Blueberry", "Cherry", "Date", "Fig", "Grape", "Kiwi",
        "Lemon", "Mango", "Orange", "Peach", "Pear", "Plum",
    ];
    column((
        label(res::str::counter_value(count))
            .font(Font::Title)
            .id(id!(counter)),
        expose(
            button(res::str::increment())
                .action(move || count.update(|c| *c += 1))
                .id(id!(increment)),
            "increment",
        ),
        text_field(name).placeholder("Your name").id(id!(name)),
        label(move || {
            format!(
                "{} characters; upper case: {}",
                name.with(|s| s.chars().count()),
                upper.get()
            )
        })
        .id(id!(derived)),
        label(res::str::greeting(name)).id(id!(greeting)),
        row((
            button("Load")
                .action(move || {
                    loading.set(true);
                    day::task(async move {
                        day::sleep(700).await;
                        loaded.set(Some("Loaded 3 items after 700 ms".into()));
                        loading.set(false);
                    });
                })
                .id(id!(load)),
            label(move || {
                if loading.get() {
                    "Loading…".to_string()
                } else {
                    loaded.get().unwrap_or_else(|| "Not loaded".into())
                }
            })
            .id(id!(load_status)),
        ))
        .spacing(Space::M),
        each(
            items(
                move || {
                    let f = name.with(|s| s.to_lowercase());
                    fruits
                        .iter()
                        .filter(|x| x.to_lowercase().contains(&f))
                        .map(|x| x.to_string())
                        .collect::<Vec<_>>()
                },
                |s: &String| s.clone(),
            ),
            |slot| label(move || slot.get()).id_of(move || id!(fruit, slot.key())),
        ),
    ))
    .spacing(Space::M)
    .align(HAlign::Leading)
    .padding(Space::L)
}

/// Copy a Day id to the AT-SPI accessible id, through a tweak (see native::expose_id).
fn expose<P: Piece + 'static>(p: P, id: &'static str) -> AnyPiece {
    #[cfg(feature = "gtk")]
    return p.tweak(day_toolkit_gtk::gtk(move |w, _| native::expose_id(w, id))).any();
    #[cfg(not(feature = "gtk"))]
    p.any()
}

// ---------------------------------------------------------------------------------------------
// 3. The SQLite task list (specs/10-reactive-data.md).

fn tasks_screen() -> impl Piece {
    let path = std::env::var("APP_DB").unwrap_or_else(|_| "tasks.db".into());
    let db = Db::open(&path);
    let draft = Signal::new(String::new());
    let filter = Signal::new(String::new());
    let tasks = db.live_tasks(move || filter.get());
    let left = Memo::new(move || tasks.with(|t| t.0.iter().filter(|t| !t.done).count() as i64));
    if std::env::var_os("DEMO_TRACE").is_some() {
        Effect::new(move || {
            let n = tasks.with(|t| t.0.len());
            day::task(async move {
                day::sleep(50).await;
                eprintln!(
                    "trace rows={n} query_runs={} row_label_bindings={}",
                    QUERY_RUNS.load(Ordering::Relaxed),
                    ROW_BINDINGS_RUN.load(Ordering::Relaxed)
                );
            });
        });
    }
    let add_db = db.clone();
    let add = move || {
        let t = draft.get_untracked();
        if !t.trim().is_empty() {
            add_db.add_task(t.trim());
            draft.set(String::new());
        }
    };
    let add2 = add.clone();
    column((
        row((
            text_field(draft)
                .placeholder("New task")
                .on_submit(move || add2())
                .id(id!(new_task))
                .grow(Dimension::Width),
            button(res::str::add_task()).action(add).id(id!(add_task)),
        ))
        .spacing(Space::S),
        text_field(filter).placeholder("Filter").id(id!(filter)),
        label(move || res::str::tasks_left(left.get()).format()).id(id!(tasks_left)),
        list(
            items(move || tasks.with(|t| t.0.as_ref().clone()), |t: &Rc<Task>| t.id),
            move |slot| task_row(db.clone(), slot),
        )
        .id(id!(task_list))
        .grow(Dimension::Height),
    ))
    .spacing(Space::S)
    .padding(Space::M)
}

fn task_row(db: Rc<Db>, slot: ItemSlot<Rc<Task>, i64>) -> impl Piece {
    let d1 = db.clone();
    row((
        button(move || if slot.field(|t| t.done) { "Done" } else { "To do" })
            .action(move || d1.toggle_task(slot.key()))
            .id_of(move || id!(task_toggle, slot.key())),
        label(move || {
            ROW_BINDINGS_RUN.fetch_add(1, Ordering::Relaxed);
            slot.field(|t| t.title.clone())
        })
        .id_of(move || id!(task_title, slot.key()))
        .grow(Dimension::Width),
        button("Delete")
            .action(move || db.delete_task(slot.key()))
            .id_of(move || id!(task_delete, slot.key())),
    ))
    .spacing(Space::S)
}

// ---------------------------------------------------------------------------------------------
// 3b. 10,000 rows through the recycling list.

fn big_screen() -> impl Piece {
    let n: u32 = std::env::var("DEMO_ROWS").ok().and_then(|s| s.parse().ok()).unwrap_or(10_000);
    column((
        label(format!("{n} rows, recycled by GtkListView")).id(id!(big_title)),
        list(items(move || (0..n).collect::<Vec<u32>>(), |i: &u32| *i), |slot| {
            label(move || format!("Row number {}", slot.get() + 1))
                .id_of(move || id!(big_row, slot.key()))
        })
        .id(id!(big_list))
        .grow(Dimension::Height),
    ))
    .padding(Space::M)
}

// ---------------------------------------------------------------------------------------------
// 6. Text.

const SAMPLES: [(&str, &str); 10] = [
    ("Latin", "The quick brown fox jumps over the lazy dog"),
    ("Arabic", "مرحبا بالعالم، هذا نص عربي"),
    ("Hebrew", "שלום עולם, זה טקסט בעברית"),
    ("Mixed", "Rouge 2.0 هو نظام تشغيل جديد (new OS) עם עברית"),
    ("Chinese", "你好，世界。这是中文文本。"),
    ("Japanese", "こんにちは世界、日本語のテキスト"),
    ("Korean", "안녕하세요 세계, 가나다라 한국어"),
    ("Devanagari", "नमस्ते दुनिया, यह हिन्दी पाठ है"),
    ("Thai", "สวัสดีชาวโลก นี่คือข้อความภาษาไทย"),
    ("Emoji", "Emoji: 😀 🎉 👩‍💻 🏳️‍🌈 🇫🇷"),
];

fn text_screen() -> impl Piece {
    let rtl = Signal::new("مرحبا بالعالم".to_string());
    let ltr = Signal::new(String::new());
    let name = Signal::new("سارة".to_string());
    column((
        column(
            SAMPLES
                .iter()
                .map(|(k, v)| {
                    row((label(*k).width(110.0), label(*v).id(id!(sample, *k))))
                        .spacing(Space::M)
                        .any()
                })
                .collect::<Vec<_>>(),
        )
        .spacing(Space::S)
        .align(HAlign::Leading),
        text_field(rtl)
            .layout_direction(LayoutDirection::Rtl)
            .id(id!(rtl_field)),
        text_field(ltr).placeholder("Type here (input method)").id(id!(ime_field)),
        label(res::str::greeting(name)).id(id!(localized)),
        label(res::str::tasks_left(3)).id(id!(plural3)),
        label(res::str::tasks_left(11)).id(id!(plural11)),
    ))
    .spacing(Space::M)
    .align(HAlign::Leading)
    .padding(Space::L)
}

// ---------------------------------------------------------------------------------------------
// 8. Visuals with our own look.

fn visual_screen() -> impl Piece {
    let shown = Signal::new(true);
    let spin = Signal::new(false);
    if std::env::var("DEMO_ANIM").as_deref() != Ok("0") {
        day::task(async move {
            day::sleep(300).await;
            spin.set(true);
        });
    }
    let glass = label("Translucent panel: is what is behind it blurred?")
        .padding(Space::L)
        .surface(
            Surface::new()
                .fill(Color::rgba(1.0, 1.0, 1.0, 0.35))
                .corner_radius(Radius::L),
        )
        .id(id!(glass));
    #[cfg(feature = "gtk")]
    let glass = glass.tweak(day_toolkit_gtk::gtk(|w, class| native::glass(w, class)));
    let wide = Signal::new(false);
    let glass_area = zstack((
        row((
            label("Stripes").font(Font::LargeTitle).id(id!(behind)),
            rectangle().fill(Color::hex(0x111827)).frame(24.0, 120.0),
            rectangle().fill(Color::hex(0xFDE047)).frame(24.0, 120.0),
            rectangle().fill(Color::hex(0x111827)).frame(24.0, 120.0),
        ))
        .spacing(Space::M),
        glass,
    ));
    zstack((
        rectangle().fill(LinearGradient::vertical(Color::hex(0x6366F1), Color::hex(0xEC4899))),
        column((
            label("A card with a large soft shadow")
                .padding(Space::XL)
                .surface(
                    Surface::new()
                        .fill(Color::WHITE)
                        .corner_radius(Radius::XL)
                        .shadow(Shadow::new(Color::rgba(0.0, 0.0, 0.0, 0.35), 48.0).offset(0.0, 18.0)),
                )
                .id(id!(card)),
            row((
                button("Toggle")
                    .action(move || shown.update(|s| *s = !*s))
                    .id(id!(toggle_box)),
                rectangle()
                    .fill(Color::hex(0xF59E0B))
                    .frame(80.0, 80.0)
                    .corner_radius(16.0)
                    .opacity(move || if shown.get() { 1.0 } else { 0.15 })
                    .scale(move || if shown.get() { 1.0 } else { 0.6 })
                    .animation(AnimSpec::spring(0.45, 0.7))
                    .id(id!(transition_box)),
                rectangle()
                    .fill(Color::hex(0x10B981))
                    .frame(60.0, 60.0)
                    .corner_radius(12.0)
                    .rotation(move || Angle::deg(if spin.get() { 360.0 } else { 0.0 }))
                    .animation(AnimSpec::linear(1500).repeat_forever(false))
                    .id(id!(spinner_box)),
            ))
            .spacing(Space::XL),
            // Layout animation: the frame itself animates (with_animation, explicit form), and
            // the fill colour animates with it.
            row((
                button("Resize")
                    .action(move || {
                        with_animation(AnimSpec::spring(0.5, 0.6), || wide.update(|w| *w = !*w))
                    })
                    .id(id!(resize_box)),
                rectangle()
                    .frame(move || if wide.get() { 260.0 } else { 80.0 }, 40.0)
                    .corner_radius(20.0)
                    .background(move || if wide.get() { Color::hex(0x22D3EE) } else { Color::hex(0xF472B6) })
                    .id(id!(layout_box)),
            ))
            .spacing(Space::XL),
            glass_area,
        ))
        .spacing(Space::XL)
        .padding(Space::XL),
    ))
}

// ---------------------------------------------------------------------------------------------
// 7. A panel anchored to a screen edge through layer-shell, set up from a tweak.

fn panel_screen() -> impl Piece {
    let ticks = Signal::new(0u64);
    let title = label("Panel through gtk4-layer-shell").id(id!(panel_title));
    #[cfg(feature = "gtk")]
    let title = title.tweak(day_toolkit_gtk::gtk(|w, _| native::layer_shell(w)));
    let p = row((
        title,
        spacer(),
        button("Button").action(move || ticks.update(|t| *t += 1)).id(id!(panel_button)),
        label(move || format!("clicked {}", ticks.get())).id(id!(panel_clicks)),
    ))
    .spacing(Space::M)
    .padding(Space::S);
    p
}
