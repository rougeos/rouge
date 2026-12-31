//! The system's question to the person (T1734), as far as the compositor has to do with it. The
//! piece of the shell that draws it (`questions = NAMESPACE` in its file, pieces.rs) says on its
//! feed that a question is up, and the person's answer; the compositor alone knows whether the
//! person asked for it, and gives the press that answered it to the app: to the waiting
//! start's token, or, of a start that had none, to the app's first window.
//!
//! On the feed, that piece's state line has `"question":{"mayShow":true}`: false while the screen
//! is locked, another session is in front or an app is being chosen with Command-Tab. With a question up it also has `"up":"7"` and
//! `"asked":true` or `false`: whether the person's last press was the one that started the app.
//! It says (feed.rs, by its rules):
//!
//! - `{"question":"up","number":"7","app":"org.example.App","token":"…"}`: a question stands, for
//!   that app, whose start has that activation token or none. One at a time: it takes the place
//!   of one that stood. The app is no longer told as opening, and the token is kept meanwhile.
//!   `asked` stays true while every press since has been on the question; only then is its
//!   surface given the keyboard by itself.
//! - `{"question":"answered","number":"7","press":3}`: the person pressed a button of the
//!   question's surface, and the piece asks whether the press counts, before it does anything with
//!   it. The state line says `"judged":{"press":3,"counts":true}`. It
//!   counts only if their last press went there, once, while a question may be shown, and if that
//!   press began half a second or more after the question was said up (also again), its surface was
//!   first drawn, and it could be seen again: by the compositor's own clock. A press on it before
//!   then starts the half second again: a question waits until the person has stopped pressing. A
//!   plain key within a second of another is typing and does not count (a Space after a Tab is no
//!   plain key, nor are Return and Escape: activation.rs). The
//!   start's token is then as good as one made for that press, for a window of that app alone,
//!   and the app is told as opening again. With no token, the first window of a sandbox of that
//!   app takes the press (`Activation::named_for`), by the rules of every press: once, while it
//!   is the last one, and not for long.
//! - `{"question":"down","number":"7"}`: it is taken down with nothing said.
//! - `{"question":"move","number":"7"}`: the person pressed an empty part of the card, and it goes
//!   where the pointer goes while the button is held. The compositor moves the whole surface, by
//!   margins of its own that no commit of the program's undoes, and keeps the card (the surface's
//!   input region) whole in the screen's room, clear of the menu bar. That press answers nothing.
//!   The next question is in the middle again. Nobody is told where it stands.
//!
//! Everything it said is dropped when its feed ends.

use std::time::{Duration, Instant};

use smithay::{
    desktop::{LayerSurface, WindowSurfaceType, layer_map_for_output},
    input::pointer::{Focus, GrabStartData},
    reexports::wayland_server::protocol::wl_surface::WlSurface,
    utils::{Logical, Point, Rectangle, SERIAL_COUNTER},
    wayland::{
        compositor::{RectangleKind, SurfaceAttributes, get_parent, with_states},
        shell::wlr_layer::{LayerSurfaceCachedState, Margins},
        xdg_activation::XdgActivationToken,
    },
};

use crate::{grabs::QuestionGrab, screens::ScreenId, state::Comp};

/// The left button.
const BTN_LEFT: u32 = 0x110;

/// The longest number and token taken, as the base's service has them at most.
const NUMBER_MAX: usize = 64;
const TOKEN_MAX: usize = 256;

#[derive(Debug, PartialEq, serde::Deserialize)]
#[serde(tag = "question", rename_all = "lowercase", deny_unknown_fields)]
pub enum Say {
    Up { number: String, app: String, token: Option<String> },
    Answered { number: String, press: u32 },
    Move { number: String },
    Down {
        number: String,
        /// The person's yes is saved: the app opens.
        #[serde(default)]
        saved: bool,
    },
}

struct Up {
    number: String,
    app: String,
    token: Option<XdgActivationToken>,
    asked: bool,
    /// The last press up to which every one since it was up was on the question.
    upto: u64,
    /// Since when it has been where the person sees it, as it is now.
    since: Instant,
    /// The person's press on it that last counted.
    counted: Option<u64>,
}

/// How long it has to have been there before a press on it can be a yes.
pub const SETTLED: Duration = Duration::from_millis(500);

#[derive(Default)]
pub struct Questions {
    up: Option<Up>,
    /// The last of the person's presses that went to the question's surface.
    press: Option<(u64, Instant)>,
    /// Its surface that has a picture.
    drawn: Option<WlSurface>,
    /// What was last asked about a press, by the number the piece gave it, and whether it counts.
    judged: Option<(u32, bool)>,
    /// Whether a question could be shown when last looked, and how often that ended: the piece
    /// hears of each time, also of one that was over before it was told.
    was_shown: bool,
    hidden: u32,
    /// How far the person has moved the card from where its program has it.
    moved: Point<i32, Logical>,
}

