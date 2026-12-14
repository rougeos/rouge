//! Benchmark minimal app: the same screen as desktop/bench/apps/gtk-min.c (a label and a
//! button that counts clicks), written with Relm4 on gtk4-rs and styled by the spike's theme
//! instead of GTK's default one. Set APP_TITLE to change the window title.

use gtk::prelude::*;
use relm4::prelude::*;

struct App {
    clicks: u32,
}

#[derive(Debug)]
enum Msg {
    Click,
}

#[relm4::component]
impl SimpleComponent for App {
    type Init = ();
    type Input = Msg;
    type Output = ();

    view! {
        gtk::Window {
            set_title: Some(&std::env::var("APP_TITLE").unwrap_or_else(|_| "bench-min".into())),
            set_default_size: (800, 600),

            gtk::Box {
                set_orientation: gtk::Orientation::Vertical,
                set_spacing: 12,
                set_margin_top: 24,
                set_margin_start: 24,
                set_halign: gtk::Align::Start,

                gtk::Label { set_label: "Hello from GTK" },
                gtk::Button {
                    add_css_class: "primary",
                    #[watch]
                    set_label: &format!("Clicked {} times", model.clicks),
                    connect_clicked => Msg::Click,
                },
            }
        }
    }

    fn init(_: (), root: Self::Root, sender: ComponentSender<Self>) -> ComponentParts<Self> {
        let model = App { clicks: 0 };
        let widgets = view_output!();
        ComponentParts { model, widgets }
    }

    fn update(&mut self, msg: Msg, _: ComponentSender<Self>) {
        match msg {
            Msg::Click => self.clicks += 1,
        }
    }
}

fn main() {
    // NON_UNIQUE: every instance is its own process, as for the other candidates.
    let app = relm4::main_application();
    app.set_application_id(Some("org.example.GtkRsMin"));
    app.set_flags(gtk::gio::ApplicationFlags::NON_UNIQUE);
    let app = RelmApp::from_app(app);
    gtk::init().expect("gtk init");
    // Our own theme replaces GTK's default stylesheet entirely (see the demo's theme.css).
    let settings = gtk::Settings::default().unwrap();
    settings.set_gtk_theme_name(Some("Empty"));
    relm4::set_global_css(include_str!("../../demo/src/theme.css"));
    app.run::<App>(());
}
