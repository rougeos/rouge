//! Step 7: a panel anchored to the top edge through the layer-shell protocol (gtk4-layer-shell),
//! with an exclusive zone, keyboard focus on demand, a launcher field and a clock. It uses the same
//! theme as the demo and is an ordinary Relm4 component; GTK's accessibility works unchanged.

#[path = "../../demo/src/agent.rs"]
mod agent;

use gtk::prelude::*;
use gtk4_layer_shell::{Edge, KeyboardMode, Layer, LayerShell};
use relm4::prelude::*;

struct Panel {
    clock: String,
    query: String,
    launched: u32,
}

#[derive(Debug)]
enum Msg {
    Tick,
    Query(String),
    Launch,
}

fn now() -> String {
    gtk::glib::DateTime::now_local().unwrap().format("%H:%M").unwrap().to_string()
}

#[relm4::component]
impl SimpleComponent for Panel {
    type Init = ();
    type Input = Msg;
    type Output = ();

    view! {
        gtk::Window {
            set_title: Some("panel"),
            add_css_class: "panel-window",
            gtk::Box {
                add_css_class: "panel",
                set_spacing: 10,
                gtk::Label { set_label: "Rouge", add_css_class: "heading" },
                gtk::Button { set_label: "Apps", set_widget_name: "panel-apps", connect_clicked => Msg::Launch },
                gtk::Entry {
                    set_placeholder_text: Some("Search or run"),
                    set_widget_name: "panel-search",
                    set_width_chars: 28,
                    connect_changed[sender] => move |e| sender.input(Msg::Query(e.text().to_string())),
                    connect_activate => Msg::Launch,
                },
                gtk::Label {
                    add_css_class: "dim",
                    set_widget_name: "panel-status",
                    set_hexpand: true,
                    set_xalign: 0.0,
                    #[watch]
                    set_label: &format!("launched {} · {}", model.launched, model.query),
                },
                gtk::Label { add_css_class: "clock", set_widget_name: "panel-clock", #[watch] set_label: &model.clock },
            }
        }
    }

    fn init(_: (), root: Self::Root, sender: ComponentSender<Self>) -> ComponentParts<Self> {
        root.init_layer_shell();
        root.set_layer(Layer::Top);
        root.set_namespace(Some("rouge-panel"));
        root.set_anchor(Edge::Top, true);
        root.set_anchor(Edge::Left, true);
        root.set_anchor(Edge::Right, true);
        root.auto_exclusive_zone_enable();
        // Keyboard only when the user clicks into the panel, as a panel should.
        root.set_keyboard_mode(KeyboardMode::OnDemand);
        let model = Panel { clock: now(), query: String::new(), launched: 0 };
        let widgets = view_output!();
        agent::sync_ids(&root);
        // A clock that wakes once a minute, on the minute (no per-second wake-ups).
        let s = sender.clone();
        let secs = 60 - gtk::glib::DateTime::now_local().unwrap().second() as u32;
        gtk::glib::timeout_add_seconds_local_once(secs, move || {
            s.input(Msg::Tick);
            let s = s.clone();
            gtk::glib::timeout_add_seconds_local(60, move || {
                s.input(Msg::Tick);
                gtk::glib::ControlFlow::Continue
            });
        });
        ComponentParts { model, widgets }
    }

    fn update(&mut self, msg: Msg, _: ComponentSender<Self>) {
        match msg {
            Msg::Tick => self.clock = now(),
            Msg::Query(q) => self.query = q,
            Msg::Launch => self.launched += 1,
        }
    }
}

fn main() {
    let app = relm4::main_application();
    app.set_application_id(Some("org.example.GtkRsPanel"));
    app.set_flags(gtk::gio::ApplicationFlags::NON_UNIQUE);
    let app = RelmApp::from_app(app);
    gtk::init().expect("gtk init");
    gtk::Settings::default().unwrap().set_gtk_theme_name(Some("Empty"));
    relm4::set_global_css(&format!("{}\n window.panel-window {{ background: transparent; }}", include_str!("../../demo/src/theme.css")));
    app.run::<Panel>(());
}
