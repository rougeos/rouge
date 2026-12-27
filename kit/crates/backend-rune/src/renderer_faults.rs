//! Faults of the renderer that we carry a repair for (patches/rune/README.md).

use rune::{App, AppSpec, Cx, El, Env, col, text};

/// A covered window commits nothing: a face that arrives must not ask for a frame at every turn.
#[test]
fn a_new_face_asks_for_a_frame_once() {
    fn view(_: &(), _: &mut Cx<()>) -> El {
        col().child(text("Text"))
    }
    rune::credentials::scoped_headless(|| {
        let spec = AppSpec::<()>::new("faces", (100.0, 100.0), || (), view);
        let mut rt = App::new(spec).presence_opt_in(true).headless_runtime((100.0, 100.0), Env::new(false, 1.0));
        rt.frame(0.0);
        rt.frame(0.0);
        assert!(!rune::text::add_font(include_bytes!("../../../fonts/files/RougeSystemThai.ttf").as_slice()).is_empty());
        assert!(rt.follow_font_families(), "a new face asks for a frame");
        // No commit follows, as with a covered window.
        rt.follow_font_families();
        assert!(!rt.follow_font_families(), "it asked again");
    });
}
