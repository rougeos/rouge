//! The system's question to the person (T1734), as far as the compositor has to do with it. The
//! piece of the shell that draws it (`questions = NAMESPACE` in its file, pieces.rs) says on its
//! feed that a question is up, and the person's answer; the compositor alone knows whether the
//! person asked for it, and makes the waiting start's token good again for the press that
//! answered it.
//!
//! On the feed, that piece's state line has `"question":{"mayShow":true}`: false while the screen
//! is locked, another session is in front or an app is being chosen with Command-Tab. With a question up it also has `"up":"7"` and
//! `"asked":true` or `false`: whether the person's last press was the one that started the app.
//! It says (feed.rs, by its rules):
//!
//! - `{"question":"up","number":"7","app":"org.example.App","token":"…"}`: a question stands, for
//!   that app, whose start has that activation token or none. One at a time: a second is
//!   refused. The app is no longer told as opening, and the token is kept meanwhile.
//! - `{"question":"answered","number":"7"}`: the person said yes on the question's surface. It
//!   counts only if their last press went there, and once. The start's token is then as good as
//!   one made for that press, and the app is told as opening again.
//! - `{"question":"down","number":"7"}`: it is taken down with nothing said.
//!
//! Everything it said is dropped when its feed ends.

use std::time::Instant;

use smithay::{
    desktop::{WindowSurfaceType, layer_map_for_output},
    reexports::wayland_server::protocol::wl_surface::WlSurface,
    wayland::{compositor::get_parent, xdg_activation::XdgActivationToken},
};

use crate::state::Comp;

/// The longest number and token taken, as the base's service has them at most.
const NUMBER_MAX: usize = 64;
const TOKEN_MAX: usize = 256;

#[derive(Debug, PartialEq, serde::Deserialize)]
#[serde(tag = "question", rename_all = "lowercase", deny_unknown_fields)]
pub enum Say {
    Up { number: String, app: String, token: Option<String> },
    Answered { number: String },
    Down { number: String },
}

struct Up {
    number: String,
    app: String,
    token: Option<XdgActivationToken>,
    asked: bool,
}

#[derive(Default)]
pub struct Questions {
    up: Option<Up>,
    /// The last of the person's presses that went to the question's surface.
    press: Option<u64>,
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
            self.questions.press = Some(self.activation.presses.number());
        }
    }

    /// Whether the question's surface has the keyboard: it makes way for the app that was
    /// answered for (opening.rs).
    pub fn question_has_keyboard(&self) -> bool {
        self.seat.get_keyboard().and_then(|k| k.current_focus()).is_some_and(|f| self.is_question(&f))
    }

    fn question_may_show(&self) -> bool {
        !self.lock.is_shut() && self.lock.is_in_front() && self.switching().is_none()
    }

    /// What the piece's state line says.
    pub fn question_told(&self) -> serde_json::Value {
        let mut told = serde_json::json!({"mayShow": self.question_may_show()});
        if let Some(up) = &self.questions.up {
            (told["up"], told["asked"]) = (up.number.clone().into(), up.asked.into());
        }
        told
    }

    /// The lock, the session in front or the switcher changed: behind them the person asked for nothing any more.
    pub fn question_look(&mut self) {
        if !self.question_may_show()
            && let Some(up) = &mut self.questions.up
        {
            up.asked = false;
        }
    }

    pub fn question_said(&mut self, i: usize, say: Say) {
        match say {
            Say::Up { number, app, token } => self.question_up(number, app, token),
            Say::Answered { number } => self.question_answered(i, &number),
            Say::Down { number } => {
                if self.questions.up.as_ref().is_some_and(|up| up.number == number) {
                    self.question_over();
                }
            }
        }
    }

    fn question_up(&mut self, number: String, app: String, token: Option<String>) {
        if self.questions.up.is_some() || number.len() > NUMBER_MAX || !crate::awake::is_app_id(&app) {
            tracing::info!("a question is not taken: another stands, or it is none");
            return;
        }
        // The token is a secret: it is never written to the log.
        let token = token.filter(|t| t.len() <= TOKEN_MAX).map(XdgActivationToken::from);
        let asked = self.question_may_show() && token.as_ref().is_some_and(|t| self.activation.hold(t, Instant::now()));
        self.opening_over("a question stands");
        self.launch_over(&app);
        self.questions.up = Some(Up { number, app, token, asked });
        self.feed_area();
    }

    fn question_answered(&mut self, i: usize, number: &str) {
        let is_pressed = self.questions.press == Some(self.activation.presses.number())
            && self.shell[i].client.as_ref().is_some_and(|c| self.activation.presses.is_unused_on(c));
        if !is_pressed || self.questions.up.as_ref().is_none_or(|up| up.number != number) {
            tracing::info!("a question is answered with no press of the person's on it");
            return;
        }
        let Some(up) = self.questions.up.take() else { return };
        self.questions.press = None;
        if let Some(token) = up.token {
            self.renew(&token, up.app, self.activation.presses.number());
        }
        self.feed_area();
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
