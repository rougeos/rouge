//! Kit spike demo: Xilem views on our own Wayland host.
//!
//! Screens (the current one is a row in the database, like all UI state):
//! - Widgets: label, counter button, single- and multi-line text fields, scrolling list.
//! - Effects: rounded rects, soft shadow, frosted panel, spring animation.
//! - Tasks: a task list driven by SQLite live queries (specs/10-reactive-data.md).
//! - 10k: a 10,000-row table in a virtualised list.

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

use kit_spike::host::driver::{AgentIdExt, XilemApp};
use kit_spike::host::{self, HostConfig, SurfaceSpec};
use kit_spike::kit::db::{self, Db, Query, Rows, Same, Table};
use kit_spike::kit::effects::showcase;
use masonry::layout::AsUnit;
use masonry::peniko::Color;
use masonry::widgets::InsertNewline;
use xilem_core::{fork, memoize};
use xilem_masonry::style::Style as _;
use xilem_masonry::view::{
    CrossAxisAlignment, FlexExt, button, checkbox, flex_col, flex_row, label, portal, sized_box,
    task, text_button, text_input, virtual_scroll,
};
use xilem_masonry::{AnyWidgetView, WidgetView};

// ---------------------------------------------------------------------------------------------
// Schema

struct Tasks;
#[derive(Clone, PartialEq, Debug)]
struct Task {
    id: i64,
    title: String,
    done: bool,
}
impl Table for Tasks {
    const NAME: &'static str = "tasks";
    const COLUMNS: &'static str = "id, title, done";
    type Row = Task;
    fn pk(r: &Task) -> i64 {
        r.id
    }
    fn read(r: &rusqlite::Row<'_>) -> rusqlite::Result<Task> {
        Ok(Task { id: r.get(0)?, title: r.get(1)?, done: r.get::<_, i64>(2)? != 0 })
    }
}

/// UI state rows: current screen, selected task.
struct UiState;
#[derive(Clone, PartialEq, Debug)]
struct Setting {
    id: i64,
    key: String,
    value: String,
}
impl Table for UiState {
    const NAME: &'static str = "ui_state";
    const COLUMNS: &'static str = "id, key, value";
    type Row = Setting;
    fn pk(r: &Setting) -> i64 {
        r.id
    }
    fn read(r: &rusqlite::Row<'_>) -> rusqlite::Result<Setting> {
        Ok(Setting { id: r.get(0)?, key: r.get(1)?, value: r.get(2)? })
    }
}

struct Items;
#[derive(Clone, PartialEq, Debug)]
struct Item {
    id: i64,
    name: String,
    qty: i64,
}
impl Table for Items {
    const NAME: &'static str = "items";
    const COLUMNS: &'static str = "id, name, qty";
    type Row = Item;
    fn pk(r: &Item) -> i64 {
        r.id
    }
    fn read(r: &rusqlite::Row<'_>) -> rusqlite::Result<Item> {
        Ok(Item { id: r.get(0)?, name: r.get(1)?, qty: r.get(2)? })
    }
}

const SCHEMA: &str = "
CREATE TABLE IF NOT EXISTS tasks (id INTEGER PRIMARY KEY, title TEXT NOT NULL, done INTEGER NOT NULL DEFAULT 0);
CREATE TABLE IF NOT EXISTS ui_state (id INTEGER PRIMARY KEY, key TEXT NOT NULL UNIQUE, value TEXT NOT NULL);
CREATE TABLE IF NOT EXISTS items (id INTEGER PRIMARY KEY, name TEXT NOT NULL, qty INTEGER NOT NULL);
";

// ---------------------------------------------------------------------------------------------
// "Hooks": synchronous live reads during render.

fn use_setting(db: &Db, key: &str) -> Option<String> {
    let rows = db.live(Some(Query::<UiState>::all().filter("key = ?", [key.to_string()])))?;
    rows.first().map(|r| r.value.clone())
}

fn set_setting(db: &Db, key: &str, value: &str) {
    db.write(|w| {
        w.upsert::<UiState>("key, value", [key.to_string(), value.to_string()], "key", "value = excluded.value")
    })
    .expect("write");
}

// ---------------------------------------------------------------------------------------------
// App state: the database plus purely transient UI state.

