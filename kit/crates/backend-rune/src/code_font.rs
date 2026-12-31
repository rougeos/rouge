//! The fonts behind the code font (D492) are read when a program first draws code text or a
//! terminal, so a program that draws neither holds none of them.
//!
//! Scripts wait for their letters (script_fonts.rs); here the trigger is the monospace font itself,
//! as a span of code takes the slot of the window and names no family of its own. A new list of
//! families takes effect before a frame only from a handler, so the batches are looked at as they
//! arrive, before anything of them is drawn. Text already on screen is shaped again, once, to the
//! same pixels.

use std::cell::Cell;
use std::sync::OnceLock;

use kit_core::protocol::{Kind, Op};
use serde_json::Value;

/// The sans list, and the code font's list with what stands behind it.
static FULL: OnceLock<(&str, &str)> = OnceLock::new();

thread_local! {
    static IS_TAKEN_UP: Cell<bool> = const { Cell::new(false) };
}

pub(crate) fn set(sans: &'static str, mono: &'static str) {
    let _ = FULL.set((sans, mono));
}

/// The lists to choose, when these operations bring the first code text of this thread.
pub(crate) fn first_in(ops: &[Op]) -> Option<(&'static str, &'static str)> {
    let full = *FULL.get()?;
    if IS_TAKEN_UP.get() || !ops.iter().any(writes_code) {
        return None;
    }
    IS_TAKEN_UP.set(true);
    #[cfg(feature = "test-hooks")]
    tell_run_fonts(full);
    Some(full)
}

/// For the fonts' check (mono_fonts.py): with KIT_TEST_RUN_FONTS, a list of words, says on
/// standard error which font the first run of each is drawn in as code, laid out by a text system
/// with the lists the windows are about to be given.
#[cfg(feature = "test-hooks")]
fn tell_run_fonts((sans, mono): (&str, &str)) {
    let Ok(words) = std::env::var("KIT_TEST_RUN_FONTS") else { return };
    let mut system = rune::text::TextSystem::new(&[], (sans, mono));
    for word in words.split(' ') {
        let layout = system.layout_rich(word, &[], rune::TextStyle::new(14.0, 400.0).mono(), 1.0, None);
        let family = rune::text::resolved_family_of(&rune::text::TextLayout::Single(layout));
        eprintln!("{}", serde_json::json!({"event": "run-font", "word": word, "family": family}));
    }
}

/// The lists to draw these operations in, on a thread that keeps a runtime of its own.
pub(crate) fn families_for(ops: &[Op]) -> Option<(&'static str, &'static str)> {
    FULL.get().copied().filter(|_| ops.iter().any(writes_code))
}

fn writes_code(op: &Op) -> bool {
    let in_props = |props: &serde_json::Map<String, Value>| ["tw", "template"].iter().any(|k| props.get(*k).is_some_and(says_mono));
    match op {
        Op::Create { kind, props, classes, .. } => {
            *kind == Kind::Terminal || classes.as_ref().is_some_and(|c| says_mono(&c.sent)) || in_props(props)
        }
        Op::Patch { changes, classes, .. } => classes.iter().flatten().any(|c| says_mono(&c.sent)) || in_props(changes),
        _ => false,
    }
}

