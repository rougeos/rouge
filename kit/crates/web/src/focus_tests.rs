use super::*;

const SIZE: SurfaceSize = SurfaceSize { width: 400.0, height: 300.0, scale: 2.0 };
/// The lower left corner of the view.
const CORNER: [f32; 4] = [0.0, 300.0, 1.0, 0.0];

fn field() -> Element {
    Element { takes_text: true, is_password: false, corner: [40, 80], within: None }
}

fn password() -> Element {
    Element { is_password: true, ..field() }
}

fn inside(frame: &str) -> Element {
    Element { within: Some(frame.into()), ..field() }
}

fn held(address: &str, x: i32, y: i32) -> Held {
    Held { address: address.into(), corner: [x, y] }
}

/// With the keyboard in the frame that said the last thing, as it is with honest pages.
fn caret(f: &Focus) -> Option<Caret> {
    f.caret(SIZE, f.holder.as_ref().map_or("", |h| &h.frame))
}

fn place(f: &Focus) -> Option<[f32; 4]> {
    caret(f).map(|c| c.place)
}

fn is_secret(f: &Focus) -> Option<bool> {
    caret(f).map(|c| c.is_secret)
}

/// Asks, and gives the answer at once.
fn answers(f: &mut Focus, element: Option<Element>) {
    let Some(Ask::Element { frame, focus }) = f.ask() else { panic!("nothing is asked") };
    assert_eq!(f.is(&frame, focus, element), None);
}

#[test]
fn a_field_has_its_list_at_its_lower_left_corner() {
    let mut f = Focus::default();
    assert_eq!((caret(&f), f.ask()), (None, None));
    assert_eq!(f.takes("a", field()), None);
    assert_eq!(caret(&f), Some(Caret { place: [20.0, 40.0, 1.0, 0.0], is_secret: false }));
    // As an answer says after the page was scrolled; and one that is not in the view.
    answers(&mut f, Some(Element { corner: [40, 20], ..field() }));
    assert_eq!(place(&f), Some([20.0, 10.0, 1.0, 0.0]));
    answers(&mut f, Some(Element { corner: [i32::MIN, i32::MAX], ..field() }));
    assert_eq!(place(&f), Some(CORNER));
    f.takes("a", Element { takes_text: false, ..field() });
    assert_eq!(caret(&f), None, "a button");
}

#[test]
fn only_the_frame_that_has_the_focus_gives_it_up() {
    let mut f = Focus::default();
    f.takes("a", field());
    // The other process is the faster one.
    f.takes("b", password());
    f.leaves("a");
    assert_eq!(is_secret(&f), Some(true));
    f.leaves("b");
    assert_eq!((caret(&f), f.ask()), (None, None));
    f.takes("a", field());
    f.ends();
    assert_eq!(caret(&f), None);
}

#[test]
fn a_frame_without_the_keyboard_has_no_field() {
    let mut f = Focus::default();
    f.takes("a", password());
    // It says so, and the browser does not.
    f.takes("b", field());
    assert_eq!(f.caret(SIZE, "a"), None);
    assert_eq!(f.caret(SIZE, ""), None, "none has it");
    // The browser hears of a move from another process, maybe later.
    assert_eq!(f.caret(SIZE, "b").map(|c| c.is_secret), Some(false));
}

#[test]
fn a_passwords_field_stays_one_until_the_focus_moves() {
    let mut f = Focus::default();
    f.takes("a", field());
    for (says, secret) in [(field(), false), (password(), true), (field(), true)] {
        answers(&mut f, Some(says));
        assert_eq!(is_secret(&f), Some(secret));
    }
    answers(&mut f, None);
    assert_eq!(caret(&f), None, "one that is not known");
    answers(&mut f, Some(field()));
    assert_eq!(is_secret(&f), Some(true));
    f.takes("a", password());
    answers(&mut f, Some(field()));
    assert_eq!(is_secret(&f), Some(true), "from its first moment");
    f.takes("a", field());
    assert_eq!(is_secret(&f), Some(false));
}

#[test]
fn a_box_that_becomes_a_field_takes_text() {
    let mut f = Focus::default();
    f.takes("a", Element { takes_text: false, ..field() });
    answers(&mut f, Some(field()));
    assert_eq!(is_secret(&f), Some(false));
    answers(&mut f, Some(Element { takes_text: false, ..field() }));
    assert_eq!(caret(&f), None);
}

