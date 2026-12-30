//! Faults of the renderer that we carry a repair for (patches/rune/README.md).

use rune::render::cpu_boot::CpuPainter;
use rune::{App, AppSpec, Color, Cx, El, Env, GesturePhase, Live, RendererKind, WheelEvent, col, el, text};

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

/// An app may scroll at once what fingers pan. They go on from there: their next movement does not
/// take the view back to where they took it.
#[test]
fn fingers_go_on_from_where_an_app_scrolled() {
    fn view(_: &(), _: &mut Cx<()>) -> El {
        col().key("pan").size(100.0, 100.0).scroll_xy().free_pan(true).child(el().size(1000.0, 1000.0))
    }
    rune::credentials::scoped_headless(|| {
        let spec = AppSpec::<()>::new("pan", (100.0, 100.0), || (), view);
        let mut rt = App::new(spec).presence_opt_in(true).headless_runtime((100.0, 100.0), Env::new(false, 1.0));
        rt.set_trackpad_momentum(true);
        rt.frame(0.0);
        rt.pointer_move(50.0, 50.0);
        let fingers = |rt: &mut rune::Runtime<()>, dx: f32, dy: f32, phase: GesturePhase| {
            rt.wheel_event(WheelEvent::new(dx, dy).at(50.0, 50.0).phase(phase).precise(true));
            rt.frame(0.016);
            rt.scroll_offset_f64("pan").unwrap()
        };
        fingers(&mut rt, -20.0, -30.0, GesturePhase::Began);
        assert_eq!(fingers(&mut rt, -20.0, -30.0, GesturePhase::Moved), (40.0, 60.0));
        rt.update(|_, tx| tx.scroll_to_instant("pan", 500.0, 400.0));
        rt.frame(0.016);
        assert_eq!(rt.scroll_offset_f64("pan"), Some((500.0, 400.0)));
        assert_eq!(fingers(&mut rt, -10.0, 5.0, GesturePhase::Moved), (510.0, 395.0));
    });
}

/// Something scaled, in a scroller, in a box drawn off its place by a part of a pixel, is painted as
/// wide as its scale makes it.
#[test]
#[ignore = "the pin does not have patches/rune/proposed/scaled-in-an-offset.patch yet"]
fn a_scaled_box_in_an_offset_one_keeps_its_width() {
    const SIDE: u32 = 120;
    type Moved = (Live<[f32; 2]>, Live<f32>);
    fn view(s: &Moved, _: &mut Cx<Moved>) -> El {
        let scaled = col().pin(Some(0.0), Some(0.0), None, None).size(100.0, 100.0).origin(0.0, 0.0).live_scale(&s.1);
        let moved = el().size(400.0, 400.0).live_offset(&s.0).child(scaled.fill(Color::srgba_u8(0, 0, 255, 255)));
        col().size(120.0, 120.0).scroll_xy().child(moved)
    }
    rune::credentials::scoped_headless(|| {
        let size = (SIDE as f32, SIDE as f32);
        let spec = AppSpec::<Moved>::new("scaled", size, || (Live::new([0.3; 2]), Live::new(0.5)), view);
        let mut rt = App::new(spec).presence_opt_in(true).headless_runtime(size, Env::new(false, 1.0));
        rt.set_renderer_kind(RendererKind::Cpu);
        rt.frame(0.0);
        rt.frame(0.0);
        let mut out = vec![0; (SIDE * SIDE * 4) as usize];
        assert!(CpuPainter::new(1).paint_runtime(&mut rt, (SIDE, SIDE), &mut out).is_ok());
        // The buffer has blue first.
        let is_blue = |x: u32, y: u32| out[((y * SIDE + x) * 4) as usize..][..3] == [255, 0, 0];
        let seen = |x: u32, y: u32| (0..SIDE).filter(|&i| if x == 0 { is_blue(i, y) } else { is_blue(x, i) }).count();
        eprintln!("SEEN {} across, {} down", seen(0, 10), seen(10, 0));
        assert!(is_blue(45, 45));
        assert!(!is_blue(45, 60), "too high");
        assert!(!is_blue(60, 45), "too wide");
    });
}
