//! Step 6: text in many scripts, a right-to-left field and a field for input-method testing.

use rune::tok::{Theme, type_};
use rune::{El, ScrollSpec, col, row, text, text_input};

use crate::State;

pub const SAMPLES: [(&str, &str); 10] = [
    ("Latin", "The quick brown fox jumps over the lazy dog."),
    ("Arabic", "مرحبا بالعالم، هذا نص عربي للاختبار."),
    ("Hebrew", "שלום עולם, זהו טקסט בעברית."),
    ("Mixed", "Rouge يدعم العربية and English in one line (123)."),
    ("Chinese", "你好，世界。这是中文文本。"),
    ("Japanese", "こんにちは世界。日本語のテキスト。"),
    ("Korean", "안녕하세요 세계. 한국어 텍스트입니다. 가나다라마바사"),
    ("Devanagari", "नमस्ते दुनिया। यह हिन्दी पाठ है।"),
    ("Thai", "สวัสดีชาวโลก นี่คือข้อความภาษาไทย"),
    ("Emoji", "Emoji: 😀 👍🏽 👩‍👩‍👧 🇫🇷 ❤️"),
];

pub fn screen(s: &State, t: Theme, dark: bool) -> El {
    let samples = SAMPLES.iter().fold(col().gap(6.0), |c, (name, sample)| {
        c.child(row().gap(12.0).center_y()
            .child(text(*name).font(type_::LABEL).color(t.text_secondary).w(100.0))
            .child(text(*sample).key(format!("sample-{name}")).font(type_::BODY).color(t.text)))
    });
    let field = |edit, key: &'static str, label: &'static str| {
        text_input(edit, type_::BODY).color(t.text).key(key).label(label).w(460.0)
            .px(10.0).py(6.0).radius(8.0).fill(t.card).border(1.0, t.separator)
    };
    col().gap(14.0)
        .child(samples)
        .child(text("Right-to-left field").font(type_::LABEL).color(t.text_secondary))
        .child(field(&s.rtl_field, "rtl-field", "Arabic text").on_edit(|s: &mut State| &mut s.rtl_field))
        .child(text("Input-method field").font(type_::LABEL).color(t.text_secondary))
        .child(field(&s.cjk_field, "ime-field", "Input method text")
            .placeholder("Type with an input method", t.text_secondary)
            .on_edit(|s: &mut State| &mut s.cjk_field))
        .child(text("Rune-drawn and AppKit fields on the same state").role("heading").level(2).font(type_::LABEL).color(t.text))
        .child(crate::nativeui::text_pairs(s, t, dark))
        .scroll(ScrollSpec::default()).h_full().min_h(0.0)
}
