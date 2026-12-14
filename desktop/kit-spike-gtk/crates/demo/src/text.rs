//! Step 6: complex text. Static samples in many scripts, a right-to-left field, a mixed-direction
//! field and a multi-line editor, all with GTK's own Pango text stack and input-method support.

use gtk::prelude::*;
use relm4::prelude::*;

pub const SAMPLES: [(&str, &str); 9] = [
    ("Arabic", "مرحبا بالعالم، هذا نص عربي للتجربة"),
    ("Hebrew", "שלום עולם, זהו טקסט בעברית"),
    ("Mixed", "The word مرحبا means hello, and שלום 123 too."),
    ("Chinese", "你好，世界。简体中文与繁體中文"),
    ("Japanese", "こんにちは世界、カタカナと漢字"),
    ("Korean", "안녕하세요 세계, 한국어 문장입니다"),
    ("Devanagari", "नमस्ते दुनिया, यह हिन्दी है"),
    ("Thai", "สวัสดีชาวโลก นี่คือภาษาไทยที่ไม่มีช่องว่างระหว่างคำ"),
    ("Emoji", "Emoji 👋🏽 👨‍👩‍👧‍👦 🇫🇷 🧑🏿‍🚀 ❤️‍🔥"),
];

pub struct Text;

#[relm4::component(pub)]
impl SimpleComponent for Text {
    type Init = ();
    type Input = ();
    type Output = ();

    view! {
        gtk::ScrolledWindow {
            set_hscrollbar_policy: gtk::PolicyType::Never,
            gtk::Box {
                set_orientation: gtk::Orientation::Vertical,
                add_css_class: "page",
                set_spacing: 14,
                gtk::Label { set_label: "Text", add_css_class: "title", set_xalign: 0.0 },

                #[name = "samples"]
                gtk::Grid {
                    add_css_class: "card",
                    set_row_spacing: 8,
                    set_column_spacing: 18,
                },

                gtk::Box {
                    set_orientation: gtk::Orientation::Vertical,
                    add_css_class: "card",
                    set_spacing: 10,
                    gtk::Label { set_label: "Right-to-left field (Arabic)", add_css_class: "heading", set_xalign: 0.0 },
                    gtk::Entry {
                        add_css_class: "rtl-entry",
                        set_widget_name: "rtl-field",
                        set_text: "مرحبا بالعالم",
                    },
                    gtk::Label { set_label: "Mixed-direction field", add_css_class: "heading", set_xalign: 0.0 },
                    gtk::Entry {
                        set_widget_name: "mixed-field",
                        set_text: "abc אבג def 123",
                    },
                    gtk::Label { set_label: "Input method field (try Pinyin)", add_css_class: "heading", set_xalign: 0.0 },
                    gtk::Entry {
                        set_widget_name: "ime-field",
                        set_placeholder_text: Some("中文输入"),
                    },
                    gtk::Label { set_label: "Multi-line editor", add_css_class: "heading", set_xalign: 0.0 },
                    gtk::TextView {
                        set_widget_name: "editor",
                        set_wrap_mode: gtk::WrapMode::WordChar,
                        set_top_margin: 8, set_bottom_margin: 8, set_left_margin: 12, set_right_margin: 12,
                        set_height_request: 90,
                        #[wrap(Some)]
                        set_buffer = &gtk::TextBuffer {
                            set_text: "Edit me: English, עברית, العربية, 日本語, 한국어, हिन्दी, ไทย 🎉",
                        },
                    },
                },
            }
        }
    }

    fn init(_: (), root: Self::Root, _sender: ComponentSender<Self>) -> ComponentParts<Self> {
        let model = Text;
        let widgets = view_output!();
        for (i, (name, text)) in SAMPLES.iter().enumerate() {
            let n = gtk::Label::builder().label(*name).xalign(0.0).css_classes(["dim"]).build();
            let t = gtk::Label::builder().label(*text).xalign(0.0).selectable(true).wrap(true).css_classes(["sample"]).build();
            t.set_widget_name(&format!("sample-{}", name.to_lowercase()));
            widgets.samples.attach(&n, 0, i as i32, 1, 1);
            widgets.samples.attach(&t, 1, i as i32, 1, 1);
        }
        ComponentParts { model, widgets }
    }
}
