//! The spike's demo app: basics, the SQLite task list, text and visuals, in one window.
//!
//! Environment:
//!   SPIKE_DB=path       task database (default: $XDG_RUNTIME_DIR/gpui-spike-tasks.db)
//!   SPIKE_TAB=name      basics | tasks | text | visuals (otherwise read from the database)
//!   SPIKE_SEED=N        insert N tasks at start if the table is empty
//!   SPIKE_BENCH=1       print frames per second and CPU use every 2 s to stderr
//!   SPIKE_ANIMATE=1     start the visuals animation looping
use std::cell::Cell;
use std::f32::consts::PI;
use std::rc::Rc;
use std::time::{Duration, Instant};

use gpui::{
    Animation, AnimationExt, App, Bounds, BoxShadow, Context, Entity, FontWeight, Hsla, Role, SharedString, Window, WindowBounds,
    WindowOptions, canvas, div, hsla, linear_color_stop, linear_gradient, point, prelude::*, px, rgb, rgba, size, uniform_list,
};
use gpui_platform::application;
use gpui_spike::kit::{self, TextField};
use gpui_spike::livedb::{self, use_query};
use gpui_spike::tasks::{self, TasksScreen, ui_state};
use rusqlite::types::Value;

const TABS: &[(&str, &str)] = &[("basics", "Basics"), ("tasks", "Tasks"), ("text", "Text"), ("visuals", "Visuals")];

struct Demo {
    count: u32,
    name: Entity<TextField>,
    notes: Entity<TextField>,
    bidi: Entity<TextField>,
    tasks: Entity<TasksScreen>,
    expanded: bool,
    anim_gen: usize,
    looping: bool,
    frames: Rc<Cell<u64>>,
}

impl Demo {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let name = cx.new(|cx| TextField::new(cx, "basics.name", "Your name", false).with_placeholder("Type your name"));
        let notes = cx.new(|cx| TextField::new(cx, "basics.notes", "Notes", true).with_placeholder("Several lines of notes…"));
        let bidi = cx.new(|cx| TextField::new(cx, "text.bidi", "Mixed direction text", true).with_text("abc אבג 123 def\nمرحبا hello عالم"));
        // Re-render when a field changes (the label echoes it).
        cx.observe(&name, |_, _, cx| cx.notify()).detach();
        let _ = window;
        Demo {
            count: 0,
            name,
            notes,
            bidi,
            tasks: cx.new(|_| TasksScreen),
            expanded: false,
            anim_gen: 0,
            looping: std::env::var("SPIKE_ANIMATE").is_ok(),
            frames: Rc::new(Cell::new(0)),
        }
    }
}

fn set_tab(cx: &mut App, tab: &str) {
    livedb::write(cx, |tx| tx.upsert("ui_state", "key", &[("key", Value::Text("tab".into())), ("value", Value::Text(tab.into()))])).unwrap();
}

impl Render for Demo {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // The open tab is UI state, so it lives in the database and is read live.
        let tab_row = use_query(window, cx, "tab", Some(ui_state("tab")));
        let tab = tab_row.first().map(|r| r.value.clone()).unwrap_or_else(|| "basics".into());
        let frames = self.frames.clone();

        let mut sidebar = div().id("nav").role(Role::TabList).aria_label("Sections").flex().flex_col().gap_1().w(px(180.)).p_3().bg(rgb(0xf4f4f5));
        for (key, label) in TABS {
            let selected = tab == *key;
            let key_s = key.to_string();
            let id: SharedString = format!("nav.{key}").into();
            gpui_spike::agent::register_click(window, cx, id.clone(), Rc::new(move |_, cx| set_tab(cx, &key_s)));
            let key_s = key.to_string();
            sidebar = sidebar.child(
                div()
                    .id(id.clone())
                    .accessibility_id(id)
                    .role(Role::Tab)
                    .aria_label(*label)
                    .aria_selected(selected)
                    .focusable()
                    .tab_stop(true)
                    .px_3()
                    .py_2()
                    .rounded_md()
                    .cursor_pointer()
                    .when(selected, |d| d.bg(rgb(0xffffff)).shadow_sm().font_weight(FontWeight::SEMIBOLD))
                    .hover(|s| s.bg(rgb(0xe4e4e7)))
                    .child(*label)
                    .on_click(move |_, _, cx| set_tab(cx, &key_s)),
            );
        }

