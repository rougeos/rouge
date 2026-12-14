//! Our own theme. GTK's built-in "Empty" theme replaces Adwaita (GTK's "Default"), so every rule
//! that draws anything is ours. With APP_THEME=<path> the CSS is read from that file and reloaded
//! whenever it changes (live style reload, no restart, state kept).

use gtk::{gdk, gio, glib, prelude::*};
use std::time::Instant;

pub const BUILTIN: &str = include_str!("theme.css");

pub fn install() {
    gtk::init().expect("gtk init");
    let settings = gtk::Settings::default().unwrap();
    settings.set_gtk_theme_name(Some("Empty"));
    let display = gdk::Display::default().unwrap();
    let provider = gtk::CssProvider::new();
    provider.connect_parsing_error(|_, section, err| eprintln!("css: {}: {err}", section.to_str()));
    gtk::style_context_add_provider_for_display(&display, &provider, gtk::STYLE_PROVIDER_PRIORITY_THEME + 1);

    match std::env::var("APP_THEME") {
        Ok(path) => {
            let file = gio::File::for_path(&path);
            load(&provider, &file);
            // Watch the folder (editors replace the file on save).
            let dir = file.parent().unwrap();
            let mon = dir.monitor_directory(gio::FileMonitorFlags::WATCH_MOVES, gio::Cancellable::NONE).unwrap();
            mon.set_rate_limit(0);
            let name = file.basename().unwrap();
            mon.connect_changed(move |_, f, other, ev| {
                let hit = f.basename().as_ref() == Some(&name) || other.and_then(|o| o.basename()).as_ref() == Some(&name);
                if hit && matches!(ev, gio::FileMonitorEvent::ChangesDoneHint | gio::FileMonitorEvent::Created | gio::FileMonitorEvent::MovedIn | gio::FileMonitorEvent::Renamed) {
                    load(&provider, &file);
                }
            });
            // Keep the monitor alive for the life of the process.
            std::mem::forget(mon);
        }
        Err(_) => provider.load_from_string(BUILTIN),
    }
}

fn load(provider: &gtk::CssProvider, file: &gio::File) {
    let t = Instant::now();
    if let Ok((bytes, _)) = file.load_contents(gio::Cancellable::NONE) {
        provider.load_from_string(&String::from_utf8_lossy(&bytes));
        let since_epoch = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_millis();
        // The next frame shows the new style; log when it is drawn.
        eprintln!("css-reload parsed_ms={:.2} at_ms={since_epoch}", t.elapsed().as_secs_f64() * 1000.0);
        glib::idle_add_local_once(|| {});
    }
}
