//! Step 6: text and internationalisation samples.

use dioxus_native::prelude::*;

const SAMPLES: &[(&str, &str, &str, &str)] = &[
    ("latin", "en", "ltr", "The quick brown fox jumps over the lazy dog. Ünïcödé àccents, ﬁ ligatures."),
    ("arabic", "ar", "rtl", "مرحبا بالعالم! هذا نص عربي للتجربة مع الأرقام ١٢٣ و 456."),
    ("hebrew", "he", "rtl", "שלום עולם! זהו טקסט בעברית לבדיקה."),
    ("bidi", "en", "ltr", "Mixed: Hello שלום world مرحبا 2026 end."),
    ("cjk-zh", "zh", "ltr", "你好，世界。这是中文排版测试。"),
    ("cjk-ja", "ja", "ltr", "こんにちは世界。日本語の組版テストです。カタカナ。"),
    ("cjk-ko", "ko", "ltr", "안녕하세요 세계. 한국어 텍스트 시험입니다."),
    ("devanagari", "hi", "ltr", "नमस्ते दुनिया। यह हिन्दी पाठ है: क्षत्रिय, द्विज, श्री।"),
    ("thai", "th", "ltr", "สวัสดีชาวโลก นี่คือข้อความภาษาไทยสำหรับทดสอบการตัดคำ"),
    ("emoji", "en", "ltr", "Emoji: 😀 👍🏽 👩‍💻 👨‍👩‍👧‍👦 🏳️‍🌈 🇫🇷 🇯🇵 ❤️‍🔥 1️⃣"),
];

#[component]
pub fn TextScreen() -> Element {
    let mut ltr = use_signal(|| "Hello שלום world مرحبا 123".to_string());
    let mut rtl = use_signal(|| "שלום world עולם 42".to_string());
    let mut ime = use_signal(String::new);
    rsx! {
        h1 { "Text & i18n" }
        section { class: "card samples",
            for (key, lang, dir, text) in SAMPLES.iter().copied() {
                div { key: "{key}", class: "sample",
                    span { class: "sample-key", "{key}" }
                    p { id: "sample-{key}", lang, dir, class: "sample-text", "{text}" }
                }
            }
        }
        section { class: "card",
            label { r#for: "bidi-input", "Bidirectional editing (LTR field)" }
            input { id: "bidi-input", r#type: "text", value: "{ltr}", oninput: move |e| ltr.set(e.value()) }
            label { r#for: "rtl-input", "Right-to-left field (dir=rtl)" }
            input { id: "rtl-input", r#type: "text", dir: "rtl", value: "{rtl}", oninput: move |e| rtl.set(e.value()) }
            label { r#for: "ime-input", "Input method target" }
            input { id: "ime-input", r#type: "text", placeholder: "Type with fcitx5", value: "{ime}", oninput: move |e| ime.set(e.value()) }
            p { id: "ime-echo", class: "muted", "Committed: {ime}" }
        }
    }
}