        let content = match tab.as_str() {
            "tasks" => self.tasks.clone().into_any_element(),
            "text" => self.text_screen(window, cx).into_any_element(),
            "visuals" => self.visuals_screen(window, cx).into_any_element(),
            _ => self.basics_screen(window, cx).into_any_element(),
        };

        div()
            .id("root")
            .role(Role::Application)
            .aria_label("GPUI spike")
            .size_full()
            .flex()
            .font_family("Noto Sans")
            .text_color(rgb(0x18181b))
            .bg(rgb(0xfafafa))
            .child(sidebar)
            .child(div().id("content").flex_1().p_5().min_w_0().overflow_hidden().child(content))
            // Frame counter for measurements: a zero-size canvas painted every frame.
            .child(canvas(|_, _, _| {}, move |_, _, _, _| frames.set(frames.get() + 1)).size_0())
    }
}

impl Demo {
    fn basics_screen(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let name = self.name.read(cx).text().to_string();
        let greeting = if name.is_empty() { "Hello, world".to_string() } else { format!("Hello, {name}") };
        let this = cx.entity();
        div()
            .flex()
            .flex_col()
            .gap_4()
            .size_full()
            .child(div().id("basics.label").role(Role::Label).aria_label(SharedString::from(greeting.clone())).text_2xl().font_weight(FontWeight::SEMIBOLD).child(greeting))
            .child(div().flex().items_center().gap_3().child(kit::button(window, cx, "basics.counter", format!("Clicked {} times", self.count), move |_, cx| {
                this.update(cx, |this, cx| {
                    this.count += 1;
                    cx.notify();
                })
            })))
            .child(div().flex().gap_4().flex_1().min_h_0().child(
                div().flex().flex_col().gap_2().w(px(360.)).child(self.name.clone()).child(self.notes.clone()),
            ).child(
                div().flex_1().rounded_lg().border_1().border_color(rgb(0xe4e4e7)).bg(rgb(0xffffff)).child(
                    uniform_list("basics.list", 500, |range, _, _| {
                        range
                            .map(|i| {
                                div()
                                    .id(("item", i))
                                    .role(Role::ListItem)
                                    .aria_label(SharedString::from(format!("Item {i}")))
                                    .h(px(32.))
                                    .w_full()
                                    .px_3()
                                    .flex()
                                    .items_center()
                                    .border_b_1()
                                    .border_color(rgb(0xf4f4f5))
                                    .child(format!("Item {i}"))
                            })
                            .collect()
                    })
                    .id("basics.list")
                    .size_full(),
                ),
            ))
    }

    fn text_screen(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        let samples: &[(&str, &str)] = &[
            ("Latin", "The quick brown fox jumps — Ça va? Ærøskøbing, Straße, Łódź, ﬁ ligature"),
            ("Arabic", "مرحبا بالعالم، هذا نص عربي للاختبار"),
            ("Hebrew", "שלום עולם, זה טקסט בעברית"),
            ("Mixed", "Hello שלום world עולם 123 and مرحبا 456"),
            ("Chinese", "你好，世界。这是中文文本。"),
            ("Japanese", "こんにちは世界、日本語のテキストです。"),
            ("Korean", "안녕하세요 세계, 한국어 텍스트"),
            ("Devanagari", "नमस्ते दुनिया, क्षत्रिय हिन्दी पाठ"),
            ("Thai", "สวัสดีชาวโลก นี่คือข้อความภาษาไทย"),
            ("Emoji", "👍🏽 👨‍👩‍👧‍👦 🏳️‍🌈 🇫🇷 ❤️‍🔥 🧑🏿‍💻"),
            ("Fallback", "Latin, ελληνικά, кириллица, 漢字, ગુજરાતી, ☃ ✓ ∑ in one run"),
        ];
        div()
            .flex()
            .flex_col()
            .gap_2()
            .size_full()
            .children(samples.iter().map(|(label, text)| {
                div()
                    .flex()
                    .gap_3()
                    .items_baseline()
                    .child(div().w(px(110.)).text_sm().text_color(rgb(0x71717a)).child(*label))
                    .child(div().id(SharedString::from(format!("text.{label}"))).role(Role::Label).aria_label(*text).text_lg().child(*text))
            }))
            .child(div().pt_3().text_sm().text_color(rgb(0x71717a)).child("Editable, mixed direction:"))
            .child(div().w(px(520.)).text_lg().child(self.bidi.clone()))
    }

