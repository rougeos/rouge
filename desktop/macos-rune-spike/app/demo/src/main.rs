//! The standard UI-framework proof demo, on Rune: basics, a SQLite-driven task list, a 10,000-row
//! list, text in many scripts, and visuals and motion. One state struct, one `view`.
//!
//! Environment: DEMO_DB (database path, default ./rune-demo.db), DEMO_TAB (overrides the tab
//! stored in the database), DEMO_TRACE=1 (log each task-row build to stderr).
//!
//! macOS additions (desktop/macos-rune-spike): DEMO_NATIVE=0 (no hosted AppKit views),
//! DEMO_NATIVE_TASKS=1 (task fields hosted), DEMO_FIELDS=N (fields on the Many tab),
//! DEMO_SIZE=WxH (window size), DEMO_FRAMES=FILE (per-frame log and CPU), DEMO_AUTO=spring|rows
//! (timed changes for measurement), DEMO_SELFTEST=FILE (in-process tests and accessibility dumps).

mod basics;
mod model;
mod native;
mod nativeui;
mod probe;
mod tasks;
mod scripts;
mod scrolllab;
mod visual;

use std::cell::Cell;
use std::rc::Rc;

use livedb::{LiveDb, LiveQuery};
use rune::tok::{self, Theme, type_};
use rune::{AppSpec, Cx, El, Latest, TextEdit, Tx, col, el, row, text};

use model::{Item, Task, UiState};

pub const TABS: [(&str, &str); 8] = [
    ("basics", "Basics"), ("tasks", "Tasks"), ("big", "10,000 rows"), ("text", "Text"), ("visual", "Visual"),
    ("controls", "Controls"), ("many", "Many fields"), ("scroll", "Scroll"),
];

pub struct State {
    pub db: LiveDb,
    // Live queries. The view reads them; nothing copies them into other fields.
    pub ui: LiveQuery<UiState>,
    pub tasks: LiveQuery<Task>,
    pub items: LiveQuery<Item>,
    pub open_count: i64,
    pub total_count: i64,
    // Basics: transient state lives in the state struct (Rune has no component-local state).
    pub count: i32,
    pub name: TextEdit,
    pub loader: Latest<Vec<String>>,
    pub loaded: Option<Vec<String>>,
    pub loading: bool,
    // Tasks: drafts are seeded from the selected row and saved on blur/submit.
    pub new_task: TextEdit,
    pub draft_for: Option<i64>,
    pub draft_title: TextEdit,
    pub draft_notes: TextEdit,
    // Text tab fields.
    pub rtl_field: TextEdit,
    pub cjk_field: TextEdit,
    // Visual tab.
    pub vis: visual::Vis,
    /// View passes since start, for the one-row-change cost (DEMO_TRACE).
    pub views: Cell<u64>,
    /// macOS: hosted AppKit views and the state they share with their Rune-drawn twins.
    pub nat: nativeui::Nat,
    pub ns: nativeui::NState,
    /// In-process tests and measurement hooks (probe.rs).
    pub probe: probe::Probe,
}

impl State {
    pub fn ui(&self) -> UiState {
        self.ui.rows().first().map(|r| (**r).clone())
            .unwrap_or(UiState { id: 1, tab: "basics".into(), selected_task: None, filter: "all".into() })
    }

    /// After any write: re-run the queries whose tables changed, keeping row identity.
    pub fn sync(&mut self) {
        let Some(changes) = self.db.take_changes() else { return };
        if self.ui.refresh(&self.db, &changes) {
            let f = self.ui().filter;
            model::set_tasks_filter(&mut self.tasks, &f);
            self.tasks.run(&self.db);
        }
        if self.tasks.refresh(&self.db, &changes) || changes.touches(&["tasks"]) {
            let c = self.db.conn();
            self.open_count = c.query_row("SELECT count(*) FROM tasks WHERE done = 0", [], |r| r.get(0)).unwrap_or(0);
            self.total_count = c.query_row("SELECT count(*) FROM tasks", [], |r| r.get(0)).unwrap_or(0);
        }
        self.items.refresh(&self.db, &changes);
        self.seed_drafts();
    }

    /// Seed the editor drafts from the selected row once, when the selection changes.
    fn seed_drafts(&mut self) {
        let sel = self.ui().selected_task;
        if sel == self.draft_for { return }
        self.draft_for = sel;
        let task = sel.and_then(|id| self.tasks.rows().iter().find(|t| t.id == id).cloned());
        self.draft_title.replace_text(task.as_ref().map_or("", |t| t.title.as_str()));
        self.draft_notes.replace_text(task.as_ref().map_or("", |t| t.notes.as_str()));
    }
}

