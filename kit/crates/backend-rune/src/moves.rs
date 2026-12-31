//! Bringing something into view with movement (kit/docs/scrolling.md, "Bringing into view").
//!
//! What a program brings into view slides there; what comes right after a person's press or key
//! is there at once. The renderer jumps by itself under Reduce Motion, in a change that lands at
//! once, and where the person's wheel takes over.

use std::sync::Mutex;
use std::time::{Duration, Instant};

use kit_core::protocol::Event;
use rune::Tx;

/// How long after a press or a key a move is taken for its answer, and made at once. An app that
/// answers through a query or a file is well inside it.
const ANSWERS: Duration = Duration::from_secs(1);

/// The spring of a move to an offset: the standard's Resize (`motion-resize`), a change of place
/// within a layout. A row or an element brought into view takes the renderer's own scroll spring,
/// which is 20 ms longer, with no bounce either.
const SPRING: (f32, f32) = kit_core::theme::LAYOUT_SPRING;

/// How long a move is counted as under way, for a press to stop it.
const UNDER_WAY: Duration = Duration::from_secs(1);

/// When the person's last press or key was, unless they have scrolled since.
static ASKED: Mutex<Option<Instant>> = Mutex::new(None);

/// What has been set moving: the key the renderer knows it by, and when.
static MOVING: Mutex<Vec<(String, Instant)>> = Mutex::new(Vec::new());

/// Each event the app is sent, noted here when a person's press or key made it.
pub(crate) fn sent(e: &Event) {
    let is_persons = matches!(
        e,
        Event::Press { .. }
            | Event::DoublePress { .. }
            | Event::LongPress { .. }
            | Event::Action { .. }
            | Event::Context { .. }
            | Event::Drop { .. }
            | Event::Row { .. }
            | Event::Key { .. }
            | Event::KeyDown { .. }
            | Event::CommandKey
            | Event::Navigate { .. }
            | Event::MenuItem { .. }
            | Event::Input { .. }
            | Event::Submit { .. }
            | Event::Adjust { .. }
            | Event::Dismiss { .. }
    );
    if is_persons {
        *ASKED.lock().unwrap() = Some(Instant::now());
    }
}

/// The person scrolls: what comes now is no answer to their press.
pub(crate) fn scrolled() {
    *ASKED.lock().unwrap() = None;
}

/// Whether a move asked for now, which may be made with movement, is.
pub(crate) fn may_move(moves: bool) -> bool {
    moves && ASKED.lock().unwrap().is_none_or(|at| at.elapsed() >= ANSWERS)
}

fn started(key: &str) {
    let mut moving = MOVING.lock().unwrap();
    moving.retain(|(k, at)| k != key && at.elapsed() < UNDER_WAY);
    moving.push((key.to_string(), Instant::now()));
}

/// A button of the pointer went down: the person takes over from what is moving.
pub(crate) fn pressed(tx: &mut Tx) {
    for (key, at) in MOVING.lock().unwrap().drain(..) {
        if at.elapsed() < UNDER_WAY {
            tx.stop_scroll(key);
        }
    }
}

/// Moves the scroll area keyed `key` to an offset; `NaN` leaves an axis where it is.
pub(crate) fn to(tx: &mut Tx, key: String, x: f32, y: f32) {
    started(&key);
    let spring = rune::Spring::new(SPRING.0, SPRING.1);
    tx.scroll_to_glide(key, x, y, rune::ScrollGlide::new().spring(spring));
}

/// Brings the element or row keyed `key` into view by the smallest move, inside `scope` where one
/// is given. `around` are the scroll areas around it, all of which the move may carry.
pub(crate) fn into_view(tx: &mut Tx, scope: Option<String>, key: String, around: Vec<String>) {
    // The renderer stops the area of the key it is given, or the nearest one around it, and no
    // further out.
    started(scope.as_deref().unwrap_or(&key));
    for area in &around {
        started(area);
    }
    let mut reveal = rune::runtime::ScrollReveal::into_view(scope, key);
    reveal.animated = true;
    // What `Tx::scroll_into_view` does, which only jumps.
    tx.cold_mut().scroll_to.push(reveal);
}

/// Brings the row keyed `row` of the list keyed `list` to the middle, unless it is in view.
pub(crate) fn to_middle(tx: &mut Tx, list: String, row: String) {
    started(&list);
    tx.scroll_center_unless_visible_in(list, row);
}