#[test]
fn an_answer_counts_for_what_it_was_asked_of() {
    let mut f = Focus::default();
    f.takes("a", field());
    let Some(Ask::Element { focus, .. }) = f.ask() else { panic!("nothing is asked") };
    f.takes("b", password());
    assert_eq!(f.is("a", focus, Some(field())), None);
    // The same frame again, with another element, and one that nobody asked.
    f.takes("a", password());
    f.is("a", focus, Some(Element { takes_text: false, ..field() }));
    f.is("b", focus + 2, Some(Element { takes_text: false, ..field() }));
    assert_eq!(is_secret(&f), Some(true));
}

#[test]
fn a_page_that_does_not_answer_is_asked_once() {
    let mut f = Focus::default();
    f.takes("a", field());
    let asked = f.ask();
    assert_eq!(asked, Some(Ask::Element { frame: "a".into(), focus: 1 }));
    assert!((0..100).all(|_| f.ask().is_none()));
    assert_eq!(is_secret(&f), Some(false), "it is as it was last known");
    // What happened since may have changed it.
    assert_eq!(f.is("a", 1, Some(field())), asked);
    assert_eq!(f.is("a", 1, Some(password())), None);
    // Nor does it keep the next one from being asked.
    f.ask();
    f.takes("b", field());
    assert_eq!(f.ask(), Some(Ask::Element { frame: "b".into(), focus: 2 }));
}

#[test]
fn the_documents_above_say_where_a_frame_is() {
    let mut f = Focus::default();
    let asks = |of: &str, focus: u32| Some(Ask::Frames { of: of.into(), focus });
    assert_eq!(f.takes("a", inside("top-of-a")), asks("top-of-a", 1));
    assert_eq!(place(&f), Some(CORNER), "not known yet");
    let frames = [held("https://a.example/", 60, 60), held("https://b.example/", 0, 0)];
    // Of a frame that was not asked for.
    f.holds("b", 1, "https://a.example/", &frames, None);
    assert_eq!(place(&f), Some(CORNER));
    assert_eq!(f.holds("top-of-a", 1, "https://a.example/", &frames, Some("top-of-b".into())), asks("top-of-b", 1));
    assert_eq!(place(&f), Some(CORNER));
    assert_eq!(f.holds("top-of-b", 1, "https://b.example/", &[held("https://b.example/", 100, 200)], None), None);
    assert_eq!(place(&f), Some([100.0, 170.0, 1.0, 0.0]));
    // Once more, with nothing asked.
    f.holds("top-of-b", 1, "https://b.example/", &[held("https://b.example/", 0, 0)], None);
    assert_eq!(place(&f), Some([100.0, 170.0, 1.0, 0.0]));
    // Of the focus before.
    f.takes("a", inside("top-of-a"));
    f.holds("top-of-a", 1, "https://a.example/", &frames, None);
    assert_eq!(place(&f), Some(CORNER));
}

#[test]
fn a_frame_that_is_not_found_leaves_the_list_in_the_corner() {
    let there = |frames: &[Held]| {
        let mut f = Focus::default();
        f.takes("a", inside("a"));
        f.holds("a", 1, "https://a.example/", frames, None);
        place(&f)
    };
    let (it, other) = (held("https://a.example/", 60, 60), held("https://b.example/", 0, 0));
    assert_eq!(there(&[other.clone(), it.clone()]), Some([50.0, 70.0, 1.0, 0.0]));
    assert_eq!(there(std::slice::from_ref(&other)), Some([20.0, 40.0, 1.0, 0.0]), "the only one, which has gone elsewhere since");
    for frames in [vec![], vec![other.clone(), other], vec![it.clone(), it]] {
        assert_eq!(there(&frames), Some(CORNER));
    }
    // Frames in frames without an end.
    let mut f = Focus::default();
    let mut next = f.takes("a", inside("a"));
    let mut asked = 0;
    while let Some(Ask::Frames { of, .. }) = next {
        asked += 1;
        next = f.holds(&of, 1, "b", &[held("b", 1, 1)], Some("b".into()));
    }
    assert_eq!((asked, place(&f)), (ABOVE, Some(CORNER)));
}

#[test]
fn a_word_that_is_being_composed_says_where_it_is() {
    let mut f = Focus::default();
    f.takes("a", field());
    let word = [7.0, 8.0, 1.0, 16.0];
    f.word(word);
    assert_eq!(place(&f), Some([20.0, 40.0, 1.0, 0.0]), "nothing is composed");
    f.composes(true);
    f.word(word);
    assert_eq!(place(&f), Some(word));
    f.composes(false);
    f.word(word);
    assert_eq!(place(&f), Some([20.0, 40.0, 1.0, 0.0]));
    f.composes(true);
    f.word(word);
    f.takes("a", field());
    assert_eq!(place(&f), Some([20.0, 40.0, 1.0, 0.0]), "nor does it go with the focus");
}