struct Draft {
    task: i64,
    text: String,
    edited: Option<Instant>,
}

struct AppState {
    db: Db,
    count: u32,
    single: String,
    multi: String,
    expanded: bool,
    looping: bool,
    new_title: String,
    draft: Option<Draft>,
}

/// Counts task-row view constructions, to show that unchanged rows are skipped.
static ROW_RENDERS: AtomicU64 = AtomicU64::new(0);
static BIG_ROW_RENDERS: AtomicU64 = AtomicU64::new(0);

impl AppState {
    // Domain writes are plain functions calling the write wrapper.
    fn add_task(&mut self) {
        let title = std::mem::take(&mut self.new_title);
        if title.trim().is_empty() {
            return;
        }
        self.db.write(|w| w.insert::<Tasks>("title", [title])).expect("insert");
    }
    fn set_done(&mut self, id: i64, done: bool) {
        self.db.write(|w| w.update::<Tasks>(id, "done = ?", [done as i64])).expect("update");
    }
    fn delete_task(&mut self, id: i64) {
        self.db.write(|w| w.delete::<Tasks>(id)).expect("delete");
    }
    fn select(&mut self, id: i64) {
        set_setting(&self.db, "selected_task", &id.to_string());
    }
    /// Save typed text once it has been still for 400 ms.
    fn flush_draft_if_due(&mut self) {
        if let Some(d) = &mut self.draft
            && let Some(t) = d.edited
            && t.elapsed() >= Duration::from_millis(400)
        {
            d.edited = None;
            let (id, text) = (d.task, d.text.clone());
            self.db.write(|w| w.update::<Tasks>(id, "title = ?", [text])).expect("update");
            trace(format_args!("draft saved: task {id}"));
        }
    }
}

/// `KIT_TRACE=1`: log row builds and saves with a timestamp, for the reactive-data report.
fn trace(args: std::fmt::Arguments<'_>) {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    if *ON.get_or_init(|| std::env::var_os("KIT_TRACE").is_some()) {
        let t = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap();
        eprintln!("[{}.{:03}] {args}", t.as_secs() % 100_000, t.subsec_millis());
    }
}

// ---------------------------------------------------------------------------------------------
// Hot patching (feature "hotpatch")

/// Set by the hot-patch handler; makes the next external poll re-run the view logic.
static HOT_PATCHED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

fn trace_always(args: std::fmt::Arguments<'_>) {
    let t = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap();
    eprintln!("[{}.{:06}] {args}", t.as_secs(), t.subsec_micros());
}

/// The root logic. Boxed so the root view's type stays the same when a patch changes the
/// shape of the view tree; with the feature on, it is a subsecond hot-patch entry point.
fn root_logic(state: &mut AppState) -> Box<AnyWidgetView<AppState>> {
    #[cfg(feature = "hotpatch")]
    return subsecond::call(|| app_logic(state).boxed());
    #[cfg(not(feature = "hotpatch"))]
    app_logic(state).boxed()
}

// ---------------------------------------------------------------------------------------------
// Views

fn app_logic(state: &mut AppState) -> impl WidgetView<AppState> + use<> {
    state.db.begin_render();
    let screen = use_setting(&state.db, "screen").unwrap_or_else(|| "widgets".into());
    let tab = |name: &'static str, title: &'static str, current: &str| {
        let selected = current == name;
        text_button(title, move |s: &mut AppState| set_setting(&s.db, "screen", name))
            .background_color(if selected { Color::from_rgb8(0x3b, 0x82, 0xf6) } else { Color::from_rgb8(0x33, 0x37, 0x41) })
            .agent_id(format!("tab-{name}"))
    };
    let body: Box<AnyWidgetView<AppState>> = match screen.as_str() {
        "effects" => effects_screen(state).boxed(),
        "tasks" => tasks_screen(state).boxed(),
        "big" => big_screen(state).boxed(),
        _ => widgets_screen(state).boxed(),
    };
    let view = flex_col((
        flex_row((
            tab("widgets", "Widgets", &screen),
            tab("effects", "Effects", &screen),
            tab("tasks", "Tasks (SQLite)", &screen),
            tab("big", "10k rows", &screen),
        )),
        body.flex(1.0),
    ))
    .cross_axis_alignment(CrossAxisAlignment::Stretch)
    .padding(16.px());
    state.db.end_render();
    view
}