/// Whether a style, or a template with its styles, asks for the monospace font anywhere in it: in
/// the element's own look, in that of a state (`hover`) or of a row's case.
fn says_mono(v: &Value) -> bool {
    match v {
        Value::Object(m) => m.get("mono") == Some(&Value::Bool(true)) || m.values().any(says_mono),
        Value::Array(a) => a.iter().any(says_mono),
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use kit_core::protocol::decode_batch;

    use super::*;
    use crate::Host;

    fn writes(ops: &str) -> bool {
        decode_batch(&format!(r#"{{"ops":{ops}}}"#)).unwrap().ops.iter().any(writes_code)
    }

    #[test]
    fn code_text_is_seen_wherever_a_look_can_ask_for_it() {
        for ops in [
            r#"[["c",1,"terminal",{}]]"#,
            r#"[["c",1,"text",{"tw":{"mono":true}}]]"#,
            r#"[["c",1,"view",{"tw":{"hover":{"mono":true}}}]]"#,
            r#"[["st",1,{"mono":true}],["c",1,"text",{"tws":1}]]"#,
            r#"[["st",1,{"mono":true}],["u",1,{"tws":1}]]"#,
            r#"[["u",1,{"tw":{"mono":true}}]]"#,
            r#"[["c",1,"tlist",{"template":{"node":{"tw":{"mono":true}}}}]]"#,
        ] {
            assert!(writes(ops), "{ops}");
        }
        for ops in [
            r#"[["c",1,"text",{"text":"mono","tw":{"mono":false}}]]"#,
            r#"[["c",1,"view",{"tw":{"size":12}}],["t",2,"mono"],["a",0,1,0]]"#,
        ] {
            assert!(!writes(ops), "{ops}");
        }
    }

    const SIZE: (f32, f32) = (320.0, 240.0);
    const LATIN: &str = "let n != 0 => a -> b";
    const OTHER: &str = "Ж разбирает ❯";

    fn ops(ops: &[serde_json::Value]) -> kit_core::protocol::Batch {
        decode_batch(&serde_json::json!({ "ops": ops }).to_string()).unwrap()
    }

    /// A window of ordinary text, then what each case adds below it.
    fn page() -> Vec<serde_json::Value> {
        use serde_json::json;
        vec![
            json!(["c", 1, "view", {"tw": {"dir": "col", "w": 320, "h": 240}}]),
            json!(["c", 2, "text", {"text": "Ordinary text, drawn before any code: Ω≈ разбирает"}]),
            json!(["a", 1, 2, 0]),
            json!(["a", 0, 1, 0]),
        ]
    }

    fn cases() -> Vec<(&'static str, Vec<serde_json::Value>)> {
        use serde_json::json;
        let line = |id: u32, text: &str| json!(["c", id, "text", {"id": format!("t{id}"), "text": text, "tw": {"mono": true}}]);
        vec![
            ("a code view", vec![
                json!(["c", 10, "view", {"id": "code", "tw": {"dir": "col"}}]),
                line(11, LATIN), line(12, OTHER), line(13, "  0O1lI :: {}"),
                json!(["a", 10, 11, 0]), json!(["a", 10, 12, 0]), json!(["a", 10, 13, 0]), json!(["a", 1, 10, 0]),
            ]),
            ("inline code in a paragraph", vec![
                json!(["c", 10, "text", {"id": "code"}]),
                json!(["c", 11, "raw", {}]), json!(["t", 11, "Run "]),
                json!(["c", 12, "text", {"tw": {"mono": true}}]), json!(["c", 13, "raw", {}]), json!(["t", 13, "git log ❯ Ж"]),
                json!(["c", 14, "raw", {}]), json!(["t", 14, " to see it."]),
                json!(["a", 12, 13, 0]), json!(["a", 10, 11, 0]), json!(["a", 10, 12, 0]), json!(["a", 10, 14, 0]), json!(["a", 1, 10, 0]),
            ]),
            ("a terminal", vec![
                json!(["c", 10, "terminal", {"id": "code", "source": "code-font", "tw": {"w": 320, "h": 120}}]),
                json!(["a", 1, 10, 0]),
            ]),
        ]
    }

    fn runtime(families: (&'static str, &'static str), first: Vec<serde_json::Value>) -> rune::Runtime<Host> {
        let mut spec = rune::AppSpec::<Host>::new("code", SIZE, Host::default, crate::view::view);
        spec.families = families;
        let mut rt = rune::App::new(spec).presence_opt_in(true).headless_runtime(SIZE, rune::Env::new(false, 1.0));
        arrive(&mut rt, ops(&first));
        rt
    }

    fn arrive(rt: &mut rune::Runtime<Host>, batch: kit_core::protocol::Batch) {
        rt.update(move |h, tx| {
            h.apply_batch(batch, &std::rc::Rc::new(crate::host::Landing { input: None, batch: 0 }), tx);
        });
    }

    fn picture(rt: &mut rune::Runtime<Host>, at: f64) -> Vec<u8> {
        rt.frame(at);
        let mut pixels = vec![0u8; SIZE.0 as usize * SIZE.1 as usize * 4];
        rune::render::cpu_boot::CpuPainter::new(1).paint_runtime(rt, (SIZE.0 as u32, SIZE.1 as u32), &mut pixels).expect("drawn");
        pixels
    }

    fn differing_rows(a: &[u8], b: &[u8]) -> Vec<usize> {
        let row = SIZE.0 as usize * 4;
        a.chunks(row).zip(b.chunks(row)).enumerate().filter_map(|(y, (a, b))| (a != b).then_some(y)).collect()
    }

    /// Code text that comes to a window late is right in its first frame, as in a window that had
    /// every font from the start, and the text drawn before it keeps every pixel.
    #[test]
    fn the_first_frame_with_code_is_right_and_moves_nothing() {
        const START: (&str, &str) = ("sans-serif", "CommitMonoV143, monospace");
        const FULL_LIST: (&str, &str) = ("sans-serif", "CommitMonoV143, Noto Sans Mono, DejaVu Sans Mono, monospace");
        assert!(!rune::text::add_font(include_bytes!("../../../fonts/files/CommitMono-VF.ttf").as_slice()).is_empty());
        set(FULL_LIST.0, FULL_LIST.1);
        for (name, added) in cases() {
            let _terminal = (name == "a terminal").then(|| {
                crate::terminal::choose_engine();
                let terminal = kit_core::terminal::open("code-font", std::sync::Arc::new(|_, _| {}));
                terminal.go_live();
                // A line each for the stand-in engine, which reads a script; the built one prints it as
                // it is.
                terminal.write(format!("p {LATIN}\nn\np {OTHER}\n").into_bytes());
                std::thread::sleep(std::time::Duration::from_millis(500));
                terminal
            });
            // Each on a thread of its own: the families chosen are a thread's.
            let late = added.clone();
            let (before, first, next, top) = std::thread::spawn(move || {
                rune::credentials::scoped_headless(|| {
                    let mut rt = runtime(START, page());
                    picture(&mut rt, 0.0);
                    let before = picture(&mut rt, 0.016);
                    assert_eq!(rt.font_families().1, START.1, "no code yet");
                    arrive(&mut rt, ops(&late));
                    let first = picture(&mut rt, 0.032);
                    assert_eq!(rt.font_families().1, FULL_LIST.1);
                    let next = picture(&mut rt, 0.048);
                    let top = rt.presented("code").expect("the code is laid out").0[1];
                    // Once: code that comes after asks for nothing.
                    assert_eq!(first_in(&ops(&late).ops), None, "asked twice");
                    (before, first, next, top as usize)
                })
            })
            .join()
            .unwrap();
            let mut all = page();
            all.extend(added);
            let reference = std::thread::spawn(move || {
                rune::credentials::scoped_headless(|| {
                    let mut rt = runtime(FULL_LIST, all);
                    picture(&mut rt, 0.0);
                    picture(&mut rt, 0.016)
                })
            })
            .join()
            .unwrap();
            assert_eq!(differing_rows(&first, &next), Vec::<usize>::new(), "{name}: something moved after the first frame");
            assert_eq!(differing_rows(&first, &reference), Vec::<usize>::new(), "{name}: the first frame is not as with every font from the start");
            let above: Vec<usize> = differing_rows(&before, &first).into_iter().filter(|y| *y < top).collect();
            assert_eq!(above, Vec::<usize>::new(), "{name}: the text drawn before changed");
            assert!(!differing_rows(&before, &first).is_empty(), "{name}: the code is drawn");
        }
    }
}