impl Comp {
    /// Whether `surface` is the question's, or a part of it.
    fn is_question(&self, surface: &WlSurface) -> bool {
        let Some(i) = self.shell.iter().position(|p| p.questions.is_some()) else { return false };
        let mut root = surface.clone();
        while let Some(parent) = get_parent(&root) {
            root = parent;
        }
        self.screens.ids().any(|screen| {
            layer_map_for_output(&self.screens[screen].output)
                .layer_for_surface(&root, WindowSurfaceType::TOPLEVEL)
                .is_some_and(|l| crate::launcher::is_of(self, l, i, self.shell[i].questions.as_deref()) == Some(true))
        })
    }

    /// The person's last press went to `surface`.
    pub fn question_pressed(&mut self, surface: &WlSurface) {
        if self.is_question(surface) {
            let (number, now) = (self.activation.presses.number(), Instant::now());
            self.questions.press = Some((number, now));
            // A question waits until the person has stopped pressing.
            if let Some(up) = self.questions.up.as_mut().filter(|up| now.saturating_duration_since(up.since) < SETTLED) {
                up.since = now;
            }
            if let Some(up) = self.questions.up.as_mut().filter(|up| up.upto + 1 == number) {
                up.upto = number;
            }
        }
    }

    /// `surface` was committed: one of the question's that has its first picture is new to the
    /// person.
    pub fn question_commit(&mut self, surface: &WlSurface, has_buffer: bool) {
        if self.questions.up.is_none() || get_parent(surface).is_some() || !self.is_question(surface) {
            return;
        }
        if !has_buffer {
            self.questions.drawn.take_if(|drawn| *drawn == *surface);
        } else if self.questions.drawn.replace(surface.clone()).as_ref() != Some(surface)
            && let Some(up) = &mut self.questions.up
        {
            up.since = Instant::now();
        }
    }

    /// The person pressed something, somewhere: the piece is told once the press has gone where
    /// it goes.
    pub fn question_press_look(&mut self) {
        if self.questions.up.is_some() {
            self.soon(|state| state.feed_area());
        }
    }

    /// Whether the person asked for the question that is up, and has pressed nowhere else since.
    fn question_asked(&self) -> bool {
        self.questions.up.as_ref().is_some_and(|up| up.asked && up.upto == self.activation.presses.number())
    }

    /// Whether `layer` is the question's and nobody asked for it: it is then not given the
    /// keyboard by itself, whatever it asks for. (Looked at with the screen's layer map in hand.)
    pub fn is_unasked_question(&self, layer: &LayerSurface) -> bool {
        let Some(i) = self.shell.iter().position(|p| p.questions.is_some()) else { return false };
        crate::launcher::is_of(self, layer, i, self.shell[i].questions.as_deref()) == Some(true) && !self.question_asked()
    }

    /// Whether the question's surface has the keyboard: it makes way for the app that was
    /// answered for (opening.rs).
    pub fn question_has_keyboard(&self) -> bool {
        self.seat.get_keyboard().and_then(|k| k.current_focus()).is_some_and(|f| self.is_question(&f))
    }

    /// The surface of the question that stands, and whether it has for half a second.
    pub fn question_in_sight(&self) -> Option<(WlSurface, bool)> {
        let up = self.questions.up.as_ref().filter(|_| self.question_may_show())?;
        let drawn = self.questions.drawn.as_ref().filter(|drawn| self.is_question(drawn))?;
        Some((drawn.clone(), up.since.elapsed() >= SETTLED))
    }

    fn question_may_show(&self) -> bool {
        !self.input_is_taken() && self.lock.is_in_front() && self.switching().is_none()
    }

    /// What the piece's state line says.
    pub fn question_told(&self) -> serde_json::Value {
        let mut told = serde_json::json!({"mayShow": self.question_may_show()});
        told["hidden"] = self.questions.hidden.into();
        if let Some(up) = &self.questions.up {
            (told["up"], told["asked"]) = (up.number.clone().into(), self.question_asked().into());
        }
        if let Some((press, counts)) = self.questions.judged {
            told["judged"] = serde_json::json!({"press": press, "counts": counts});
        }
        told
    }