fn widgets_screen(state: &mut AppState) -> impl WidgetView<AppState> + use<> {
    let items: Vec<_> = (1..=60)
        .map(|i| label(format!("List item {i}: the quick brown fox")).padding(4.px()))
        .collect();
    flex_col((
        label("Kit spike: Xilem on a custom Wayland host").text_size(22.0),
        flex_row((
            text_button("Click me", |s: &mut AppState| s.count += 1).agent_id("counter-button"),
            label(format!("Clicked {} times", state.count)).agent_id("counter-label"),
        )),
        label("Single line"),
        text_input(state.single.clone(), |s: &mut AppState, v| s.single = v)
            .placeholder("Type here")
            .agent_id("single-line"),
        label("Multi line"),
        sized_box(
            text_input(state.multi.clone(), |s: &mut AppState, v| s.multi = v)
                .insert_newline(InsertNewline::OnEnter)
                .agent_id("multi-line"),
        )
        .height(150.px()),
        label("Scrolling list"),
        sized_box(portal(flex_col(items).cross_axis_alignment(CrossAxisAlignment::Start)))
            .height(180.px())
            .agent_id("scroll-list"),
    ))
    .cross_axis_alignment(CrossAxisAlignment::Stretch)
}

fn effects_screen(state: &mut AppState) -> impl WidgetView<AppState> + use<> {
    flex_col((
        label("Rounded rects, soft shadow, frosted panel, spring animation").text_size(18.0),
        showcase(state.expanded, state.looping).agent_id("showcase"),
        flex_row((
            text_button(if state.expanded { "Shrink" } else { "Grow" }, |s: &mut AppState| s.expanded = !s.expanded)
                .agent_id("animate-button"),
            checkbox("Loop (for measurements)", state.looping, |s: &mut AppState, v| s.looping = v)
                .agent_id("loop-toggle"),
        )),
    ))
    .cross_axis_alignment(CrossAxisAlignment::Stretch)
}

/// One task row. Memoized on the row's identity: if the interned row is the same `Arc`,
/// this function is not called again and Xilem skips the subtree.
fn task_row(data: &(Same<Task>, bool)) -> impl WidgetView<AppState> + use<> {
    ROW_RENDERS.fetch_add(1, Ordering::Relaxed);
    let (task, selected) = data;
    trace(format_args!("row view built: task {} {:?}", task.id, task.title));
    let id = task.id;
    flex_row((
        checkbox(task.title.clone(), task.done, move |s: &mut AppState, v| s.set_done(id, v))
            .agent_id(format!("task-{id}-done"))
            .flex(1.0),
        text_button(if *selected { "Selected" } else { "Select" }, move |s: &mut AppState| s.select(id))
            .agent_id(format!("task-{id}-select")),
        text_button("Delete", move |s: &mut AppState| s.delete_task(id)).agent_id(format!("task-{id}-delete")),
    ))
    .background_color(if *selected { Color::from_rgb8(0x1e, 0x29, 0x3b) } else { Color::TRANSPARENT })
    .padding(4.px())
}

