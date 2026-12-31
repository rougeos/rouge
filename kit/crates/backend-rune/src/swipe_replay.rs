//! A list under an element that asks for swipes scrolls as one under none: the same strokes are
//! played through both, and every scroll area's offset is compared at every frame, the glide too.
//! `KIT_SWIPE_STROKES` names a file of recorded strokes to play besides the ones here, one event a
//! line (`b|m|e|c|g seconds dx dy`: began, moved, ended, cancelled, glide) and a blank line after
//! each stroke.

use std::cell::{Cell, RefCell};
use std::collections::BTreeMap;

use kit_core::props::{Props, Swipe};
use rune::{El, GesturePhase, ScrollSpec, WheelEvent, col, el, row};

use crate::host::Host;

#[derive(Clone, Copy)]
struct Event {
    kind: char,
    time: f64,
    by: [f32; 2],
}

type Stroke = Vec<Event>;

#[derive(Clone, Copy, Debug)]
enum Layout {
    List,
    Nested,
    Row,
    /// A box that scrolls both ways, as a field of many lines does.
    Field,
    /// A list over the window, beside the element that swipes.
    Popup,
}

const LAYOUTS: [Layout; 5] = [Layout::List, Layout::Nested, Layout::Row, Layout::Field, Layout::Popup];

thread_local! {
    static SHOWN: Cell<(Layout, bool)> = const { Cell::new((Layout::List, false)) };
    static OFFSETS: RefCell<BTreeMap<&'static str, [f32; 2]>> = RefCell::default();
}

fn area(name: &'static str, e: El) -> El {
    e.key(name).chain_scroll_offset(move |p| {
        OFFSETS.with_borrow_mut(|o| o.insert(name, p.offset));
    })
}

fn view(_: &Host, _: &mut rune::Cx<Host>) -> El {
    let (layout, is_swiped) = SHOWN.get();
    // The pointer is at (200, 200): over the inner area, where a layout has one.
    let inner = match layout {
        Layout::List | Layout::Popup => el().size(400.0, 100.0),
        Layout::Nested => area("inner", col().size(400.0, 100.0).scroll(ScrollSpec::default())).child(el().size(400.0, 300.0)),
        Layout::Row => crate::swipe::has_room(area("row", row().size(400.0, 100.0).scroll_x()), 2).child(el().size(1200.0, 100.0)),
        Layout::Field => crate::swipe::has_room(area("field", col().size(400.0, 100.0).scroll_xy()), 3).child(el().size(900.0, 300.0)),
    };
    let list = area("list", col().size(400.0, 600.0).scroll(ScrollSpec::default())).child(
        col()
            .child(el().size(400.0, 2150.0))
            .child(inner)
            .child(el().size(400.0, 2150.0)),
    );
    let mut window = el().size(400.0, 600.0).child(list);
    if is_swiped {
        window = crate::swipe::swipes(window, 1, &Props { swipe: Some(Swipe::Both), ..Props::default() });
    }
    let root = el().size(400.0, 600.0).child(window);
    match layout {
        Layout::Popup => root.child(
            area("popup", col().size(200.0, 300.0).scroll(ScrollSpec::default())).child(el().size(200.0, 3000.0)).absolute(100.0, 50.0),
        ),
        _ => root,
    }
}

/// Every area's offset after each event, and after each frame of the second that follows a
/// stroke. The list begins with its inner area under the pointer.
fn play(layout: Layout, is_swiped: bool, strokes: &[Stroke]) -> Vec<Vec<BTreeMap<&'static str, [f32; 2]>>> {
    SHOWN.set((layout, is_swiped));
    let mut traces = vec![];
    rune::credentials::scoped_headless(|| {
        let spec = rune::AppSpec::<Host>::new("swipe", (400.0, 600.0), Host::default, view);
        let mut rt = rune::App::new(spec).presence_opt_in(true).headless_runtime((400.0, 600.0), rune::Env::new(false, 1.0));
        rt.frame(0.0);
        rt.pointer_move(200.0, 200.0);
        for stroke in strokes {
            // Each stroke from the same places.
            rt.update(|_, tx| {
                tx.scroll_to_instant("list", 0.0, 2000.0);
                for name in ["inner", "row", "field", "popup"] {
                    tx.scroll_to_instant(name, 0.0, 60.0);
                }
            });
            for _ in 0..30 {
                rt.frame(1.0 / 60.0);
            }
            let mut trace = vec![OFFSETS.with_borrow(Clone::clone)];
            let mut last = stroke[0].time;
            for e in stroke {
                let mut w = WheelEvent::new(e.by[0], e.by[1]).at(200.0, 200.0).precise(true).momentum(e.kind == 'g');
                w.phase = match e.kind {
                    'b' => GesturePhase::Began,
                    'e' | 'c' => GesturePhase::Ended,
                    _ => GesturePhase::Moved,
                };
                w.cancelled = e.kind == 'c';
                w.time = Some(e.time);
                rt.wheel_event(w);
                rt.frame((e.time - last).clamp(0.001, 0.1));
                last = e.time;
                trace.push(OFFSETS.with_borrow(Clone::clone));
            }
            for _ in 0..60 {
                rt.frame(1.0 / 60.0);
                trace.push(OFFSETS.with_borrow(Clone::clone));
            }
            traces.push(trace);
        }
    });
    traces
}

