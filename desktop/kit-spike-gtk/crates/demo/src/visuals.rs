//! Step 8: the look. Rounded corners and large soft shadows (CSS), a transition (CSS
//! `transition` on a class change), a continuous animation (CSS `@keyframes` plus a frame-clock
//! driven motion), and blur behind a translucent panel.
//!
//! GTK has no `backdrop-filter`. The panel here does it itself: a small widget that draws a
//! blurred copy of the widget behind it (a `WidgetPaintable`, `Snapshot::push_blur`) clipped to its
//! own rounded shape, then its translucent tint and content on top. This works within one window;
//! blur of other windows behind a panel is the compositor's job.

use gtk::prelude::*;
use gtk::{glib, graphene, gsk};
use relm4::prelude::*;

pub struct Visuals {
    big: bool,
    moving: bool,
    motion: std::rc::Rc<std::cell::Cell<bool>>,
    start_motion: Option<Box<dyn Fn()>>,
}

#[derive(Debug)]
pub enum Msg {
    Toggle,
    ToggleMotion,
}

#[relm4::component(pub)]
impl SimpleComponent for Visuals {
    type Init = ();
    type Input = Msg;
    type Output = ();

    view! {
        gtk::Box {
            set_orientation: gtk::Orientation::Vertical,
            add_css_class: "page",
            set_spacing: 18,
            gtk::Label { set_label: "Visuals", add_css_class: "title", set_xalign: 0.0 },

            gtk::Box {
                set_spacing: 24,
                gtk::Box {
                    add_css_class: "card",
                    set_orientation: gtk::Orientation::Vertical,
                    set_spacing: 8,
                    set_size_request: (220, -1),
                    gtk::Label { set_label: "Soft shadow", add_css_class: "heading", set_xalign: 0.0 },
                    gtk::Label { set_label: "20 px radius, 32 px blur", add_css_class: "dim", set_xalign: 0.0 },
                },
                gtk::Box {
                    add_css_class: "card", add_css_class: "lifted",
                    set_orientation: gtk::Orientation::Vertical,
                    set_spacing: 8,
                    set_size_request: (220, -1),
                    gtk::Label { set_label: "Lifted", add_css_class: "heading", set_xalign: 0.0 },
                    gtk::Label { set_label: "60 px blur, 28 px offset", add_css_class: "dim", set_xalign: 0.0 },
                },
                gtk::Box {
                    add_css_class: "card",
                    set_spacing: 14,
                    gtk::Box { add_css_class: "pulse", set_valign: gtk::Align::Center, set_widget_name: "pulse" },
                    gtk::Label { set_label: "CSS keyframes", add_css_class: "dim" },
                },
            },

            gtk::Box {
                set_spacing: 16,
                gtk::Button { set_label: "Transition", set_widget_name: "toggle-transition", connect_clicked => Msg::Toggle },
                gtk::Box {
                    add_css_class: "grow",
                    set_widget_name: "grow-box",
                    set_valign: gtk::Align::Center,
                    #[watch]
                    set_class_active: ("big", model.big),
                },
                gtk::Box { set_hexpand: true },
                gtk::Button {
                    set_widget_name: "toggle-motion",
                    #[watch]
                    set_label: if model.moving { "Stop motion" } else { "Start motion" },
                    connect_clicked => Msg::ToggleMotion,
                },
            },

            // Blur behind a translucent panel.
            gtk::Overlay {
                set_vexpand: true,
                #[name = "stage"]
                gtk::Fixed {
                    add_css_class: "stage",
                    set_overflow: gtk::Overflow::Hidden,
                },
                add_overlay = &glass_panel.clone() -> Glass {},
            },
        }
    }