    /// The lock, the session in front or the switcher changed: behind them the person asked for nothing any more.
    pub fn question_look(&mut self) {
        let may_show = self.question_may_show();
        let was_shown = std::mem::replace(&mut self.questions.was_shown, may_show);
        if was_shown && !may_show {
            self.questions.hidden += 1;
        }
        if !was_shown && may_show && let Some(up) = &mut self.questions.up {
            up.since = Instant::now();
        }
        if !may_show && let Some(up) = &mut self.questions.up {
            up.asked = false;
        }
    }

    pub fn question_said(&mut self, i: usize, say: Say) {
        match say {
            Say::Up { number, app, token } => self.question_up(number, app, token),
            Say::Answered { number, press } => self.question_answered(i, &number, press),
            Say::Move { number } => self.question_move(&number),
            Say::Down { number, saved } => {
                if self.questions.up.as_ref().is_some_and(|up| up.number == number) {
                    if saved {
                        self.question_saved();
                    }
                    self.question_over();
                }
            }
        }
    }

    fn question_up(&mut self, number: String, app: String, token: Option<String>) {
        if number.len() > NUMBER_MAX || !crate::awake::is_app_id(&app) {
            tracing::info!("a question is not taken: it is none");
            return;
        }
        // The token is a secret: it is never written to the log.
        let token = token.filter(|t| t.len() <= TOKEN_MAX).map(XdgActivationToken::from);
        // The same question said again: what it asks has changed.
        if let Some(up) = self.questions.up.as_mut().filter(|up| up.number == number && up.app == app && up.token == token) {
            up.since = Instant::now();
            self.feed_area();
            return;
        }
        // One piece speaks, and its last word counts.
        self.question_over();
        // Each question begins in the middle.
        if self.questions.moved != (0, 0).into() {
            self.question_place((0, 0).into());
        }
        // Held whether or not it may be shown now: a start from behind the lock keeps its token.
        let (press, is_asking) = token.as_ref().map_or((None, false), |t| self.activation.hold(t, Instant::now()));
        // Another app that opens meanwhile keeps its wait.
        if press.is_some_and(|press| self.opening_is_of(press)) {
            self.opening_over("a question stands");
        }
        self.launch_over(&app);
        let (asked, upto) = (is_asking && self.question_may_show(), self.activation.presses.number());
        self.questions.up = Some(Up { number, app, token, asked, upto, since: Instant::now(), counted: None });
        self.feed_area();
    }