fn tasks_screen(state: &mut AppState) -> impl WidgetView<AppState> + use<> {
    let tasks: Rows<Tasks> = state.db.live(Some(Query::<Tasks>::all().order_by("id"))).unwrap();
    let selected: Option<i64> = use_setting(&state.db, "selected_task").and_then(|v| v.parse().ok());
    let selected_task = selected.and_then(|id| tasks.iter().find(|t| t.id == id).cloned());

    // Seed the local draft from the row once per selection; keep it while typing.
    match (&selected_task, &state.draft) {
        (Some(t), Some(d)) if d.task == t.id => {}
        (Some(t), _) => state.draft = Some(Draft { task: t.id, text: t.title.clone(), edited: None }),
        (None, _) => state.draft = None,
    }

    let rows: Vec<_> = tasks
        .iter()
        .map(|t| memoize((Same(t.clone()), Some(t.id) == selected), task_row))
        .collect();
    let stats = state.db.stats.borrow().clone();
    let detail = match &state.draft {
        Some(d) => flex_col((
            label(format!("Editing task {}", d.task)),
            text_input(d.text.clone(), |s: &mut AppState, v| {
                trace(format_args!("draft edited locally"));
                if let Some(d) = &mut s.draft {
                    d.text = v;
                    d.edited = Some(Instant::now());
                }
            })
            .agent_id("task-title-editor"),
            label(if d.edited.is_some() { "Saving soon..." } else { "Saved" }),
        ))
        .boxed(),
        None => label("Select a task to edit it").boxed(),
    };
    // Debounced save: a task view that exists only while there are unsaved edits; it is
    // cancelled when the view goes away.
    let saver = state.draft.as_ref().and_then(|d| d.edited).map(|_| {
        task(
            |proxy, _: &mut AppState| async move {
                loop {
                    tokio::time::sleep(Duration::from_millis(100)).await;
                    if proxy.message(()).is_err() {
                        break;
                    }
                }
            },
            |s: &mut AppState, ()| s.flush_draft_if_due(),
        )
    });

    flex_col((
        label(format!("{} tasks, stored in {}", tasks.len(), state.db.path().display())).text_size(18.0),
        flex_row((
            text_input(state.new_title.clone(), |s: &mut AppState, v| s.new_title = v)
                .placeholder("New task")
                .on_enter(|s: &mut AppState, _| s.add_task())
                .agent_id("new-task")
                .flex(1.0),
            text_button("Add", |s: &mut AppState| s.add_task()).agent_id("add-task"),
        )),
        sized_box(portal(flex_col(rows).cross_axis_alignment(CrossAxisAlignment::Stretch))).height(260.px()),
        fork(detail, saver),
        label(format!(
            "row views built: {}   live queries: {}   writes: {}   query runs: {}   results changed/kept: {}/{}   last refresh: {:.2} ms",
            ROW_RENDERS.load(Ordering::Relaxed),
            state.db.live_query_count(),
            stats.writes,
            stats.query_runs,
            stats.results_changed,
            stats.results_kept,
            stats.last_refresh_ms
        ))
        .text_size(12.0)
        .agent_id("db-stats"),
    ))
    .cross_axis_alignment(CrossAxisAlignment::Stretch)
}

fn big_query() -> Query<Items> {
    Query::<Items>::all().order_by("id")
}

fn big_screen(state: &mut AppState) -> impl WidgetView<AppState> + use<> {
    let t0 = Instant::now();
    let items = state.db.live(Some(big_query())).unwrap();
    let read_ms = t0.elapsed().as_secs_f64() * 1000.0;
    let stats = state.db.stats.borrow().clone();
    flex_col((
        label(format!(
            "{} rows (virtualised). read during render: {:.2} ms   last refresh after write: {:.2} ms   row views built: {}",
            items.len(),
            read_ms,
            stats.last_refresh_ms,
            BIG_ROW_RENDERS.load(Ordering::Relaxed)
        ))
        .agent_id("big-stats"),
        text_button("Bump row 5000", |s: &mut AppState| {
            s.db.write(|w| w.execute("UPDATE items SET qty = qty + 1 WHERE id = 5000", Vec::<i64>::new())).expect("write");
        })
        .agent_id("bump-row"),
        virtual_scroll(items.len(), |s: &mut AppState, i| {
            BIG_ROW_RENDERS.fetch_add(1, Ordering::Relaxed);
            let items = s.db.live(Some(big_query())).unwrap();
            let it = items.get(i).cloned();
            match it {
                Some(it) => label(format!("#{:05}  {}  qty {}", it.id, it.name, it.qty)),
                None => label(String::new()),
            }
            .padding(3.px())
        })
        .agent_id("big-list")
        .flex(1.0),
    ))
    .cross_axis_alignment(CrossAxisAlignment::Stretch)
}

// ---------------------------------------------------------------------------------------------