    fn init(_: (), root: Self::Root, _sender: ComponentSender<Self>) -> ComponentParts<Self> {
        let moving = std::rc::Rc::new(std::cell::Cell::new(false));
        let model = Visuals { big: false, moving: true, motion: moving.clone(), start_motion: None };
        let glass_panel = Glass::new();
        let widgets = view_output!();

        let stage = widgets.stage.clone();
        let blobs: Vec<gtk::Box> = ["a", "b", "c"].iter().map(|c| gtk::Box::builder().css_classes(["blob", c]).build()).collect();
        for (i, b) in blobs.iter().enumerate() {
            stage.put(b, 60.0 + i as f64 * 180.0, 40.0);
        }
        // Continuous motion from the frame clock: moves while mapped and enabled, stops otherwise.
        // The callback stops itself (Break) when motion is off, so an idle page costs nothing.
        let blobs = std::rc::Rc::new(blobs);
        let st = stage.clone();
        let m = moving.clone();
        let start = move || {
            let (st2, blobs, m) = (st.clone(), blobs.clone(), m.clone());
            st.add_tick_callback(move |w, clock| {
                if !m.get() {
                    return glib::ControlFlow::Break;
                }
                let t = clock.frame_time() as f64 / 1e6;
                let wd = w.width().max(400) as f64;
                for (i, b) in blobs.iter().enumerate() {
                    let ph = t * (0.6 + i as f64 * 0.25) + i as f64 * 2.0;
                    st2.move_(b, (wd / 2.0 - 60.0) + (wd / 2.6) * ph.sin(), 60.0 + 50.0 * (ph * 1.3).cos());
                }
                glib::ControlFlow::Continue
            });
        };
        // Run only while the page is on screen. A tick callback keeps the frame clock running even
        // while its widget sits on a hidden stack page: before this, the app woke about 50 times a
        // second on the Tasks tab.
        let start = std::rc::Rc::new(start);
        let (s1, m1, m2) = (start.clone(), moving.clone(), moving.clone());
        let was_on = std::rc::Rc::new(std::cell::Cell::new(true));
        let w1 = was_on.clone();
        root.connect_map(|r| r.add_css_class("on-screen"));
        root.connect_unmap(|r| r.remove_css_class("on-screen"));
        stage.connect_map(move |_| {
            if w1.get() {
                m1.set(true);
                s1();
            }
        });
        stage.connect_unmap(move |_| {
            was_on.set(m2.get());
            m2.set(false);
        });
        let mut model = model;
        model.start_motion = Some(Box::new(move || start()));
        glass_panel.set_source(stage.upcast_ref());
        glass_panel.set_halign(gtk::Align::Center);
        glass_panel.set_valign(gtk::Align::Center);
        let inner = gtk::Box::builder().orientation(gtk::Orientation::Vertical).spacing(6).css_classes(["glass"]).build();
        inner.append(&gtk::Label::builder().label("Frosted panel").css_classes(["heading"]).xalign(0.0).build());
        inner.append(&gtk::Label::builder().label("The shapes behind me are blurred by GSK.").xalign(0.0).build());
        glass_panel.set_child(&inner);
        ComponentParts { model, widgets }
    }

    fn update(&mut self, msg: Msg, _: ComponentSender<Self>) {
        match msg {
            Msg::Toggle => self.big = !self.big,
            Msg::ToggleMotion => {
                self.moving = !self.moving;
                self.motion.set(self.moving);
                if self.moving {
                    (self.start_motion.as_ref().unwrap())();
                }
            }
        }
    }
}

// ---------------------------------------------------------------------------------------------
// Backdrop blur inside one window.

mod imp {
    use super::*;
    use gtk::subclass::prelude::*;
    use std::cell::{Cell, RefCell};

    pub struct Glass {
        pub source: RefCell<Option<(gtk::Widget, gtk::WidgetPaintable)>>,
        pub radius: Cell<f32>,
        pub blur: Cell<f64>,
    }

    impl Default for Glass {
        fn default() -> Self {
            Glass { source: Default::default(), radius: Cell::new(22.0), blur: Cell::new(24.0) }
        }
    }

    #[glib::object_subclass]
    impl ObjectSubclass for Glass {
        const NAME: &'static str = "DemoGlass";
        type Type = super::Glass;
        type ParentType = gtk::Widget;
        fn class_init(klass: &mut Self::Class) {
            klass.set_layout_manager_type::<gtk::BinLayout>();
            klass.set_css_name("glassblur");
        }
    }

    impl ObjectImpl for Glass {
        fn dispose(&self) {
            while let Some(c) = self.obj().first_child() {
                c.unparent();
            }
        }
    }

    impl WidgetImpl for Glass {
        fn snapshot(&self, snapshot: &gtk::Snapshot) {
            let w = self.obj();
            if let Some((src, paintable)) = self.source.borrow().as_ref() {
                if let Some(pt) = src.compute_point(&*w, &graphene::Point::new(0.0, 0.0)) {
                    let bounds = graphene::Rect::new(0.0, 0.0, w.width() as f32, w.height() as f32);
                    let r = graphene::Size::new(self.radius.get(), self.radius.get());
                    snapshot.push_rounded_clip(&gsk::RoundedRect::new(bounds, r, r, r, r));
                    snapshot.push_blur(self.blur.get());
                    snapshot.save();
                    snapshot.translate(&pt);
                    paintable.snapshot(snapshot, src.width() as f64, src.height() as f64);
                    snapshot.restore();
                    snapshot.pop();
                    snapshot.pop();
                }
            }
            self.parent_snapshot(snapshot);
        }
    }
}

glib::wrapper! {
    pub struct Glass(ObjectSubclass<imp::Glass>) @extends gtk::Widget, @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget;
}

impl Glass {
    pub fn new() -> Self {
        glib::Object::new()
    }
    pub fn set_source(&self, w: &gtk::Widget) {
        use gtk::subclass::prelude::*;
        let p = gtk::WidgetPaintable::new(Some(w));
        let me = self.downgrade();
        p.connect_invalidate_contents(move |_| {
            if let Some(me) = me.upgrade() {
                me.queue_draw();
            }
        });
        *self.imp().source.borrow_mut() = Some((w.clone(), p));
    }
    pub fn set_child(&self, c: &impl IsA<gtk::Widget>) {
        c.set_parent(self);
    }
}
