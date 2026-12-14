//! Step 2: a counter, a text field, derived state, an async load and a list.

use gtk::prelude::*;
use relm4::factory::FactoryVecDeque;
use relm4::prelude::*;

const FRUITS: [&str; 12] = ["Apple", "Apricot", "Banana", "Blueberry", "Cherry", "Date", "Fig", "Grape", "Kiwi", "Lemon", "Mango", "Orange"];

pub struct Basics {
    count: i32,
    name: String,
    loading: bool,
    loaded: FactoryVecDeque<Loaded>,
    fruits: gtk::StringList,
    filter: gtk::CustomFilter,
}

#[derive(Debug)]
pub enum Msg {
    Inc,
    Dec,
    Name(String),
    Load,
    Loaded(Vec<String>),
}

#[relm4::component(pub)]
impl SimpleComponent for Basics {
    type Init = ();
    type Input = Msg;
    type Output = ();

    view! {
        gtk::ScrolledWindow {
            set_hscrollbar_policy: gtk::PolicyType::Never,
            gtk::Box {
                set_orientation: gtk::Orientation::Vertical,
                add_css_class: "page",
                set_spacing: 18,

                gtk::Label { set_label: "Basics", add_css_class: "title", set_xalign: 0.0 },

                gtk::Box {
                    set_spacing: 18,
                    set_homogeneous: true,

                    // Counter
                    gtk::Box {
                        set_orientation: gtk::Orientation::Vertical,
                        add_css_class: "card",
                        set_spacing: 10,
                        gtk::Label { set_label: "Counter", add_css_class: "heading", set_xalign: 0.0 },
                        gtk::Label {
                            add_css_class: "big",
                            set_xalign: 0.0,
                            #[watch]
                            set_label: &model.count.to_string(),
                        },
                        gtk::Box {
                            set_spacing: 8,
                            gtk::Button { set_label: "−", set_widget_name: "counter-dec", connect_clicked => Msg::Dec },
                            gtk::Button { set_label: "+", add_css_class: "primary", set_widget_name: "counter-inc", connect_clicked => Msg::Inc },
                        },
                        // Derived state: computed from the model at view time.
                        gtk::Label {
                            add_css_class: "dim",
                            set_xalign: 0.0,
                            #[watch]
                            set_label: &format!("{} is {}; doubled {}", model.count, if model.count % 2 == 0 { "even" } else { "odd" }, model.count * 2),
                        },
                    },

                    // Text field with derived state
                    gtk::Box {
                        set_orientation: gtk::Orientation::Vertical,
                        add_css_class: "card",
                        set_spacing: 10,
                        gtk::Label { set_label: "Text field", add_css_class: "heading", set_xalign: 0.0 },
                        gtk::Entry {
                            set_placeholder_text: Some("Type a name"),
                            set_widget_name: "name-field",
                            connect_changed[sender] => move |e| sender.input(Msg::Name(e.text().to_string())),
                        },
                        gtk::Label {
                            set_xalign: 0.0,
                            set_wrap: true,
                            #[watch]
                            set_label: &if model.name.is_empty() { "Hello, stranger.".to_string() } else {
                                format!("Hello, {}! {} characters, reversed: {}", model.name, model.name.chars().count(), model.name.chars().rev().collect::<String>())
                            },
                        },
                    },
                },

                gtk::Box {
                    set_spacing: 18,
                    set_homogeneous: true,

                    // Async load
                    gtk::Box {
                        set_orientation: gtk::Orientation::Vertical,
                        add_css_class: "card",
                        set_spacing: 10,
                        gtk::Label { set_label: "Async load", add_css_class: "heading", set_xalign: 0.0 },
                        gtk::Box {
                            set_spacing: 10,
                            gtk::Button {
                                set_label: "Load",
                                set_widget_name: "load",
                                #[watch]
                                set_sensitive: !model.loading,
                                connect_clicked => Msg::Load,
                            },
                            gtk::Label {
                                add_css_class: "dim",
                                #[watch]
                                set_label: if model.loading { "Loading…" } else if model.loaded.is_empty() { "Not loaded" } else { "Loaded" },
                            },
                        },
                        #[local_ref]
                        loaded_box -> gtk::Box {
                            set_orientation: gtk::Orientation::Vertical,
                            set_spacing: 4,
                        },
                    },

                    // A list filtered by the text field (GTK's filter model)
                    gtk::Box {
                        set_orientation: gtk::Orientation::Vertical,
                        add_css_class: "card",
                        set_spacing: 10,
                        gtk::Label { set_label: "List filtered by the name", add_css_class: "heading", set_xalign: 0.0 },
                        gtk::ScrolledWindow {
                            set_min_content_height: 200,
                            #[local_ref]
                            fruit_view -> gtk::ListView {},
                        },
                    },
                },
            }
        }
    }

    fn init(_: (), root: Self::Root, sender: ComponentSender<Self>) -> ComponentParts<Self> {
        let loaded = FactoryVecDeque::builder().launch(gtk::Box::default()).detach();
        let fruits = gtk::StringList::new(&FRUITS);
        let filter = gtk::CustomFilter::new(|_| true);
        let model = Basics { count: 0, name: String::new(), loading: false, loaded, fruits, filter };

        let filtered = gtk::FilterListModel::new(Some(model.fruits.clone()), Some(model.filter.clone()));
        let factory = gtk::SignalListItemFactory::new();
        factory.connect_setup(|_, item| {
            let item = item.downcast_ref::<gtk::ListItem>().unwrap();
            let label = gtk::Label::builder().xalign(0.0).build();
            item.property_expression("item").chain_property::<gtk::StringObject>("string").bind(&label, "label", gtk::Widget::NONE);
            item.set_child(Some(&label));
        });
        let fruit_view = gtk::ListView::new(Some(gtk::NoSelection::new(Some(filtered))), Some(factory));
        let loaded_box = model.loaded.widget();
        let widgets = view_output!();
        ComponentParts { model, widgets }
    }

    fn update(&mut self, msg: Msg, sender: ComponentSender<Self>) {
        match msg {
            Msg::Inc => self.count += 1,
            Msg::Dec => self.count -= 1,
            Msg::Name(n) => {
                let needle = n.to_lowercase();
                // Derived: the filter is a function of the text; GTK re-filters its model.
                self.filter.set_filter_func(move |o| {
                    let s = o.downcast_ref::<gtk::StringObject>().unwrap().string().to_lowercase();
                    s.contains(&needle)
                });
                self.name = n;
            }
            Msg::Load => {
                self.loading = true;
                // Async work on the GTK main loop (no thread): a timer stands in for I/O.
                relm4::spawn_local(async move {
                    gtk::glib::timeout_future(std::time::Duration::from_millis(700)).await;
                    sender.input(Msg::Loaded(vec!["First result".into(), "Second result".into(), "Third result".into()]));
                });
            }
            Msg::Loaded(v) => {
                self.loading = false;
                let mut g = self.loaded.guard();
                g.clear();
                for s in v {
                    g.push_back(s);
                }
            }
        }
    }
}

// A factory row: Relm4's component-per-row list (not virtualised).
#[derive(Debug)]
struct Loaded(String);

#[relm4::factory]
impl FactoryComponent for Loaded {
    type Init = String;
    type Input = ();
    type Output = ();
    type CommandOutput = ();
    type ParentWidget = gtk::Box;

    view! {
        gtk::Label { set_label: &format!("• {}", self.0), set_xalign: 0.0 }
    }

    fn init_model(s: String, _: &DynamicIndex, _: FactorySender<Self>) -> Self {
        Loaded(s)
    }
}
