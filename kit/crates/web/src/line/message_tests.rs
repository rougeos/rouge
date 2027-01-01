use super::super::{Pixels, Plane};
use super::*;
use kit_core::surface::{Button, CursorPicture, Layer, Mods, Part};

fn part(from: usize, to: usize) -> Part {
    Part { from, to, is_chosen: true }
}

/// The words of number 1. A line that has to change here, but by a field more, is a new number
/// (`NUMBER`): an engine of last month still says and hears these.
fn to_engine() -> Vec<(ToEngine, &'static str)> {
    let size = SurfaceSize { width: 640.0, height: 480.5, scale: 2.0 };
    let mods = Mods { shift: true, ..Mods::default() };
    const MODS: &str = r#""mods":{"shift":true,"ctrl":false,"alt":false,"meta":false}"#;
    let input = |input: Input, words: String| (ToEngine::Input { page: 1, input }, &*format!(r#"{{"is":"input","page":1,"input":{words}}}"#).leak());
    vec![
        (ToEngine::Hello { number: 1, can: vec!["offers".into()], folder: "/f".into(), is_new: true, software: false, again: false }, r#"{"is":"hello","number":1,"can":["offers"],"folder":"/f","is_new":true}"#),
        (ToEngine::Hello { number: 1, can: vec![], folder: "/f".into(), is_new: false, software: true, again: true }, r#"{"is":"hello","number":1,"can":[],"folder":"/f","is_new":false,"software":true,"again":true}"#),
        (
            ToEngine::NewPage { page: 1, address: "https://a.example/".into(), transparent: true, rate: 60, size, profile: Profile::default() },
            r#"{"is":"new-page","page":1,"address":"https://a.example/","transparent":true,"rate":60,"size":{"width":640.0,"height":480.5,"scale":2.0}}"#,
        ),
        (
            ToEngine::NewPage { page: 3, address: String::new(), transparent: false, rate: 0, size, profile: Profile::parse(":2").unwrap() },
            r#"{"is":"new-page","page":3,"address":"","transparent":false,"rate":0,"size":{"width":640.0,"height":480.5,"scale":2.0},"profile":":2"}"#,
        ),
        (ToEngine::Adopt { page: 2, size }, r#"{"is":"adopt","page":2,"size":{"width":640.0,"height":480.5,"scale":2.0}}"#),
        (ToEngine::Close { page: 2 }, r#"{"is":"close","page":2}"#),
        (ToEngine::Go { page: 1, address: "b".into() }, r#"{"is":"go","page":1,"address":"b"}"#),
        (ToEngine::Do { page: 1, what: Command::Reload }, r#"{"is":"do","page":1,"what":"reload"}"#),
        (ToEngine::Script { page: 1, script: "1".into() }, r#"{"is":"script","page":1,"script":"1"}"#),
        (ToEngine::Resize { page: 1, size }, r#"{"is":"resize","page":1,"size":{"width":640.0,"height":480.5,"scale":2.0}}"#),
        (ToEngine::PictureDone { page: 1, picture: 7 }, r#"{"is":"picture-done","page":1,"picture":7}"#),
        (ToEngine::Save { download: 1, path: "/chosen".into() }, r#"{"is":"save","download":1,"path":"/chosen"}"#),
        (ToEngine::Cancel { download: 1 }, r#"{"is":"cancel","download":1}"#),
        (ToEngine::Answer { question: 3, answer: Answer::Refuse }, r#"{"is":"answer","question":3,"answer":"refuse"}"#),
        (ToEngine::Heard { page: 1, count: 2 }, r#"{"is":"heard","page":1,"count":2}"#),
        (ToEngine::StillThere { mark: 4 }, r#"{"is":"still-there","mark":4}"#),
        (ToEngine::Edit { page: 1, edit: Editing::Copy { ticket: 5 } }, r#"{"is":"edit","page":1,"edit":{"do":"copy","ticket":5}}"#),
        (ToEngine::Edit { page: 1, edit: Editing::Cut { ticket: 6 } }, r#"{"is":"edit","page":1,"edit":{"do":"cut","ticket":6}}"#),
        (ToEngine::Edit { page: 1, edit: Editing::Delete { ticket: 6 } }, r#"{"is":"edit","page":1,"edit":{"do":"delete","ticket":6}}"#),
        (ToEngine::Edit { page: 1, edit: Editing::SelectAll }, r#"{"is":"edit","page":1,"edit":{"do":"select-all"}}"#),
        (ToEngine::Edit { page: 1, edit: Editing::Undo }, r#"{"is":"edit","page":1,"edit":{"do":"undo"}}"#),
        (ToEngine::Edit { page: 1, edit: Editing::Redo }, r#"{"is":"edit","page":1,"edit":{"do":"redo"}}"#),
        (ToEngine::End, r#"{"is":"end"}"#),
        input(Input::PointerMove { x: 1.5, y: -2.0, mods }, format!(r#"{{"pointer-move":{{"x":1.5,"y":-2.0,{MODS}}}}}"#)),
        input(Input::PointerLeave, r#""pointer-leave""#.into()),
        input(
            Input::Button { x: 1.0, y: 2.0, button: Button::Primary, down: true, clicks: 2, mods },
            format!(r#"{{"button":{{"x":1.0,"y":2.0,"button":"primary","down":true,"clicks":2,{MODS}}}}}"#),
        ),
        input(
            Input::Wheel { x: 1.0, y: 2.0, dx: 0.0, dy: -40.0, precise: true, phase: WheelPhase::Moved, mods },
            format!(r#"{{"wheel":{{"x":1.0,"y":2.0,"dx":0.0,"dy":-40.0,"precise":true,"phase":"moved",{MODS}}}}}"#),
        ),
        input(
            Input::Key { key: Key::Text("a".into()), down: true, repeat: false, mods, native: 30, text: Some("a".into()) },
            format!(r#"{{"key":{{"key":{{"text":"a"}},"down":true,"repeat":false,{MODS},"native":30,"text":"a"}}}}"#),
        ),
        input(
            Input::Key { key: Key::PageUp, down: false, repeat: false, mods, native: 0, text: None },
            format!(r#"{{"key":{{"key":"page-up","down":false,"repeat":false,{MODS},"native":0,"text":null}}}}"#),
        ),
        input(Input::Commit { text: "é".into() }, r#"{"commit":{"text":"é"}}"#.into()),
        input(Input::Compose { text: "k".into(), cursor: 1, parts: vec![] }, r#"{"compose":{"text":"k","cursor":1}}"#.into()),
        input(
            Input::Compose { text: "ka".into(), cursor: 1, parts: vec![part(0, 1)] },
            r#"{"compose":{"text":"ka","cursor":1,"parts":[{"from":0,"to":1,"is_chosen":true}]}}"#.into(),
        ),
        input(Input::Focus { on: true }, r#"{"focus":{"on":true}}"#.into()),
    ]
}

fn picture(pixels: Pixels) -> ToApp {
    ToApp::Picture(Picture { page: 1, layer: Layer::Main, picture: 9, width: 4, height: 2, pixels })
}

fn to_app() -> Vec<(ToApp, &'static str)> {
    let address = || "https://a.example/".to_string();
    vec![
        (ToApp::Hello { number: 1, can: vec![] }, r#"{"is":"hello","number":1,"can":[]}"#),
        (ToApp::Here { mark: 4 }, r#"{"is":"here","mark":4}"#),
        (
            ToApp::State { page: 1, life: Life::Live, address: Some(address()), title: "T".into(), loading: true, can_back: false, can_forward: true, ended: None, shows_error: false },
            r#"{"is":"state","page":1,"life":"live","address":"https://a.example/","title":"T","loading":true,"can_back":false,"can_forward":true}"#,
        ),
        (
            ToApp::State { page: 1, life: Life::Live, address: None, title: "".into(), loading: true, can_back: false, can_forward: false, ended: None, shows_error: false },
            r#"{"is":"state","page":1,"life":"live","title":"","loading":true,"can_back":false,"can_forward":false}"#,
        ),
        (
            ToApp::State { page: 1, life: Life::Crashed, address: None, title: "".into(), loading: false, can_back: false, can_forward: false, ended: Some(Ended { cause: Cause::OutOfMemory, code: -9 }), shows_error: false },
            r#"{"is":"state","page":1,"life":"crashed","title":"","loading":false,"can_back":false,"can_forward":false,"ended":{"cause":"out-of-memory","code":-9}}"#,
        ),
        (ToApp::LoadFailed { page: 1, address: address(), reason: "R".into() }, r#"{"is":"load-failed","page":1,"address":"https://a.example/","reason":"R"}"#),
        (picture(Pixels::Memory { stride: 16 }), r#"{"is":"picture","page":1,"layer":"main","picture":9,"width":4,"height":2,"pixels":{"in":"memory","stride":16}}"#),
        (
            picture(Pixels::Card { fourcc: 0x3432_5241, modifier: 0x0100_0000_0000_0002, planes: vec![Plane { offset: 0, stride: 256 }, Plane { offset: 4096, stride: 64 }] }),
            r#"{"is":"picture","page":1,"layer":"main","picture":9,"width":4,"height":2,"pixels":{"in":"card","fourcc":875713089,"modifier":72057594037927938,"planes":[{"offset":0,"stride":256},{"offset":4096,"stride":64}]}}"#,
        ),
        (ToApp::Popup { page: 1, place: Some([1.0, 2.0, 3.0, 4.5]) }, r#"{"is":"popup","page":1,"place":[1.0,2.0,3.0,4.5]}"#),
        (ToApp::Popup { page: 1, place: None }, r#"{"is":"popup","page":1,"place":null}"#),
        (ToApp::Cursor { page: 1, cursor: Cursor::ColResize }, r#"{"is":"cursor","page":1,"cursor":"col-resize"}"#),
        (ToApp::CursorPicture { page: 1, width: 1, height: 1, hot: [0, 0], scale: 1.0, from: 0, pixels: "AAAAAA==".into() }, r#"{"is":"cursor-picture","page":1,"width":1,"height":1,"hot":[0,0],"scale":1.0,"from":0,"pixels":"AAAAAA=="}"#),
        (ToApp::Caret { page: 1, place: None, is_secret: false }, r#"{"is":"caret","page":1,"place":null}"#),
        (ToApp::Caret { page: 1, place: Some([1.0, 2.0, 1.0, 0.0]), is_secret: true }, r#"{"is":"caret","page":1,"place":[1.0,2.0,1.0,0.0],"is_secret":true}"#),
        (ToApp::FocusLeaves { page: 1, forward: true }, r#"{"is":"focus-leaves","page":1,"forward":true}"#),
        (
            ToApp::Question { page: 1, question: 3, asks: Asks::Permission { wants: vec![Want::Camera, Want::Screen], origin: "https://b.example".into(), top: "https://a.example".into() } },
            r#"{"is":"question","page":1,"question":3,"asks":{"kind":"permission","wants":["camera","screen"],"origin":"https://b.example","top":"https://a.example"}}"#,
        ),
        (ToApp::Offered { page: 2, opener: 1, address: address(), from_press: true }, r#"{"is":"offered","page":2,"opener":1,"address":"https://a.example/","from_press":true}"#),
        (ToApp::Visit { page: 1, address: address() }, r#"{"is":"visit","page":1,"address":"https://a.example/"}"#),
        (ToApp::Downloaded { download: 1, saved: true }, r#"{"is":"downloaded","download":1,"saved":true}"#),
        (ToApp::Download { page: 1, download: 1, address: address(), name: "n".into() }, r#"{"is":"download","page":1,"download":1,"address":"https://a.example/","name":"n"}"#),
        (ToApp::Closed { page: 1 }, r#"{"is":"closed","page":1}"#),
        (ToApp::Copied { page: 1, ticket: 5, text: "a".into(), more: false, too_long: false }, r#"{"is":"copied","page":1,"ticket":5,"text":"a"}"#),
        (ToApp::Copied { page: 1, ticket: 5, text: "".into(), more: true, too_long: true }, r#"{"is":"copied","page":1,"ticket":5,"text":"","more":true,"too_long":true}"#),
    ]
}

fn words_stay<M: Message + PartialEq + std::fmt::Debug>(all: Vec<(M, &str)>) {
    for (message, words) in all {
        let handles = message.handles().unwrap();
        assert_eq!(String::from_utf8(write(&message, handles).unwrap()).unwrap(), words);
        assert_eq!(read::<M>(words.as_bytes(), handles), Ok(message));
        assert!(read::<M>(words.as_bytes(), handles + 1).is_err(), "a descriptor too many: {words}");
        if handles > 0 {
            assert!(read::<M>(words.as_bytes(), handles - 1).is_err(), "a descriptor too few: {words}");
        }
    }
}

#[test]
fn the_words_of_the_number_stay() {
    words_stay(to_engine());
    words_stay(to_app());
}

#[test]
fn what_is_not_known_is_ignored() {
    assert_eq!(read(br#"{"is":"weather","page":1,"of":[1,{"a":null}]}"#, 0), Ok(ToApp::Unknown));
    assert_eq!(read(br#"{"is":"weather"}"#, 3), Ok(ToEngine::Unknown), "whatever it brings");
    assert_eq!(read(br#"{"is":"closed","page":1,"why":"later"}"#, 0), Ok(ToApp::Closed { page: 1 }));
    let Ok(ToApp::Question { asks, .. }) = read(br#"{"is":"question","page":1,"question":1,"asks":{"kind":"tea","sort":"green"}}"#, 0) else { panic!() };
    assert_eq!(asks, Asks::Unknown);
    let Ok(ToApp::Question { asks, .. }) = read(br#"{"is":"question","page":1,"question":1,"asks":{"kind":"permission","wants":["scent"],"origin":"o","top":"t"}}"#, 0) else { panic!() };
    assert_eq!(asks, Asks::Permission { wants: vec![Want::Other], origin: "o".into(), top: "t".into() });
}

#[test]
fn a_profile_is_a_plain_name_or_a_number() {
    let longest = "x".repeat(PROFILE);
    for name in ["default", "work", "a", "0", "a-b_c", &longest] {
        assert_eq!(Profile::parse(name).and_then(|p| p.name().map(String::from)).as_deref(), Some(name));
    }
    assert!(Profile::parse(":0").is_some_and(|p| p.name().is_none()) && Profile::parse(":4294967295").is_some());
    let longer = "x".repeat(PROFILE + 1);
    let refused = [
        "", &longer, ".", "..", "a.b", "a/b", "../a", "/a", "a\\b", "-a", "_a", "a b", "a\n", "a\0", "\u{e9}", "Work", "wORK", ":", ":a", ":-1", ":+1", ":01", ":4294967296", "a:1",
    ];
    let size = SurfaceSize { width: 1.0, height: 1.0, scale: 1.0 };
    let page = ToEngine::NewPage { page: 1, address: String::new(), transparent: false, rate: 0, size, profile: Profile::parse("work").unwrap() };
    let said = String::from_utf8(write(&page, 0).unwrap()).unwrap();
    assert!(read::<ToEngine>(said.as_bytes(), 0).is_ok());
    for name in refused {
        assert!(Profile::parse(name).is_none(), "{name:?}");
        // Nor off the line, where it would end it.
        let hostile = said.replace("\"work\"", &serde_json::to_string(name).unwrap());
        assert_eq!(read::<ToEngine>(hostile.as_bytes(), 0).err(), Some(End::Broken("not a message")), "{name:?}");
    }
}

#[test]
fn every_limit_holds() {
    let long = |n: usize| "x".repeat(n + 1);
    let state = |address: String, title: String| ToApp::State { page: 1, life: Life::Live, address: Some(address), title, loading: false, can_back: false, can_forward: false, ended: None, shows_error: false };
    let ask = |wants: usize, origin: String, top: String| ToApp::Question { page: 1, question: 1, asks: Asks::Permission { wants: vec![Want::Camera; wants], origin, top } };
    let card = |fourcc: u32, modifier: u64, planes: &[(u32, u32)]| picture(Pixels::Card { fourcc, modifier, planes: planes.iter().map(|&(offset, stride)| Plane { offset, stride }).collect() });
    let sized = |width: u32, height: u32, stride: u32| ToApp::Picture(Picture { page: 1, layer: Layer::Main, picture: 1, width, height, pixels: Pixels::Memory { stride } });
    assert_eq!(state("a".repeat(ADDRESS), "t".repeat(WORDS)).check(), Ok(()));
    assert_eq!(sized(7680, 4320, 7680 * 4).check(), Ok(()));
    let download = |name: &str| ToApp::Download { page: 1, download: 1, address: String::new(), name: name.into() };
    assert_eq!(download("..a report\\.é").check(), Ok(()));
    assert_eq!(download(&"\"".repeat(NAME)).check(), Ok(()), "a file system counts the bytes");
    let caret = |place: [f32; 4]| ToApp::Caret { page: 1, place: Some(place), is_secret: false };
    assert_eq!(caret([-5.0, -5.0, 0.0, 0.0]).check(), Ok(()), "a caret has no width, and may lie outside");
    const AR24: u32 = 0x3432_5241;
    for (what, m) in [
        ("address", state(long(ADDRESS), String::new())),
        ("title", state(String::new(), long(WORDS))),
        ("abilities", ToApp::Hello { number: 1, can: vec![String::new(); LIST + 1] }),
        ("ability", ToApp::Hello { number: 1, can: vec![long(WORDS)] }),
        ("reason", ToApp::LoadFailed { page: 1, address: String::new(), reason: long(WORDS) }),
        ("wants", ask(LIST + 1, String::new(), String::new())),
        ("origin", ask(1, long(WORDS), String::new())),
        ("top", ask(1, String::new(), long(WORDS))),
        ("offer", ToApp::Offered { page: 2, opener: 1, address: long(ADDRESS), from_press: true }),
        ("visit", ToApp::Visit { page: 1, address: long(ADDRESS) }),
        ("copied", ToApp::Copied { page: 1, ticket: 1, text: long(TYPED), more: false, too_long: false }),
        ("an address of quotes", state("\"".repeat(ADDRESS / 2 + 1), String::new())),
        ("download's name", download(&long(NAME))),
        ("a name that turns around", download("a\u{202e}gpj.exe")),
        ("a name with nothing in its ending", download("a.jp\u{200b}g")),
        ("a name of two lines", download("a.jpg\u{2028}.exe")),
        ("a name that is a way", download("../a")),
        ("a name that is a line", download("a\nb")),
        ("a name that ends early", download("a\0b")),
        ("this folder", download(".")),
        ("the folder above", download("..")),
        ("no name", download("")),
        ("place that is no number", caret([f32::NAN, 0.0, 0.0, 0.0])),
        ("a width below nothing", caret([0.0, 0.0, -1.0, 0.0])),
        ("a list's height below nothing", ToApp::Popup { page: 1, place: Some([0.0, 0.0, 1.0, -1.0]) }),
        ("place without end", ToApp::Popup { page: 1, place: Some([0.0, 0.0, f32::INFINITY, 0.0]) }),
        ("no width", sized(0, 2, 16)),
        ("no height", sized(4, 0, 16)),
        ("width", sized(u32::MAX, 1, u32::MAX)),
        ("pixels", sized(16_384, 16_384, 65_536)),
        ("row shorter than the picture", sized(4, 2, 12)),
        ("a row that ends within a pixel", sized(4, 2, 18)),
        ("a gap after each row", sized(4, 2, 20)),
        ("a card's picture with too many pixels", {
            let pixels = Pixels::Card { fourcc: AR24, modifier: 0, planes: vec![Plane { offset: 0, stride: 65_536 }] };
            ToApp::Picture(Picture { page: 1, layer: Layer::Main, picture: 1, width: 16_384, height: 16_384, pixels })
        }),
        ("row without end", sized(4, 2, u32::MAX)),
        ("a format of another kind", card(0x3231_564e, 0, &[(0, 16)])),
        ("a layout left unsaid", card(AR24, 0x00ff_ffff_ffff_ffff, &[(0, 16)])),
        ("plain rows in two planes", card(AR24, 0, &[(0, 16), (0, 16)])),
        ("plain rows too short", card(AR24, 0, &[(0, 12)])),
        ("plain rows that end within a pixel", card(AR24, 0, &[(0, 18)])),
        ("no plane", card(AR24, 1, &[])),
        ("five planes", card(AR24, 1, &[(0, 16); 5])),
        ("a plane without a row", card(AR24, 1, &[(0, 0)])),
    ] {
        assert!(m.check().is_err(), "{what}");
    }
    let size = |width: f32, height: f32, scale: f32| ToEngine::Resize { page: 1, size: SurfaceSize { width, height, scale } };
    let typed = |input: Input| ToEngine::Input { page: 1, input };
    for (what, m) in [
        ("address", ToEngine::Go { page: 1, address: long(ADDRESS) }),
        ("folder", ToEngine::Hello { number: 1, can: vec![], folder: long(ADDRESS), is_new: false, software: false, again: false }),
        ("width", size(-1.0, 1.0, 1.0)),
        ("height", size(1.0, f32::NAN, 1.0)),
        ("scale", size(1.0, 1.0, 0.0)),
        ("commit", typed(Input::Commit { text: long(TYPED) })),
        ("cursor", typed(Input::Compose { text: String::new(), cursor: usize::MAX, parts: vec![] })),
        ("a part too far", typed(Input::Compose { text: String::new(), cursor: 0, parts: vec![part(0, TYPED + 1)] })),
        ("a part that ends before it begins", typed(Input::Compose { text: String::new(), cursor: 0, parts: vec![part(1, 0)] })),
        ("parts", typed(Input::Compose { text: String::new(), cursor: 0, parts: vec![part(0, 1); LIST + 1] })),
        ("pointer", typed(Input::PointerMove { x: f32::INFINITY, y: 0.0, mods: Mods::default() })),
    ] {
        assert!(m.check().is_err(), "{what}");
        assert!(write(&m, 0).is_err(), "not sent either: {what}");
    }
    // A number too large for its type becomes endless when it is read, and is caught there.
    assert!(read::<ToApp>(br#"{"is":"caret","page":1,"place":[1e39,0,0,0]}"#, 0).is_err());
    assert!(read::<ToApp>(&[b' '; MESSAGE_BYTES + 1], 0).is_err());
}

/// A limit counts what the line carries, whatever the text is made of.
#[test]
fn a_text_is_as_long_as_it_is_written() {
    let all: String = (0..0x250).filter_map(char::from_u32).chain("€😀\u{2028}".chars()).collect();
    for c in all.chars() {
        let c = c.to_string();
        assert_eq!(written(&c), serde_json::to_string(&c).unwrap().len() - 2, "{c:?}");
    }
    assert_eq!(fitting(&all, usize::MAX), all);
    for most in 0..200 {
        let part = fitting(&all, most);
        let next = all[part.len()..].chars().next().unwrap().to_string();
        assert!(written(part) <= most && written(part) + written(&next) > most && all.starts_with(part));
    }
    // The longest that there is of each fits in one message.
    let state = ToApp::State { page: u32::MAX, life: Life::Crashed, address: Some("\"".repeat(ADDRESS / 2)), title: "\0".repeat(WORDS / 6), loading: true, can_back: true, can_forward: true, ended: None, shows_error: false };
    assert!(write(&state, 0).is_ok());
}

#[test]
fn only_what_the_newer_one_replaces_is_merged() {
    let mods = Mods::default();
    let at = |page: u32, x: f32| ToEngine::Input { page, input: Input::PointerMove { x, y: 0.0, mods } };
    let wheel = |dy: f32, phase: WheelPhase| ToEngine::Input { page: 1, input: Input::Wheel { x: 1.0, y: 1.0, dx: 0.0, dy, precise: true, phase, mods } };
    let mut m = at(1, 1.0);
    assert!(m.merge(&at(1, 2.0)));
    assert_eq!(m, at(1, 2.0));
    assert!(!m.merge(&at(3, 3.0)), "another page");
    assert!(!m.merge(&ToEngine::Input { page: 1, input: Input::PointerLeave }));
    let mut m = wheel(-4.0, WheelPhase::Moved);
    assert!(m.merge(&wheel(-6.0, WheelPhase::Moved)));
    assert_eq!(m, wheel(-10.0, WheelPhase::Moved), "no part of a scroll is lost");
    assert!(!m.merge(&wheel(0.0, WheelPhase::Ended)), "nor its end");
    let mut m = wheel(-4.0, WheelPhase::Momentum);
    assert!(m.merge(&wheel(-6.0, WheelPhase::Momentum)), "as all of it is, for an engine that takes no ends");
    assert!(!m.merge(&wheel(0.0, WheelPhase::MomentumEnded)), "nor where the momentum ends");
    assert!(!wheel(-4.0, WheelPhase::MomentumBegan).merge(&wheel(-6.0, WheelPhase::Momentum)), "nor where it begins");
    let key = ToEngine::Input { page: 1, input: Input::Key { key: Key::Enter, down: true, repeat: false, mods, native: 0, text: None } };
    assert!(!key.clone().merge(&key), "nor a key");
    let mut m = ToEngine::Heard { page: 1, count: 2 };
    assert!(m.merge(&ToEngine::Heard { page: 1, count: 3 }) && !m.merge(&ToEngine::Heard { page: 3, count: 1 }));
    assert_eq!(m, ToEngine::Heard { page: 1, count: 5 });
    // How something is now takes the place of how it was; what happened is never replaced.
    let all: Vec<ToApp> = to_app().into_iter().map(|(m, _)| m).collect();
    let replaced: Vec<&ToApp> = all.iter().filter(|m| m.replaces(m)).collect();
    assert!(replaced.iter().all(|m| matches!(m, ToApp::State { .. } | ToApp::Popup { .. } | ToApp::Cursor { .. } | ToApp::CursorPicture { .. } | ToApp::Caret { .. } | ToApp::FocusLeaves { .. })));
    assert!(replaced.len() == 10 && all.iter().all(|m| !(m.is_event() && m.replaces(m))));
    assert!(!ToApp::Cursor { page: 1, cursor: Cursor::Text }.replaces(&ToApp::Cursor { page: 3, cursor: Cursor::Text }), "of another page");
}

#[test]
fn a_pointers_picture_out_of_bounds_is_refused_before_a_byte_of_it() {
    let check = |width, height, scale, from, length: usize| ToApp::CursorPicture { page: 1, width, height, hot: [0, 0], scale, from, pixels: "A".repeat(length) }.check().is_ok();
    // A part with the length that its place gives it, where it has a place.
    let said = |width: u32, height: u32, scale, from: u32| {
        let all = u64::from(width).saturating_mul(u64::from(height)).saturating_mul(4).saturating_sub(u64::from(from));
        check(width, height, scale, from, (all.min(CURSOR_PART as u64) as usize).div_ceil(3) * 4)
    };
    assert!(said(1, 1, 1.0, 0) && said(128, 128, 1.0, 0) && said(256, 256, 2.0, 0) && said(256, 256, 4.0, 0));
    assert!(said(256, 256, 2.0, 5 * CURSOR_PART as u32), "the last part");
    assert!(!said(129, 128, 1.0, 0), "more than 128 points");
    assert!(!said(128, 258, 2.0, 0), "more than 256 pixels");
    assert!(!said(257, 1, 4.0, 0), "more than 256 pixels");
    assert!(!said(0, 16, 1.0, 0) && !said(16, 0, 1.0, 0));
    assert!(!said(1, 1, 2.0, 0), "less than a point");
    for scale in [0.4, 4.1, 0.0, -1.0, f32::NAN, f32::INFINITY] {
        assert!(!said(16, 16, scale, 0), "{scale}");
    }
    assert!(!said(u32::MAX, u32::MAX, 1.0, 0));
    assert!(!said(1, 1, 1.0, 4), "past its end");
    assert!(!said(256, 256, 2.0, 4), "not where a part begins");
    let whole = CURSOR_PART.div_ceil(3) * 4;
    assert!(!check(256, 256, 2.0, 0, whole + 4), "a part too long");
    assert!(!check(256, 256, 2.0, 0, whole - 4) && !check(256, 256, 2.0, 0, 0), "a part too short");
    assert!(!check(1, 1, 1.0, 0, 4), "too short for a small one too");
}

#[test]
fn a_pointers_picture_comes_whole_or_not_at_all() {
    let bytes: Vec<u8> = (0..256 * 256 * 4u32).map(|n| (n % 251) as u8).collect();
    let picture = CursorPicture::new(256, 256, [-5, 900], 2.0, bytes).expect("the largest one");
    assert_eq!(picture.hot(), [0, 255], "moved inside");
    let parts: Vec<ToApp> = cursor_parts(3, &picture).collect();
    assert_eq!(parts.len(), 6);
    let mut gathered = CursorParts::default();
    for (n, message) in parts.iter().enumerate() {
        assert!(write(message, 0).is_ok(), "part {n} fits a message");
        let whole = gathered.take(message);
        assert_eq!(whole.is_some_and(|whole| whole == picture), n == parts.len() - 1, "part {n}");
    }
    assert!(parts[0].replaces(&parts[1]) && parts[0].replaces(&ToApp::Cursor { page: 3, cursor: Cursor::Text }));
    assert!(!parts[1].replaces(&parts[0]) && !parts[0].replaces(&ToApp::Cursor { page: 5, cursor: Cursor::Text }));
    assert!(ToApp::Cursor { page: 3, cursor: Cursor::Text }.replaces(&parts[2]));
    // Without its first part, with one left out, with one twice, with other numbers or too few bytes: nothing.
    let takes = |order: &[&ToApp]| {
        let mut gathered = CursorParts::default();
        order.iter().filter_map(|message| gathered.take(message)).count()
    };
    let all: Vec<&ToApp> = parts.iter().collect();
    assert_eq!(takes(&all), 1);
    assert_eq!(takes(&all[1..]), 0);
    assert_eq!(takes(&[all[0], all[2], all[3], all[4], all[5]]), 0);
    assert_eq!(takes(&[all[0], all[1], all[1], all[2], all[3], all[4], all[5]]), 0);
    for (hot, pixels) in [([1, 1], None), ([0, 255], Some("AAAA"))] {
        let mut other = parts[1].clone();
        let ToApp::CursorPicture { hot: said, pixels: theirs, .. } = &mut other else { unreachable!() };
        (*said, *theirs) = (hot, pixels.map_or(theirs.clone(), String::from));
        assert_eq!(takes(&[all[0], &other, all[2], all[3], all[4], all[5]]), 0);
    }
    assert!(CursorPicture::new(2, 2, [0, 0], 1.0, vec![0; 15]).is_none(), "not as long as it says");
}

#[test]
fn an_unfinished_pointers_picture_is_given_up_for_a_new_one() {
    let picture = |side: u32| CursorPicture::new(side, side, [0, 0], 2.0, vec![7; (side * side * 4) as usize]).unwrap();
    let (long, short): (Vec<ToApp>, Vec<ToApp>) = (cursor_parts(3, &picture(200)).collect(), cursor_parts(3, &picture(2)).collect());
    let mut gathered = CursorParts::default();
    assert!(gathered.take(&long[0]).is_none());
    assert!(gathered.take(&short[0]) == Some(picture(2)));
    assert!(long[1..].iter().all(|part| gathered.take(part).is_none()), "nothing is left of the first");
    // Also for a new one that is none.
    let mut none = short[0].clone();
    let ToApp::CursorPicture { width, .. } = &mut none else { unreachable!() };
    *width = 0;
    assert!(gathered.take(&long[0]).is_none() && gathered.take(&none).is_none());
    assert!(long[1..].iter().all(|part| gathered.take(part).is_none()), "nor of one that a broken one came after");
}

/// Runs a test that is ignored, in a process of its own.
pub fn alone(test: &str) {
    alone_with(test, &[]);
}

/// The same with these variables too.
pub fn alone_with(test: &str, variables: &[(&str, &str)]) {
    let out = std::process::Command::new(std::env::current_exe().unwrap()).args(["--ignored", "--exact", test, "--nocapture"]).envs(variables.iter().copied()).output().unwrap();
    let said = String::from_utf8_lossy(&out.stdout).into_owned() + &String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success() && said.contains("1 passed"), "{said}");
}

/// A small generator, so that a run that fails fails again (xorshift64*).
pub struct Chance(pub u64);

impl Chance {
    pub fn next(&mut self) -> u64 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        self.0.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }

    pub fn below(&mut self, n: usize) -> usize {
        (self.next() >> 16) as usize % n
    }
}

fn bytes_of_any_kind<M: Message + PartialEq + std::fmt::Debug>(all: Vec<(M, &str)>, chance: &mut Chance) -> usize {
    let mut taken = 0;
    for (_, words) in &all {
        // Cut off anywhere it is no message.
        for n in 0..words.len() {
            assert!(read::<M>(&words.as_bytes()[..n], 0).is_err(), "cut at {n}: {words}");
        }
        // A few bytes changed, taken out or put in: whatever is still taken keeps the limits, and
        // can be written again.
        for _ in 0..2000 {
            let mut bytes = words.as_bytes().to_vec();
            for _ in 0..=chance.below(3) {
                let at = chance.below(bytes.len());
                match chance.below(4) {
                    0 => bytes[at] = chance.next() as u8,
                    1 => bytes[at] = *b"0123456789-+eE.\"{}[],:\\"[chance.below(23)..].first().unwrap(),
                    2 => _ = bytes.remove(at),
                    _ => bytes.insert(at, bytes[chance.below(bytes.len())]),
                }
            }
            for handles in 0..=2 {
                if let Ok(m) = read::<M>(&bytes, handles) {
                    taken += 1;
                    assert_eq!(m.check(), Ok(()));
                    // All but a question of a kind that this side does not know, which only the engine writes.
                    if m.handles().is_some() && write(&m, handles).is_err() {
                        assert_eq!(write(&m, handles), Err(End::Broken("a message that cannot be written")));
                    }
                }
            }
        }
    }
    // And bytes that were never a message.
    for _ in 0..20_000 {
        let bytes: Vec<u8> = (0..chance.below(200)).map(|_| chance.next() as u8).collect();
        assert!(read::<M>(&bytes, 0).is_err());
    }
    taken
}

#[test]
fn no_bytes_do_harm() {
    let mut chance = Chance(0x2054);
    let taken = [bytes_of_any_kind(to_engine(), &mut chance), bytes_of_any_kind(to_app(), &mut chance)];
    // Most changes break a message, and some do not: with none taken the limits were never tried.
    assert!(taken.iter().all(|n| *n > 1000), "{taken:?}");
    let deep = [b"{\"is\":\"closed\",\"page\":".as_slice(), &[b'['; 30_000]].concat();
    assert!(read::<ToApp>(&deep, 0).is_err(), "lists in lists");
}

/// An engine and an app may be of different ages: what one does not say or know is no fault of the line's.
#[test]
fn an_end_is_said_or_not_and_its_cause_is_one_of_ours() {
    let ended = |more: &str| {
        let state = format!(r#"{{"is":"state","page":1,"life":"crashed","title":"","loading":false,"can_back":false,"can_forward":false{more}}}"#);
        match read::<ToApp>(state.as_bytes(), 0) {
            Ok(ToApp::State { ended, .. }) => Ok(ended),
            other => Err(format!("{other:?}")),
        }
    };
    assert_eq!(ended(""), Ok(None), "an engine from before");
    // As an app from before reads what is new to it.
    assert_eq!(ended(r#","a-field-of-later":{"a":1}"#), Ok(None));
    assert_eq!(ended(r#","ended":{"cause":"https://a.example/","code":1}"#), Ok(Some(Ended { cause: Cause::Unknown, code: 1 })));
    for none in [r#","ended":{"cause":"killed","code":4294967296}"#, r#","ended":{"cause":"killed","code":"9"}"#] {
        assert!(ended(none).is_err(), "{none}");
    }
}
