//! Escape hatches to raw GTK, through Day's `tweak(gtk(...))`.
use gtk4::glib::translate::ToGlibPtr;
use gtk4::prelude::*;

/// Day sets no AT-SPI accessible id on GTK. GTK 4.22 answers `AccessibleId` from a widget's
/// GtkBuildable id, which is plain object data; set it from a tweak to see whether an id can
/// reach AT-SPI at all. (A hack for the proof, not something to ship.)
pub fn expose_id(w: &gtk4::Widget, id: &str) {
    use gtk4::glib::{ffi as glib_ffi, gobject_ffi};
    let obj: *mut gobject_ffi::GObject = w.as_ptr() as *mut _;
    let val = std::ffi::CString::new(id).unwrap();
    // SAFETY: `obj` is a live GObject; GTK reads this key as a NUL-terminated string and frees
    // it with g_free.
    unsafe {
        gobject_ffi::g_object_set_data_full(
            obj,
            c"gtk-builder-id".as_ptr(),
            glib_ffi::g_strdup(val.as_ptr()) as *mut _,
            Some(glib_ffi::g_free),
        );
    }
}

/// The glass panel: Day's API has no blur, so try GTK CSS on the native widget.
pub fn glass(w: &gtk4::Widget, class: &str) {
    eprintln!("tweak: glass widget class {class}");
    let provider = gtk4::CssProvider::new();
    provider.connect_parsing_error(|_, section, err| {
        eprintln!("tweak: CSS parse error at {}: {err}", section.to_str());
    });
    provider.load_from_data(
        ".spike-glass { backdrop-filter: blur(20px); }
         .spike-glass-filter { filter: blur(6px); }",
    );
    if let Some(display) = gtk4::gdk::Display::default() {
        gtk4::style_context_add_provider_for_display(
            &display,
            &provider,
            gtk4::STYLE_PROVIDER_PRIORITY_APPLICATION + 1,
        );
    }
    w.add_css_class("spike-glass");
}

#[allow(non_camel_case_types)]
type GtkWindowPtr = *mut gtk4::ffi::GtkWindow;
unsafe extern "C" {
    fn gtk_layer_is_supported() -> i32;
    fn gtk_layer_init_for_window(w: GtkWindowPtr);
    fn gtk_layer_set_layer(w: GtkWindowPtr, layer: i32);
    fn gtk_layer_set_anchor(w: GtkWindowPtr, edge: i32, anchor: i32);
    fn gtk_layer_auto_exclusive_zone_enable(w: GtkWindowPtr);
    fn gtk_layer_set_keyboard_mode(w: GtkWindowPtr, mode: i32);
    fn gtk_layer_set_namespace(w: GtkWindowPtr, ns: *const std::ffi::c_char);
}

/// Turn the Day window into a layer-shell surface anchored to the top edge. gtk4-layer-shell
/// must be told before the window is realized; this reports whether the tweak runs early enough.
pub fn layer_shell(w: &gtk4::Widget) {
    eprintln!("tweak: layer-shell: tweak ran on {}", w.type_().name());
    let Some(root) = w.root() else {
        eprintln!("tweak: layer-shell: widget has no root yet; waiting for notify::root");
        w.connect_notify_local(Some("root"), |w, _| {
            if w.root().is_some() {
                layer_shell(w);
            }
        });
        return;
    };
    let Ok(win) = root.downcast::<gtk4::Window>() else {
        eprintln!("tweak: layer-shell: root is not a GtkWindow");
        return;
    };
    eprintln!(
        "tweak: layer-shell: window type {}, realized {}, mapped {}, supported {}",
        win.type_().name(),
        win.is_realized(),
        win.is_mapped(),
        unsafe { gtk_layer_is_supported() }
    );
    if win.is_realized() {
        eprintln!("tweak: layer-shell: too late, the window is already realized");
        return;
    }
    let ptr: GtkWindowPtr = win.to_glib_none().0;
    // SAFETY: `ptr` is a live GtkWindow, not yet realized, on the GTK thread.
    unsafe {
        gtk_layer_init_for_window(ptr);
        gtk_layer_set_namespace(ptr, c"spike-panel".as_ptr());
        gtk_layer_set_layer(ptr, 2); // TOP
        gtk_layer_set_anchor(ptr, 0, 1); // LEFT
        gtk_layer_set_anchor(ptr, 1, 1); // RIGHT
        gtk_layer_set_anchor(ptr, 2, 1); // TOP
        gtk_layer_auto_exclusive_zone_enable(ptr);
        gtk_layer_set_keyboard_mode(ptr, 2); // ON_DEMAND
    }
    eprintln!("tweak: layer-shell: initialised");
}