    fn visuals_screen(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let this = cx.entity();
        let this2 = cx.entity();
        let expanded = self.expanded;
        let gen_id = self.anim_gen;
        let looping = self.looping;
        // A damped spring: overshoots then settles (x(t) = 1 - e^(-zeta w t) cos(w_d t)).
        let spring = |t: f32| 1.0 - (-6.0 * t).exp() * (2.2 * PI * t).cos();
        let (from, to) = if expanded { (160.0, 420.0) } else { (420.0, 160.0) };
        let mut anim = Animation::new(Duration::from_millis(900)).with_easing(spring);
        if looping {
            anim = anim.repeat();
        }
        div()
            .relative()
            .size_full()
            .rounded_2xl()
            .overflow_hidden()
            .bg(linear_gradient(135., linear_color_stop(rgb(0x6366f1), 0.), linear_color_stop(rgb(0xec4899), 1.)))
            // Background shapes, so translucency is visible.
            .child(div().absolute().top(px(40.)).left(px(60.)).size(px(220.)).rounded_full().bg(rgb(0xfde047)))
            .child(div().absolute().top(px(260.)).left(px(420.)).size(px(180.)).rounded(px(40.)).bg(rgb(0x22d3ee)))
            .child(
                // Card with a large soft shadow and rounded corners.
                div()
                    .absolute()
                    .top(px(60.))
                    .left(px(340.))
                    .w(px(300.))
                    .h(px(160.))
                    .rounded(px(24.))
                    .bg(rgb(0xffffff))
                    .shadow(vec![
                        BoxShadow { color: hsla(0., 0., 0., 0.35), offset: point(px(0.), px(24.)), blur_radius: px(64.), spread_radius: px(-8.), inset: false },
                        BoxShadow { color: hsla(0., 0., 0., 0.12), offset: point(px(0.), px(2.)), blur_radius: px(6.), spread_radius: px(0.), inset: false },
                    ])
                    .p_5()
                    .child(div().text_lg().font_weight(FontWeight::SEMIBOLD).child("Card"))
                    .child(div().text_color(rgb(0x52525b)).child("24 px radius, 64 px blurred shadow")),
            )
            .child(
                // Translucent panel. GPUI has no backdrop blur, so this is translucency only.
                div()
                    .absolute()
                    .top(px(240.))
                    .left(px(40.))
                    .w(px(340.))
                    .h(px(150.))
                    .rounded(px(20.))
                    .bg(rgba(0xffffff59))
                    .border_1()
                    .border_color(rgba(0xffffff99))
                    .p_5()
                    .text_color(rgb(0xffffff))
                    .child(div().font_weight(FontWeight::SEMIBOLD).child("Translucent panel"))
                    .child(div().text_sm().child("No backdrop blur: GPUI cannot blur what is behind an element")),
            )
            .child(
                div()
                    .absolute()
                    .bottom(px(40.))
                    .left(px(40.))
                    .flex()
                    .flex_col()
                    .gap_3()
                    .child(
                        div()
                            .id(("spring-box", gen_id))
                            .h(px(56.))
                            .w(px(to))
                            .rounded(px(16.))
                            .bg(rgb(0xffffff))
                            .shadow_lg()
                            .with_animation(("spring", gen_id), anim, move |el, d| el.w(px(from + (to - from) * d))),
                    )
                    .child(div().flex().gap_2().child(kit::button(window, cx, "visuals.toggle", "Animate", move |_, cx| {
                        this.update(cx, |this, cx| {
                            this.expanded = !this.expanded;
                            this.anim_gen += 1;
                            cx.notify();
                        })
                    })).child(kit::quiet_button(window, cx, "visuals.loop", if looping { "Stop loop" } else { "Loop" }, move |_, cx| {
                        this2.update(cx, |this, cx| {
                            this.looping = !this.looping;
                            this.anim_gen += 1;
                            cx.notify();
                        })
                    }))),
            )
    }
}

