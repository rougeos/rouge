//! GTK 4 from Rust spike: the demo app. Relm4 (Elm architecture) on gtk4-rs, our own theme on
//! GTK's empty stylesheet (no Adwaita), and a SQLite database driving the UI through live queries.
//!
//! Environment: APP_DB (database path, default ./demo.sqlite), APP_TITLE (window title),
//! APP_THEME (path of a CSS file to load and watch for live reload; default: the built-in theme).
//! Renderer: GTK's own GSK_RENDERER (ngl, vulkan, cairo).

mod agent;
mod basics;
mod biglist;
mod model;
mod tasks;
mod text;
mod theme;
mod visuals;

use gtk::prelude::*;
use livedb::{Db, Subscription};
use relm4::prelude::*;

const TABS: [(&str, &str); 5] = [("basics", "Basics"), ("tasks", "Tasks"), ("big", "10,000 rows"), ("text", "Text"), ("visual", "Visuals")];

pub struct App {
    db: Db,
    tab: String,
    _tab_sub: Subscription,
    _basics: Controller<basics::Basics>,
    _tasks: Controller<tasks::Tasks>,
    _big: Controller<biglist::BigList>,
    _text: Controller<text::Text>,
    _visual: Controller<visuals::Visuals>,
}

#[derive(Debug)]
pub enum Msg {
    Select(&'static str),
    TabChanged(String),
}

#[relm4::component(pub)]
impl SimpleComponent for App {
    type Init = Db;
    type Input = Msg;
    type Output = ();

    view! {
        gtk::Window {
            set_title: Some(&std::env::var("APP_TITLE").unwrap_or_else(|_| "GTK 4 from Rust".into())),
            set_default_size: (1100, 760),
            add_css_class: "app",

            gtk::Box {
                set_orientation: gtk::Orientation::Horizontal,

                #[name = "sidebar"]
                gtk::Box {
                    set_orientation: gtk::Orientation::Vertical,
                    add_css_class: "sidebar",
                    set_spacing: 4,
                    gtk::Label { set_label: "Rouge kit", add_css_class: "brand", set_xalign: 0.0 },
                },

                #[name = "stack"]
                gtk::Stack {
                    set_hexpand: true,
                    set_vexpand: true,
                    set_transition_type: gtk::StackTransitionType::Crossfade,
                    set_transition_duration: 180,
                },
            }
        }
    }

    fn init(db: Db, root: Self::Root, sender: ComponentSender<Self>) -> ComponentParts<Self> {
        let s = sender.clone();
        // The selected tab is a row in ui_state, read live: "derive, don't store".
        let (rows, tab_sub) = db.live(model::ui_state_query("tab"), move |r| {
            if let Some(row) = r.first() {
                s.input(Msg::TabChanged(row.value.clone()));
            }
        });
        let tab = rows.first().map(|r| r.value.clone()).unwrap_or_else(|| "basics".into());
        let model = App {
            tab,
            _tab_sub: tab_sub,
            _basics: basics::Basics::builder().launch(()).detach(),
            _tasks: tasks::Tasks::builder().launch(db.clone()).detach(),
            _big: biglist::BigList::builder().launch(db.clone()).detach(),
            _text: text::Text::builder().launch(()).detach(),
            _visual: visuals::Visuals::builder().launch(()).detach(),
            db,
        };
        let widgets = view_output!();
        for (name, title) in TABS {
            let b = gtk::ToggleButton::builder().label(title).css_classes(["nav"]).build();
            b.set_widget_name(&format!("nav-{name}"));
            let s = sender.clone();
            b.connect_clicked(move |_| s.input(Msg::Select(name)));
            widgets.sidebar.append(&b);
        }
        let stack = &widgets.stack;
        stack.add_named(model._basics.widget(), Some("basics"));
        stack.add_named(model._tasks.widget(), Some("tasks"));
        stack.add_named(model._big.widget(), Some("big"));
        stack.add_named(model._text.widget(), Some("text"));
        stack.add_named(model._visual.widget(), Some("visual"));
        stack.set_visible_child_name(&model.tab);
        sync_nav(&widgets.sidebar, &model.tab);
        agent::sync_ids(&root);
        if std::env::var_os("APP_FRAME_LOG").is_some() {
            // One line per painted frame, for the benchmark's animation figure.
            root.connect_realize(|w| {
                w.frame_clock().unwrap().connect_after_paint(|_| {
                    let ms = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_millis();
                    eprintln!("frame {ms}");
                });
            });
        }
        ComponentParts { model, widgets }
    }

    fn update(&mut self, msg: Msg, _: ComponentSender<Self>) {
        match msg {
            Msg::Select(name) => model::set_ui(&self.db, "tab", name),
            Msg::TabChanged(t) => self.tab = t,
        }
    }

    fn post_view() {
        widgets.stack.set_visible_child_name(&model.tab);
        sync_nav(&widgets.sidebar, &model.tab);
    }
}

fn sync_nav(sidebar: &gtk::Box, tab: &str) {
    let mut c = sidebar.first_child();
    while let Some(w) = c {
        if let Some(b) = w.downcast_ref::<gtk::ToggleButton>() {
            b.set_active(b.widget_name() == format!("nav-{tab}"));
        }
        c = w.next_sibling();
    }
}

fn main() {
    let path = std::env::var("APP_DB").unwrap_or_else(|_| "demo.sqlite".into());
    let app = relm4::main_application();
    app.set_application_id(Some("org.example.GtkRsDemo"));
    app.set_flags(gtk::gio::ApplicationFlags::NON_UNIQUE);
    let app = RelmApp::from_app(app);
    theme::install();
    let db = model::open(&path);
    app.run::<App>(db);
}