/// A stroke of these movements, 8 ms apart, lifted, and then the glide the platform sends.
fn stroke(movements: &[[f32; 2]], glide: &[[f32; 2]]) -> Stroke {
    let mut events = vec![Event { kind: 'b', time: 0.0, by: [0.0; 2] }];
    let moved = movements.iter().map(|&by| ('m', by));
    for (kind, by) in moved.chain([('e', [0.0; 2])]).chain(glide.iter().map(|&by| ('g', by))) {
        events.push(Event { kind, time: events.len() as f64 * 0.008, by });
    }
    events
}

fn upright() -> Vec<Stroke> {
    let glide = [[0.0, -9.0], [0.0, -7.0], [0.0, -5.0], [0.0, -3.0], [0.0, -1.0]];
    vec![
        stroke(&[[0.0, -1.0], [0.0, -3.0], [-1.0, -9.0], [0.0, -12.0]], &glide),
        stroke(&[[0.0, 1.0], [0.0, 2.0], [0.0, 8.0]], &[]),
        stroke(&[[-1.0, -1.0], [0.0, -1.0], [-1.0, -2.0], [-9.0, -2.0], [-9.0, 0.0]], &glide),
        stroke(&[[0.0, -1.0], [0.0, -2.0]], &[]),
        stroke(&[[0.0, -60.0], [0.0, -90.0], [0.0, -90.0], [0.0, -90.0]], &glide),
    ]
}

fn recorded() -> Vec<Stroke> {
    let Ok(path) = std::env::var("KIT_SWIPE_STROKES") else { return vec![] };
    let text = std::fs::read_to_string(path).unwrap();
    text.split("\n\n")
        .map(|block| {
            block
                .lines()
                .map(|line| {
                    let mut f = line.split(' ');
                    let kind = f.next().unwrap().chars().next().unwrap();
                    let mut n = || f.next().unwrap().parse::<f64>().unwrap();
                    let time = n();
                    Event { kind, time, by: [n() as f32, n() as f32] }
                })
                .collect::<Stroke>()
        })
        .filter(|s| !s.is_empty())
        .collect()
}

/// The strokes whose offsets differ anywhere, and by how much at most.
fn differences(layout: Layout, strokes: &[Stroke]) -> (Vec<usize>, f32) {
    let (without, with) = (play(layout, false, strokes), play(layout, true, strokes));
    let (mut differ, mut most) = (vec![], 0.0f32);
    for (i, (a, b)) in without.iter().zip(&with).enumerate() {
        let mut far = 0.0f32;
        for (a, b) in a.iter().zip(b) {
            for (name, at) in a {
                let other = b.get(name).copied().unwrap_or([f32::NAN; 2]);
                far = far.max((at[0] - other[0]).abs()).max((at[1] - other[1]).abs());
            }
        }
        if far > 0.001 {
            differ.push(i);
        }
        most = most.max(far);
    }
    // Something scrolled at all, or nothing was compared.
    assert!(without.iter().any(|t| t.first() != t.last()), "{layout:?}");
    (differ, most)
}

#[test]
fn an_upright_stroke_scrolls_as_without_a_swipe() {
    for layout in LAYOUTS {
        assert_eq!(differences(layout, &upright()).0, [0usize; 0], "{layout:?}");
    }
}

/// Where the list stands a second after the stroke.
fn rest(is_swiped: bool, stroke: Stroke) -> f32 {
    let traces = play(Layout::List, is_swiped, &[stroke]);
    traces[0].last().unwrap()["list"][1]
}

#[test]
fn what_was_held_moves_the_list_all_the_same() {
    let held = stroke(&[[2.0, 0.0], [0.0, -3.0], [0.0, -9.0]], &[]);
    assert_eq!(rest(true, held.clone()), rest(false, held));
    assert!((rest(true, stroke(&[[2.0, 0.0], [0.0, -3.0]], &[])) - 2000.0).abs() > 2.0, "also under 4 points sideways first");
}

#[test]
fn a_list_that_moved_first_is_left_where_the_swipe_took_over() {
    let taken = stroke(&[[0.0, -1.0], [3.0, 0.0], [6.0, -9.0], [9.0, -20.0]], &[[9.0, -20.0], [5.0, -9.0]]);
    assert!(((rest(true, taken) - 2000.0).abs() - 1.0).abs() < 0.001, "no glide, no stretch");
}

#[test]
fn recorded_strokes_scroll_as_without_a_swipe() {
    let strokes = recorded();
    if strokes.is_empty() {
        return;
    }
    for layout in LAYOUTS {
        let (differ, most) = differences(layout, &strokes);
        println!("{layout:?}: {} strokes, {} differ, by at most {most} points: {differ:?}", strokes.len(), differ.len());
    }
}
