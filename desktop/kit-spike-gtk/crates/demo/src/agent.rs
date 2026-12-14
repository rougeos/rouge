//! Stable ids for agents. GTK's AT-SPI backend answers the `AccessibleId` property with the
//! widget's GtkBuildable id, which only GtkBuilder sets (the "gtk-builder-set-id" object data of a GtkWidget).
//! A UI written in code has none, so we set the same data from the widget's name.

use gtk::glib::translate::ToGlibPtr;
use gtk::{glib, prelude::*};

/// Give a widget a stable id: its CSS name and its AT-SPI AccessibleId.
pub fn set_id(w: &impl IsA<gtk::Widget>, id: &str) {
    w.set_widget_name(id);
    unsafe {
        let obj: *mut glib::gobject_ffi::GObject = w.upcast_ref::<gtk::Widget>().upcast_ref::<glib::Object>().to_glib_none().0;
        let key = c"gtk-builder-set-id";
        let val = glib::ffi::g_strdup(id.to_glib_none().0);
        glib::gobject_ffi::g_object_set_data_full(obj, key.as_ptr(), val as _, Some(glib::ffi::g_free));
    }
}

/// Every widget below `root` that was given a name (`set_widget_name`) gets that name as its id.
pub fn sync_ids(root: &impl IsA<gtk::Widget>) {
    let root = root.upcast_ref::<gtk::Widget>();
    let name = root.widget_name();
    if !name.is_empty() && name != root.type_().name() {
        set_id(root, &name);
    }
    let mut c = root.first_child();
    while let Some(w) = c {
        sync_ids(&w);
        c = w.next_sibling();
    }
}
