//! Baseline for the editor check: a small view written builder-style with gtk4-rs,
//! no macro. Copied into a scratch copy of the gtk-rs proof's demo crate as
//! `src/builder.rs` (see README.md), so it builds against a crate already cached.
#![allow(dead_code)]

use std::cell::Cell;
use std::rc::Rc;

use gtk::prelude::*;

pub fn counter_view() -> gtk::Box {
    let count = Rc::new(Cell::new(0));
    let label = gtk::Label::builder().label("Clicked 0 times").css_classes(["big"]).xalign(0.0).build();
    let button = gtk::Button::builder().label("Click me").css_classes(["primary"]).sensitive(true).build();
    let reset = gtk::Button::builder().label("Reset").build();
    {
        let label = label.clone();
        let count = count.clone();
        button.connect_clicked(move |_| {
            count.set(count.get() + 1);
            label.set_label(&format!("Clicked {} times", count.get()));
        });
    }
    let row = gtk::Box::builder().orientation(gtk::Orientation::Horizontal).spacing(8).build();
    row.append(&button);
    row.append(&reset);
    let page = gtk::Box::builder().orientation(gtk::Orientation::Vertical).spacing(12).build();
    page.append(&label);
    page.append(&row);
    page
}