fn open_db() -> Db {
    let path = std::env::var("KIT_DB").unwrap_or_else(|_| "/tmp/kit-spike/tasks.db".into());
    if let Some(dir) = std::path::Path::new(&path).parent() {
        std::fs::create_dir_all(dir).expect("db dir");
    }
    let db = Db::open(&path).expect("open db");
    db.migrate(SCHEMA, &["tasks", "ui_state", "items"]).expect("migrate");
    let n: i64 = db.conn().query_row("SELECT count(*) FROM tasks", [], |r| r.get(0)).unwrap();
    if n == 0 {
        db.write(|w| {
            for t in ["Write the kit spike", "Measure vello_cpu", "Try fcitx5", "Check AT-SPI", "Read spec 10"] {
                w.insert::<Tasks>("title", [t.to_string()])?;
            }
            Ok(())
        })
        .unwrap();
    }
    let n: i64 = db.conn().query_row("SELECT count(*) FROM items", [], |r| r.get(0)).unwrap();
    if n == 0 {
        db.write(|w| {
            for i in 1..=10_000i64 {
                w.execute("INSERT INTO items (id, name, qty) VALUES (?, ?, ?)", [
                    rusqlite::types::Value::Integer(i),
                    rusqlite::types::Value::Text(format!("Item {i}")),
                    rusqlite::types::Value::Integer(i % 97),
                ])?;
            }
            Ok(())
        })
        .unwrap();
    }
    db
}

fn main() {
    let db = open_db();
    let db_path = db.path().to_path_buf();
    let state = AppState {
        db,
        count: 0,
        single: String::new(),
        multi: "Latin, العربية (RTL), 中文 日本語 한국어\nहिन्दी देवनागरी, ภาษาไทย\nEmoji: 👍🏽 👨‍👩‍👧 🏳️‍🌈 🇫🇷".into(),
        expanded: false,
        looping: false,
        new_title: String::new(),
        draft: None,
    };
    let app = XilemApp::new(state, root_logic, |s: &mut AppState| {
        s.db.poll_external() | HOT_PATCHED.swap(false, Ordering::SeqCst)
    });
    let config = HostConfig {
        surface: SurfaceSpec::Toplevel {
            title: "Kit spike demo".into(),
            app_id: "kit.spike.demo".into(),
            width: 1000,
            height: 820,
        },
        base_color: Color::from_rgb8(0x11, 0x13, 0x18),
        agent_name: std::env::var("KIT_AGENT_NAME").unwrap_or_else(|_| "demo".into()),
    };
    // Extension: notice commits from other processes. The host's waker is only available
    // inside run(), so the watcher is installed through the app's first external poll.
    let waker_slot: Arc<std::sync::OnceLock<kit_spike::host::driver::Waker>> = Default::default();
    let slot = waker_slot.clone();
    db::watch_external(&db_path, move || {
        if let Some(w) = slot.get() {
            w.external_change();
        }
    })
    .expect("inotify");
    #[cfg(feature = "hotpatch")]
    {
        // Receive patches from `dx serve --hot-patch`; re-run the view logic when one lands.
        dioxus_devtools::connect_subsecond();
        let slot = waker_slot.clone();
        subsecond::register_handler(Arc::new(move || {
            trace_always(format_args!("hot patch applied"));
            HOT_PATCHED.store(true, Ordering::SeqCst);
            if let Some(w) = slot.get() {
                w.external_change();
            }
        }));
    }
    let app = WakerCapture { inner: app, slot: waker_slot };
    if let Err(e) = host::run(config, Box::new(app)) {
        eprintln!("kit-demo: {e}");
        std::process::exit(1);
    }
}

/// Passes the host's waker to the database watcher thread.
struct WakerCapture<A> {
    inner: A,
    slot: Arc<std::sync::OnceLock<kit_spike::host::driver::Waker>>,
}
impl<A: kit_spike::host::driver::App> kit_spike::host::driver::App for WakerCapture<A> {
    fn build(&mut self, waker: kit_spike::host::driver::Waker) -> masonry::core::NewWidget<dyn masonry::core::Widget> {
        let _ = self.slot.set(waker.clone());
        self.inner.build(waker)
    }
    fn on_start(&mut self, rr: &mut masonry::app::RenderRoot) {
        self.inner.on_start(rr)
    }
    fn on_action(&mut self, rr: &mut masonry::app::RenderRoot, w: masonry::core::WidgetId, a: masonry::core::ErasedAction) {
        self.inner.on_action(rr, w, a)
    }
    fn on_async(&mut self, rr: &mut masonry::app::RenderRoot, p: Arc<[xilem_core::ViewId]>, m: xilem_core::SendMessage) {
        self.inner.on_async(rr, p, m)
    }
    fn on_external(&mut self, rr: &mut masonry::app::RenderRoot) {
        self.inner.on_external(rr)
    }
}
