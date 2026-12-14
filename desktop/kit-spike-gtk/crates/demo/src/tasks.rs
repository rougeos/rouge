//! Step 3: a task list driven by SQLite through live queries (specs/10-reactive-data.md).
//! The list is a virtualised GTK ListView over a ListStore kept in step with the live result by
//! row key: a one-row change sets that row object's properties and nothing else redraws.

use crate::model::{self, RowObject, Task};
use gtk::prelude::*;
use livedb::{Db, ListSync, Rows, Subscription};
use relm4::prelude::*;
use std::rc::Rc;

pub struct Tasks {
    db: Db,
    draft: String,
    filter: String,
    open: usize,
    total: usize,
    sync: Rc<ListSync<Task, RowObject>>,
    tasks_sub: Option<Subscription>,
    _filter_sub: Subscription,
    _count_sub: Subscription,
}

#[derive(Debug)]
pub enum Msg {
    Draft(String),
    Add,
    SetFilter(&'static str),
    FilterChanged(String),
    Counts(usize, usize),
    ClearDone,
}

#[relm4::component(pub)]
impl SimpleComponent for Tasks {
    type Init = Db;
    type Input = Msg;
    type Output = ();

    view! {
        gtk::Box {
            set_orientation: gtk::Orientation::Vertical,
            add_css_class: "page",
            set_spacing: 16,

            gtk::Box {
                set_spacing: 12,
                gtk::Label { set_label: "Tasks", add_css_class: "title", set_xalign: 0.0, set_hexpand: true },
                gtk::Label {
                    add_css_class: "pill",
                    set_widget_name: "task-count",
                    #[watch]
                    set_label: &format!("{} open of {}", model.open, model.total),
                },
            },

            gtk::Box {
                set_spacing: 8,
                #[name = "entry"]
                gtk::Entry {
                    set_hexpand: true,
                    set_placeholder_text: Some("New task"),
                    set_widget_name: "new-task",
                    #[track = "model.draft.is_empty()"]
                    set_text: &model.draft,
                    connect_changed[sender] => move |e| sender.input(Msg::Draft(e.text().to_string())),
                    connect_activate => Msg::Add,
                },
                gtk::Button { set_label: "Add", add_css_class: "primary", set_widget_name: "add-task", connect_clicked => Msg::Add },
            },

            gtk::Box {
                set_spacing: 6,
                gtk::ToggleButton { set_label: "All", add_css_class: "nav", set_widget_name: "filter-all",
                    #[watch] set_active: model.filter == "all", connect_clicked => Msg::SetFilter("all") },
                gtk::ToggleButton { set_label: "Open", add_css_class: "nav", set_widget_name: "filter-open",
                    #[watch] set_active: model.filter == "open", connect_clicked => Msg::SetFilter("open") },
                gtk::ToggleButton { set_label: "Done", add_css_class: "nav", set_widget_name: "filter-done",
                    #[watch] set_active: model.filter == "done", connect_clicked => Msg::SetFilter("done") },
                gtk::Box { set_hexpand: true },
                gtk::Button { set_label: "Clear done", add_css_class: "flat", set_widget_name: "clear-done", connect_clicked => Msg::ClearDone },
            },

            gtk::ScrolledWindow {
                set_vexpand: true,
                add_css_class: "card",
                #[local_ref]
                list_view -> gtk::ListView {
                    set_widget_name: "task-list",
                },
            },
        }
    }

    fn init(db: Db, root: Self::Root, sender: ComponentSender<Self>) -> ComponentParts<Self> {
        let sync = ListSync::new(|t: &Rc<Task>| RowObject::from_task(t), |o: &RowObject, t: &Rc<Task>| o.update_task(t));

        // UI state in a table: the filter is a row, read live.
        let s = sender.clone();
        let (f, filter_sub) = db.live(model::ui_state_query("tasks.filter"), move |r| {
            if let Some(r) = r.first() {
                s.input(Msg::FilterChanged(r.value.clone()));
            }
        });
        let filter = f.first().map(|r| r.value.clone()).unwrap_or_else(|| "all".into());

        // Counts: a second live query on the same table (derived, not stored).
        let s = sender.clone();
        let count = move |r: &Rows<Task>| (r.iter().filter(|t| !t.done).count(), r.len());
        let (all, count_sub) = db.live(model::tasks_query("all"), move |r| {
            let (o, t) = count(r);
            s.input(Msg::Counts(o, t));
        });
        let (open, total) = count(&all);

        let mut model = Tasks { db: db.clone(), draft: String::new(), filter, open, total, sync, tasks_sub: None, _filter_sub: filter_sub, _count_sub: count_sub };
        model.subscribe();

        let list_view = gtk::ListView::new(Some(gtk::NoSelection::new(Some(model.sync.store.clone()))), Some(row_factory(&db)));
        let widgets = view_output!();
        ComponentParts { model, widgets }
    }

    fn update(&mut self, msg: Msg, _: ComponentSender<Self>) {
        match msg {
            Msg::Draft(d) => self.draft = d,
            Msg::Add => {
                let t = self.draft.trim().to_string();
                if !t.is_empty() {
                    model::add_task(&self.db, &t);
                    self.draft.clear();
                }
            }
            Msg::SetFilter(f) => model::set_ui(&self.db, "tasks.filter", f),
            Msg::FilterChanged(f) => {
                if f != self.filter {
                    self.filter = f;
                    self.subscribe();
                }
            }
            Msg::Counts(o, t) => {
                self.open = o;
                self.total = t;
            }
            Msg::ClearDone => model::clear_done(&self.db),
        }
    }
}

impl Tasks {
    /// (Re)subscribe the list to the query for the current filter.
    fn subscribe(&mut self) {
        let sync = self.sync.clone();
        self.tasks_sub = None;
        let (rows, sub) = self.db.live(model::tasks_query(&self.filter), move |r| {
            let (updated, spliced) = sync.set(r);
            if std::env::var_os("LIVEDB_LOG").is_some() {
                eprintln!("tasks: {updated} updated in place, {spliced} spliced");
            }
        });
        self.sync.set(&rows);
        self.tasks_sub = Some(sub);
    }
}

/// One row: a check button, the title and a delete button, bound to the row object's
/// properties through expressions, so a row widget follows whatever object it is given.
fn row_factory(db: &Db) -> gtk::SignalListItemFactory {
    let factory = gtk::SignalListItemFactory::new();
    let db = db.clone();
    factory.connect_setup(move |_, item| {
        let item = item.downcast_ref::<gtk::ListItem>().unwrap();
        let row = gtk::Box::builder().spacing(10).css_classes(["task-row"]).build();
        let check = gtk::CheckButton::new();
        let title = gtk::Label::builder().xalign(0.0).hexpand(true).css_classes(["task-title"]).build();
        let del = gtk::Button::builder().label("Delete").css_classes(["flat"]).build();
        let obj = item.property_expression("item");
        obj.chain_property::<RowObject>("title").bind(&title, "label", gtk::Widget::NONE);
        obj.chain_property::<RowObject>("done").bind(&check, "active", gtk::Widget::NONE);
        // Accessible names follow the data too, so agents can find a row's controls.
        obj.chain_property::<RowObject>("title").bind(&check, "tooltip-text", gtk::Widget::NONE);
        let d = db.clone();
        let it = item.clone();
        check.connect_toggled(move |c| {
            if let Some(o) = it.item().and_downcast::<RowObject>() {
                if o.done() != c.is_active() {
                    model::set_done(&d, o.id(), c.is_active());
                }
            }
        });
        let d = db.clone();
        let it = item.clone();
        del.connect_clicked(move |_| {
            if let Some(o) = it.item().and_downcast::<RowObject>() {
                model::delete_task(&d, o.id());
            }
        });
        let r = row.clone();
        check.connect_active_notify(move |c| {
            if c.is_active() { r.add_css_class("done") } else { r.remove_css_class("done") }
        });
        row.append(&check);
        row.append(&title);
        row.append(&del);
        item.set_child(Some(&row));
    });
    factory.connect_bind(|_, item| {
        let item = item.downcast_ref::<gtk::ListItem>().unwrap();
        if let (Some(o), Some(row)) = (item.item().and_downcast::<RowObject>(), item.child()) {
            // Stable ids for agents: the row's controls carry the task id.
            let mut c = row.first_child();
            let mut i = 0;
            while let Some(w) = c {
                crate::agent::set_id(&w, &format!("task-{}-{}", o.id(), ["done", "title", "delete"][i]));
                i += 1;
                c = w.next_sibling();
            }
            row.update_property(&[gtk::accessible::Property::Label(&o.title())]);
        }
    });
    factory
}
