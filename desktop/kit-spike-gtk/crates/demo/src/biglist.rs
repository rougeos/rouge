//! Step 3b: 10,000 rows from SQLite in GTK's virtualised ListView. The live query is subscribed
//! only while the page is on screen ("no query, no subscription").

use crate::model::{self, Item, RowObject};
use gtk::glib;
use gtk::prelude::*;
use livedb::{Db, ListSync, Query, Subscription};
use relm4::prelude::*;
use std::cell::RefCell;
use std::rc::Rc;
use std::time::Instant;

pub struct BigList {
    status: String,
}

#[derive(Debug)]
pub enum Msg {
    Status(String),
}

#[relm4::component(pub)]
impl SimpleComponent for BigList {
    type Init = Db;
    type Input = Msg;
    type Output = ();

    view! {
        gtk::Box {
            set_orientation: gtk::Orientation::Vertical,
            add_css_class: "page",
            set_spacing: 16,
            gtk::Box {
                gtk::Label { set_label: "10,000 rows", add_css_class: "title", set_xalign: 0.0, set_hexpand: true },
                gtk::Label { add_css_class: "dim", set_widget_name: "big-status", #[watch] set_label: &model.status },
            },
            gtk::ScrolledWindow {
                set_vexpand: true,
                add_css_class: "card",
                #[local_ref]
                list_view -> gtk::ListView { set_widget_name: "big-list" },
            },
        }
    }

    fn init(db: Db, root: Self::Root, sender: ComponentSender<Self>) -> ComponentParts<Self> {
        let sync = ListSync::new(|i: &Rc<Item>| RowObject::from_item(i), |o: &RowObject, i: &Rc<Item>| o.update_item(i));
        let factory = gtk::SignalListItemFactory::new();
        let d = db.clone();
        factory.connect_setup(move |_, item| {
            let item = item.downcast_ref::<gtk::ListItem>().unwrap();
            let row = gtk::Box::builder().spacing(12).css_classes(["task-row"]).build();
            let label = gtk::Label::builder().xalign(0.0).hexpand(true).build();
            let value = gtk::Label::builder().css_classes(["pill"]).build();
            let bump = gtk::Button::builder().label("+1").css_classes(["flat"]).build();
            let obj = item.property_expression("item");
            obj.chain_property::<RowObject>("title").bind(&label, "label", gtk::Widget::NONE);
            obj.chain_property::<RowObject>("value").chain_closure::<String>(gtk::glib::closure!(|_: Option<gtk::glib::Object>, v: i64| v.to_string())).bind(&value, "label", gtk::Widget::NONE);
            let it = item.clone();
            let d = d.clone();
            bump.connect_clicked(move |_| {
                if let Some(o) = it.item().and_downcast::<RowObject>() {
                    model::bump_item(&d, o.id());
                }
            });
            row.append(&label);
            row.append(&value);
            row.append(&bump);
            item.set_child(Some(&row));
        });
        let list_view = gtk::ListView::new(Some(gtk::NoSelection::new(Some(sync.store.clone()))), Some(factory));
        let model = BigList { status: "not loaded".into() };
        let widgets = view_output!();

        // Subscribe while mapped, unsubscribe when hidden.
        let sub: Rc<RefCell<Option<Subscription>>> = Default::default();
        let (s2, sync2, db2) = (sub.clone(), sync.clone(), db.clone());
        let snd = sender.clone();
        root.connect_map(move |_| {
            let t = Instant::now();
            let sy = sync2.clone();
            let (rows, s) = db2.live(Query::<Item>::select("ORDER BY id", vec![]), move |r| {
                sy.set(r);
            });
            let read = t.elapsed();
            sync2.set(&rows);
            snd.input(Msg::Status(format!("{} rows; query {:.1} ms, model {:.1} ms", rows.len(), read.as_secs_f64() * 1e3, (t.elapsed() - read).as_secs_f64() * 1e3)));
            *s2.borrow_mut() = Some(s);
        });
        root.connect_unmap(move |_| {
            sub.borrow_mut().take();
        });
        ComponentParts { model, widgets }
    }

    fn update(&mut self, msg: Msg, _: ComponentSender<Self>) {
        match msg {
            Msg::Status(s) => self.status = s,
        }
    }
}