fn init() -> State {
    let path = std::env::var("DEMO_DB").unwrap_or_else(|_| "rune-demo.db".into());
    let db = model::open(&path);
    if let Ok(tab) = std::env::var("DEMO_TAB") { model::set_tab(&db, &tab) }
    let mut s = State {
        ui: model::ui_query(),
        tasks: model::tasks_query("all"),
        items: model::items_query(),
        db,
        open_count: 0,
        total_count: 0,
        count: 0,
        name: TextEdit::default(),
        loader: Latest::default(),
        loaded: None,
        loading: false,
        new_task: TextEdit::default(),
        draft_for: None,
        draft_title: TextEdit::default(),
        draft_notes: TextEdit::default(),
        rtl_field: TextEdit::default(),
        cjk_field: TextEdit::default(),
        vis: visual::Vis::default(),
        views: Cell::new(0),
        nat: nativeui::create(),
        ns: nativeui::NState::default(),
        probe: probe::Probe::default(),
    };
    s.rtl_field.replace_text("مرحبا بالعالم");
    s.ui.run(&s.db);
    let f = s.ui().filter;
    model::set_tasks_filter(&mut s.tasks, &f);
    s.db.check_external();
    s.db.take_changes();
    s.tasks.run(&s.db);
    s.items.run(&s.db);
    let c = s.db.conn();
    s.open_count = c.query_row("SELECT count(*) FROM tasks WHERE done = 0", [], |r| r.get(0)).unwrap_or(0);
    s.total_count = c.query_row("SELECT count(*) FROM tasks", [], |r| r.get(0)).unwrap_or(0);
    // DEMO_SELECT_FIRST=1: open with the first task selected, so its title and notes fields show.
    if std::env::var_os("DEMO_SELECT_FIRST").is_some() {
        let id = s.tasks.rows().first().map(|t| t.id);
        model::select_task(&s.db, id);
        s.sync();
    }
    s.seed_drafts();
    s
}

fn setup(s: &mut State, waker: rune::Waker) {
    native::set_waker(waker.clone());
    probe::setup(s, waker.clone());
    s.loader.set_waker(waker.clone());
    s.db.watch(move || waker());
}

/// Runs at frame start; returns true only when visible state changed.
fn poll(s: &mut State, now: f64, tx: &mut Tx) -> bool {
    let mut changed = nativeui::apply_events(s, tx);
    changed |= probe::poll(s, now, tx);
    if let Some(list) = s.loader.take() {
        s.loaded = Some(list);
        s.loading = false;
        changed = true;
    }
    if s.db.check_external() {
        tx.instant();
        changed = true;
    }
    let before = (s.ui.revision, s.tasks.revision, s.items.revision);
    s.sync();
    changed |= before != (s.ui.revision, s.tasks.revision, s.items.revision);
    changed
}

fn view(s: &State, cx: &mut Cx<State>) -> El {
    s.views.set(s.views.get() + 1);
    let t = tok::theme(cx.system_dark());
    let ui = s.ui();
    let tabs = TABS.iter().fold(row().key("tabs").role("tablist").gap(4.0), |r, (id, label)| {
        let on = ui.tab == *id;
        r.child(
            el().key(format!("tab-{id}")).role("tab").label(*label).checked(on).focusable(true)
                .px(12.0).py(6.0).radius(8.0)
                .fill(if on { tok::accent(0, cx.system_dark()).alpha(0.2) } else { t.card })
                .hover_fill(t.hover).press_fill(t.press)
                .on_press(move |s: &mut State| { model::set_tab(&s.db, id); s.sync() })
                .child(text(*label).font(type_::LABEL).color(t.text)),
        )
    });
    let body = match ui.tab.as_str() {
        "tasks" => tasks::screen(s, &ui, t, cx),
        "big" => tasks::big_list(s, t),
        "text" => scripts::screen(s, t, cx.system_dark()),
        "visual" => visual::screen(s, t, cx),
        "controls" => nativeui::controls_screen(s, t, cx),
        "many" => nativeui::many_screen(s, t, cx.system_dark()),
        "scroll" => scrolllab::screen(s, t),
        _ => basics::screen(s, t),
    };
    col().w_full().h_full().padding(16.0).gap(12.0).fill(t.bg)
        .child(tabs)
        .child(body.key(format!("screen-{}", ui.tab)).grow(1.0).min_h(0.0).w_full())
}

pub fn button(key: impl Into<String>, label: &str, t: Theme) -> El {
    el().key(key.into()).role("button").label(label).focusable(true).press_on_return()
        .px(12.0).py(6.0).radius(8.0).fill(t.card).hover_fill(t.hover).press_fill(t.press)
        .child(text(label.to_string()).font(type_::LABEL).color(t.text))
}

pub fn rc_ptr<T>(r: &Rc<T>) -> usize { Rc::as_ptr(r) as usize }

fn main() {
    let size = std::env::var("DEMO_SIZE").ok().and_then(|v| {
        let (w, h) = v.split_once('x')?;
        Some((w.parse().ok()?, h.parse().ok()?))
    }).unwrap_or((1000.0, 760.0));
    let spec = AppSpec::<State> {
        setup: Some(setup),
        poll: Some(poll),
        scenes: &[
            ("basics", |s| { model::set_tab(&s.db, "basics"); s.sync() }),
            ("tasks", |s| { model::set_tab(&s.db, "tasks"); s.sync() }),
            ("text", |s| { model::set_tab(&s.db, "text"); s.sync() }),
            ("visual", |s| { model::set_tab(&s.db, "visual"); s.sync() }),
            ("big", |s| { model::set_tab(&s.db, "big"); s.sync() }),
            ("controls", |s| { model::set_tab(&s.db, "controls"); s.sync() }),
            ("many", |s| { model::set_tab(&s.db, "many"); s.sync() }),
            ("scroll", |s| { model::set_tab(&s.db, "scroll"); s.sync() }),
        ],
        ..AppSpec::new("Rune demo", size, init, view)
    };
    let app = rune::App::new(spec);
    // DEMO_BOUNCE=1: Rune's own elastic edges and release momentum for phased trackpad gestures
    // (off by default on macOS, where AppKit's momentum events drive the coasting).
    let app = if std::env::var("DEMO_BOUNCE").is_ok_and(|v| v == "1") { app.trackpad_momentum(true) } else { app };
    let app = if std::env::var_os("DEMO_FRAMES").is_some() { app.on_frame_encoded(probe::on_frame) } else { app };
    app.run();
}
