//! An NSH `AppView` in our own GTK window, which gtk4-layer-shell makes a layer surface anchored to
//! the top edge of the output (a panel), with an exclusive zone. The TSX is the bundle that
//! `nsh build` writes for `panel/App.tsx` (path in `$PANEL_BUNDLE`, default `panel/bundle.nshc`).
use std::{cell::RefCell, rc::Rc};

use gtk4_layer_shell::{Edge, Layer, LayerShell};
use nsh_platform_linux::{AppOptions, AppView, Bundle, gtk4 as gtk, set_ui_sets};
use gtk::prelude::*;

fn main() -> gtk::glib::ExitCode {
    set_ui_sets(vec![nsh_base::registry()]);
    let path = std::env::var("PANEL_BUNDLE").unwrap_or_else(|_| "panel/bundle.nshc".into());
    let app = gtk::Application::builder().application_id("dev.example.layerpanel").build();
    app.connect_activate(move |app| {
        let window = gtk::ApplicationWindow::builder().application(app).build();
        window.init_layer_shell();
        window.set_layer(Layer::Top);
        window.set_namespace(Some("nsh-panel"));
        for (edge, on) in [(Edge::Top, true), (Edge::Left, true), (Edge::Right, true), (Edge::Bottom, false)] {
            window.set_anchor(edge, on);
        }
        window.set_default_size(-1, 44);
        window.set_size_request(-1, 44);
        window.auto_exclusive_zone_enable();
        let view = AppView::new(AppOptions::default());
        // SAFETY: our own bundle, built by `nsh build` next to this program.
        let bundle = unsafe { Bundle::read_trusted(std::path::Path::new(&path)) }.expect("bundle");
        view.load(bundle.into());
        window.set_child(Some(&view.widget()));
        let keep = RefCell::new(Some(Rc::clone(&view)));
        window.connect_destroy(move |_| {
            if let Some(v) = keep.take() {
                v.stop()
            }
        });
        window.present();
    });
    app.run_with_args::<&str>(&[])
}