    /// Whether the person's last press is a yes to that question, or why not.
    fn question_counts(&self, i: usize, number: &str) -> Result<u64, &'static str> {
        let up = self.questions.up.as_ref().filter(|up| up.number == number).ok_or("that question is not up")?;
        // Behind the lock, another session or the switcher there is nothing to say yes to.
        if !self.question_may_show() {
            return Err("none may be shown");
        }
        let now = self.activation.presses.number();
        let at = self.questions.press.filter(|(n, _)| *n == now).map(|(_, at)| at);
        let is_unused = self.shell[i].client.as_ref().is_some_and(|c| self.activation.presses.is_unused_on(c));
        let at = at.filter(|_| is_unused).ok_or("no press of the person's is on it")?;
        if at.saturating_duration_since(up.since) < SETTLED {
            return Err("the press began too soon");
        }
        if self.activation.presses.is_typing(at) {
            return Err("the key was typing");
        }
        Ok(now)
    }

    fn question_answered(&mut self, i: usize, number: &str, press: u32) {
        let counted = self.question_counts(i, number);
        match counted {
            Ok(by) => {
                if let Some(up) = &mut self.questions.up {
                    up.counted = Some(by);
                }
            }
            Err(why) => tracing::info!("a press on a question does not count: {why}"),
        }
        self.questions.judged = Some((press, counted.is_ok()));
        self.feed_area();
    }

    /// The person's yes is saved: if a press on it counted, that press opens the app.
    fn question_saved(&mut self) {
        let Some(up) = &mut self.questions.up else { return };
        let Some(press) = up.counted else { return };
        let (token, app) = (up.token.take(), up.app.clone());
        self.open_answered(token.as_ref(), app, press);
    }

    /// Whether the question of that number can be moved now.
    pub fn question_moves(&self, number: &str) -> bool {
        self.questions.up.as_ref().is_some_and(|up| up.number == number) && self.question_may_show()
    }

    /// The person holds the button on an empty part of the card: from here it is the compositor's,
    /// which has the pointer until the button is let go. No program hears of the rest of the press.
    fn question_move(&mut self, number: &str) {
        let pointer = self.seat.get_pointer().unwrap();
        // (A press that was let go before the word of it came moves nothing.)
        let Some(start) = pointer.grab_start_data().filter(|d| d.button == BTN_LEFT) else { return };
        let Some(surface) = start.focus.as_ref().map(|(under, _)| under.0.clone()) else { return };
        if !self.question_moves(number) || !self.is_question(&surface) {
            return;
        }
        // Its press answers nothing, whatever is said of it later.
        self.questions.press = None;
        let at = pointer.current_location();
        let start_data = GrabStartData { focus: None, button: BTN_LEFT, location: at };
        let grab = QuestionGrab { start_data, number: number.to_owned(), from: self.questions.moved };
        // As every grab of ours (T449).
        self.cancel_hold();
        pointer.set_grab(self, grab, SERIAL_COUNTER.next_serial(), Focus::Clear);
    }

    /// The question's surface and the screen it is on.
    fn question_layer(&self) -> Option<(ScreenId, LayerSurface)> {
        let i = self.shell.iter().position(|p| p.questions.is_some())?;
        self.screens.ids().find_map(|screen| {
            layer_map_for_output(&self.screens[screen].output)
                .layers()
                // The newest: what an older one of the program's left behind is under it.
                .rev()
                .find(|l| crate::launcher::is_of(self, l, i, self.shell[i].questions.as_deref()) == Some(true))
                .map(|l| (screen, l.clone()))
        })
    }

    /// Puts the card `to` from where its program has it, or as near as it can be: whole in the
    /// screen's room.
    pub fn question_place(&mut self, to: Point<i32, Logical>) {
        let Some((screen, layer)) = self.question_layer() else {
            self.questions.moved = (0, 0).into();
            return;
        };
        let surface = layer.wl_surface().clone();
        let output = self.screens[screen].output.clone();
        let Some(geo) = layer_map_for_output(&output).layer_geometry(&layer) else { return };
        let mut room: Rectangle<i32, Logical> = self.usable_rect(screen);
        room.loc -= self.output_rect(screen).loc;
        let card = with_states(&surface, |states| {
            let region = states.cached_state.get::<SurfaceAttributes>().current().input_region.clone();
            let added = region.into_iter().flat_map(|r| r.rects).filter(|(kind, _)| matches!(kind, RectangleKind::Add));
            added.map(|(_, r)| r).reduce(|a, b| a.merge(b))
        });
        let had = self.questions.moved;
        // (A surface that takes the pointer everywhere, or nowhere yet, has no card to keep in.)
        let to = match card {
            Some(card) if to != (0, 0).into() => within(to, Rectangle::new(card.loc + geo.loc - had, card.size), room),
            _ => to,
        };
        self.questions.moved = to;
        if to == (0, 0).into() && had == to {
            return;
        }
        with_states(&surface, |states| {
            let mut state = states.cached_state.get::<LayerSurfaceCachedState>();
            state.current().margin = Margins { top: to.y, left: to.x, bottom: -to.y, right: -to.x };
        });
        layer_map_for_output(&output).arrange();
        self.pointer_recheck = true;
        self.schedule_redraw();
    }

    /// A commit of the question's surface brought its own margins back.
    pub fn question_place_commit(&mut self, surface: &WlSurface) {
        let moved = self.questions.moved;
        if moved != (0, 0).into() && self.questions.up.is_some() && self.is_question(surface) {
            self.question_place(moved);
        }
    }

    /// It is down, or its piece is gone: the token is not kept any more.
    pub fn question_over(&mut self) {
        let Some(up) = self.questions.up.take() else { return };
        if let Some(token) = &up.token {
            self.activation.let_go(token);
        }
        self.feed_area();
    }
}

/// The nearest move to `to` that has all of `card` in `room`. One that is larger than the room
/// begins where the room does, so that its top stays in sight.
fn within(to: Point<i32, Logical>, card: Rectangle<i32, Logical>, room: Rectangle<i32, Logical>) -> Point<i32, Logical> {
    let one = |to: i32, at: i32, size: i32, from: i32, all: i32| {
        let lo = from - at;
        to.clamp(lo, lo.max(from + all - at - size))
    };
    (one(to.x, card.loc.x, card.size.w, room.loc.x, room.size.w), one(to.y, card.loc.y, card.size.h, room.loc.y, room.size.h)).into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_card_stays_whole_in_the_room() {
        let room = Rectangle::new((0, 28).into(), (1000, 700).into());
        let card = Rectangle::new((300, 200).into(), (400, 300).into());
        let to = |x, y| within((x, y).into(), card, room);
        assert_eq!(to(10, -20), (10, -20).into());
        assert_eq!(to(-900, -900), (-300, -172).into());
        assert_eq!(to(900, 900), (300, 228).into());
        let tall = Rectangle::new((300, 0).into(), (400, 900).into());
        assert_eq!(within((0, 50).into(), tall, room), (0, 28).into());
    }
}