fn cpu_seconds() -> f64 {
    let s = std::fs::read_to_string("/proc/self/stat").unwrap_or_default();
    let fields: Vec<&str> = s.rsplit(')').next().unwrap_or("").split_whitespace().collect();
    let tick = 100.0;
    let ut: f64 = fields.get(11).and_then(|v| v.parse().ok()).unwrap_or(0.0);
    let st: f64 = fields.get(12).and_then(|v| v.parse().ok()).unwrap_or(0.0);
    (ut + st) / tick
}

fn main() {
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("warn")).init();
    let started = Instant::now();
    application().run(move |cx: &mut App| {
        kit::text_field::bind_keys(cx);
        let path = std::env::var("SPIKE_DB").unwrap_or_else(|_| format!("{}/gpui-spike-tasks.db", std::env::var("XDG_RUNTIME_DIR").unwrap_or("/tmp".into())));
        tasks::open_db(cx, std::path::Path::new(&path)).expect("open db");
        if let Ok(n) = std::env::var("SPIKE_SEED").map(|s| s.parse::<usize>().unwrap_or(0)) {
            let count: i64 = livedb::read(cx, |c| c.query_row("SELECT COUNT(*) FROM tasks", [], |r| r.get(0))).unwrap();
            if count == 0 && n > 0 {
                tasks::seed(cx, n);
            }
        }
        if let Ok(tab) = std::env::var("SPIKE_TAB") {
            set_tab(cx, &tab);
        }
        let bounds = Bounds::centered(None, size(px(1280.), px(800.)), cx);
        let opening = cx.open_window(
            WindowOptions { window_bounds: Some(WindowBounds::Windowed(bounds)), app_id: Some("gpui-spike-demo".into()), ..Default::default() },
            |window, cx| {
                window.set_window_title("GPUI spike");
                cx.new(|cx| Demo::new(window, cx))
            },
        );
        cx.spawn(async move |cx| {
            let handle = opening.await?;
            let frames = cx.update(|cx| {
                gpui_spike::agent::serve(cx, "demo", handle.into());
                handle.update(cx, |demo, _, _| demo.frames.clone())
            })?;
            eprintln!("first window ready after {:?}", started.elapsed());
            if std::env::var("SPIKE_BENCH").is_ok() {
                let mut last = (Instant::now(), frames.get(), cpu_seconds());
                loop {
                    cx.background_executor().timer(Duration::from_secs(2)).await;
                    let now = (Instant::now(), frames.get(), cpu_seconds());
                    let dt = now.0.duration_since(last.0).as_secs_f64();
                    let df = now.1 - last.1;
                    let cpu = now.2 - last.2;
                    eprintln!(
                        "bench: {:.1} fps, cpu {:.1}% of a core, {:.2} ms cpu/frame",
                        df as f64 / dt,
                        100.0 * cpu / dt,
                        if df > 0 { 1000.0 * cpu / df as f64 } else { 0.0 }
                    );
                    last = now;
                }
            }
            anyhow::Ok(())
        })
        .detach_and_log_err(cx);
        cx.activate(true);
    });
}

#[allow(dead_code)]
fn unused(_: Hsla) {}
