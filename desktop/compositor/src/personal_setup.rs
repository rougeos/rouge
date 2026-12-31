//! Personal setup before the desktop (T2946; docs/proposals/personal-setup.md): a new person's theme,
//! wallpaper and accent are asked for by a piece of the shell (`personal_setup = yes`), and until the
//! account says that this is done, the desktop is neither seen nor used.
//!
//! - **Due** is `FIELD` of the person's own row in the accounts list (os/accounts). It is read once at the
//!   start, before anything is shown, and only where a piece asks for it: an ordinary sign-in costs that one
//!   read and starts nothing. While setup shows, the file is followed.
//! - **While it shows** (`At::Up`) the desktop's input is nobody's (`Comp::input_is_taken`) and its pictures
//!   are not drawn (`Comp::desktop_is_covered`): each screen has the piece's surfaces over black, and no
//!   window, piece or wallpaper.
//! - **Its program has a line of its own** (`ENV`), a JSON object a line, which it only reads: the version,
//!   `{"setup":1}`; the screens, the main one first, `{"screens":["eDP-1","DP-2"]}`, at its start and at each
//!   change; and how a level stands just after a key for it (own_line.rs), as the locked screen is told. Only
//!   while setup covers the desktop, and nothing of a level while the screen is locked over it. Nothing else
//!   of the desktop is on it.
//! - **It ends** when the field is gone (`At::Leaving`): the desktop is drawn under the piece's surfaces and
//!   has the input at once, and the piece is ended after `FADE`.
//! - **It is given up**, and the desktop shown, when the program fails; and it is put away for this sign-in by
//!   Command-Escape (way_back.rs), which the compositor takes itself.
//! - **A compositor that dies** while it shows is counted in the runtime folder (`MARK`): after two, the next one
//!   does not show it, so that a fault in it cannot end every sign-in.

use std::{
    fs::File,
    io::Read,
    os::unix::{fs::OpenOptionsExt, net::UnixStream},
    path::{Path, PathBuf},
    thread,
    time::{Duration, Instant},
};

use smithay::{
    backend::{
        input::{ButtonState, InputTime},
        renderer::element::Id,
    },
    desktop::{LayerSurface, WindowSurfaceType, layer_map_for_output},
    input::pointer::{ButtonEvent, CursorImageStatus},
    reexports::{
        calloop::{
            RegistrationToken,
            channel::{Event, channel},
        },
        wayland_server::{Resource, protocol::wl_surface::WlSurface},
    },
    utils::{Logical, Point, SERIAL_COUNTER},
    wayland::shell::wlr_layer::{KeyboardInteractivity, Layer},
};

use crate::{
    feed::{self, LevelIs, SystemKey},
    own_line::{self, KeyLevel},
    screens::ScreenId,
    shell, shortcut_key,
    state::Comp,
};

/// The environment variable that names the program's end of its line.
pub const ENV: &str = "ROUGE_SHELL_SETUP";
/// The line's form.
const LINE: u64 = 1;

/// The field of the person's own row in the accounts list, and the word that says that setup is due. The
/// account service writes it (os/accounts, T2945).
pub const FIELD: &str = "personal_setup";
pub const DUE: &str = "due";
/// The accounts list: one file for each account that is signed in, readable by that account alone.
pub const LIST: &str = "/run/rouge/accounts-list";
/// The list's form that this reads.
const VERSION: u64 = 1;
/// The largest list that is read. An administrator's has everybody.
const LIST_MOST: u64 = 1024 * 1024;

/// How long the program has from each start to its first picture.
const DRAWS: Duration = Duration::from_secs(5);
/// How long it has to fade out over the desktop.
const FADE: Duration = Duration::from_secs(2);
/// So many ends of the program within `ENDS_IN`, and the person gets the desktop.
const ENDS: usize = 3;
const ENDS_IN: Duration = Duration::from_secs(60);
/// So many compositors that died while it showed, and the next does not show it.
const DEATHS: u32 = 2;
/// In the runtime folder: `away` after Command-Escape, else how many compositors have shown it and not ended it.
const MARK: &str = "rouge-compositor-personal-setup";
const AWAY: &str = "away";

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum At {
    /// Not due, or over.
    #[default]
    Off,
    /// The desktop is covered.
    Up,
    /// The account has no field any more: the piece fades out over the desktop.
    Leaving,
}

impl At {
    pub fn name(self) -> &'static str {
        match self {
            At::Off => "off",
            At::Up => "up",
            At::Leaving => "leaving",
        }
    }
}

#[derive(Default)]
pub struct PersonalSetup {
    at: At,
    /// The piece, in `Comp::shell`.
    piece: Option<usize>,
    /// The program's ends, the last `ENDS_IN` of them.
    ends: Vec<Instant>,
    mark: PathBuf,
    /// The clock of the fade.
    fade: Option<RegistrationToken>,
    /// Behind its surfaces, on a screen with none or one that does not cover it.
    pub black: Option<Id>,
    /// The program's line, and the screens as they were last said on it.
    line: Option<(UnixStream, Vec<String>)>,
    /// The last key for a level.
    level: KeyLevel,
}

/// What of it is drawn on one screen (render.rs).
#[derive(Clone, Default)]
pub struct Drawn {
    /// Nothing else of the desktop is drawn.
    pub is_cover: bool,
    /// Front to back.
    pub surfaces: Vec<LayerSurface>,
    pub black: Option<Id>,
}

/// What the person's own row says. None: it cannot be taken (no file, no own row, another form), and
/// what was understood before stays.
pub fn read(file: &Path) -> Option<bool> {
    // No link is followed, and a pipe is opened without waiting for a writer.
    let open = File::options().read(true).custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK).open(file).ok()?;
    if !open.metadata().ok()?.is_file() {
        return None;
    }
    let mut text = Vec::new();
    open.take(LIST_MOST + 1).read_to_end(&mut text).ok()?;
    if text.len() as u64 > LIST_MOST {
        return None;
    }
    let list: serde_json::Value = serde_json::from_slice(&text).ok()?;
    if list.get("version")?.as_u64()? != VERSION {
        return None;
    }
    let own = list.get("accounts")?.as_array()?.iter().find(|row| row.get("own") == Some(&true.into()))?;
    Some(own.get(FIELD).and_then(serde_json::Value::as_str) == Some(DUE))
}

/// What is in the mark: none, none has shown it.
fn marked(mark: &Path) -> Result<u32, ()> {
    match std::fs::read_to_string(mark) {
        Ok(said) if said.trim() == AWAY => Err(()),
        Ok(said) => Ok(said.trim().parse().unwrap_or(0)),
        Err(_) => Ok(0),
    }
}

fn set_mark(mark: &Path, to: Option<&str>) {
    let done = match to {
        Some(said) => std::fs::write(mark, said),
        None => std::fs::remove_file(mark).or_else(|e| (e.kind() == std::io::ErrorKind::NotFound).then_some(()).ok_or(e)),
    };
    if let Err(e) = done {
        tracing::warn!("personal setup: {} cannot be written: {e}", mark.display());
    }
}

/// Before the shell's processes are started, in a person's session: whether setup is due, and with that
/// whether its piece is started at all. `list`: the accounts list's folder; none, it is not read.
/// `runtime`: the session's runtime folder.
pub fn start(state: &mut Comp, list: Option<PathBuf>, runtime: &Path) {
    let Some(piece) = state.shell.iter().position(|p| p.personal_setup) else { return };
    // Not started unless all below says so.
    (state.shell[piece].stopped, state.shell[piece].shows) = (true, false);
    let Some(list) = list else { return };
    // SAFETY: a plain libc call.
    let name = format!("{}.json", unsafe { libc::getuid() });
    match read(&list.join(&name)) {
        Some(false) => return,
        Some(true) => {}
        None => return tracing::warn!("personal setup: the accounts list cannot be read: the desktop is shown"),
    }
    let mark = runtime.join(MARK);
    let died = match marked(&mark) {
        Err(()) => return tracing::info!("personal setup: put away for this sign-in"),
        Ok(died) => died,
    };
    if died >= DEATHS {
        return tracing::warn!("personal setup: {died} compositors ended while it showed: the desktop is shown");
    }
    let (tell, told) = channel();
    let followed = state.handle.insert_source(told, |event, _, state| {
        if let Event::Msg(false) = event {
            state.personal_setup_ends();
        }
    });
    let folder = list.clone();
    let watched = followed.map_err(|e| e.to_string()).and_then(|_| {
        thread::Builder::new()
            .name("personal-setup".into())
            .spawn(move || shortcut_key::follow(&folder, &name, Duration::ZERO, &tell, read))
            .map_err(|e| e.to_string())
    });
    // (A cover that nothing could lift is not put up.)
    if let Err(e) = watched {
        return tracing::warn!("personal setup: the accounts list is not followed ({e}): the desktop is shown");
    }
    set_mark(&mark, Some(&(died + 1).to_string()));
    (state.shell[piece].stopped, state.shell[piece].shows) = (false, true);
    state.personal_setup = PersonalSetup { at: At::Up, piece: Some(piece), mark, black: Some(Id::new()), ..Default::default() };
    tracing::info!("personal setup: due, and shown before the desktop");
}

impl Comp {
    pub fn personal_setup_at(&self) -> At {
        self.personal_setup.at
    }

    /// Whether the desktop is not seen: the screen is locked, or personal setup shows. (The desktop's program
    /// is then asked how a level stands, its own pill being unseen: feed.rs.)
    pub fn desktop_is_covered(&self) -> bool {
        self.lock.is_shut() || self.personal_setup.at == At::Up
    }

    /// Whether it is personal setup's surfaces that the person's input goes to now: nothing of the lock's
    /// or of a question is over them.
    pub fn personal_setup_in_front(&self) -> bool {
        self.personal_setup.at == At::Up && !self.lock.is_shut() && !self.asking.has_input()
    }

    /// Whether the input is not `surface`'s to have, being the desktop's while that is taken.
    pub fn is_taken_from(&self, surface: &WlSurface) -> bool {
        self.input_is_taken() && !(self.personal_setup_in_front() && is_of_setup(surface))
    }

    /// The surfaces of the piece on `screen`, front to back.
    pub fn personal_setup_surfaces(&self, screen: ScreenId) -> Vec<LayerSurface> {
        let map = layer_map_for_output(&self.screens[screen].output);
        [Layer::Overlay, Layer::Top, Layer::Bottom, Layer::Background]
            .into_iter()
            .flat_map(|layer| map.layers_on(layer).rev())
            .filter(|l| is_of_setup(l.wl_surface()))
            .cloned()
            .collect()
    }

    /// The word list of a typing method on `screen`, which is drawn over setup.
    pub fn personal_setup_words(&self, screen: ScreenId) -> Vec<LayerSurface> {
        let map = layer_map_for_output(&self.screens[screen].output);
        map.layers()
            .filter(|l| {
                l.wl_surface().client().and_then(|c| shell::running(self, &c)).is_some_and(|i| self.shell[i].words.as_deref() == Some(l.namespace()))
            })
            .cloned()
            .collect()
    }

    /// What a frame of `screen` has of it.
    pub fn personal_setup_drawn(&self, screen: ScreenId) -> Drawn {
        let at = self.personal_setup.at;
        if at == At::Off {
            return Drawn::default();
        }
        let is_cover = at == At::Up;
        // The bar is not seen under it, and what records must be (D87): the shell's dot, over all of it.
        let mut surfaces = self.recording_dots(screen);
        if is_cover {
            surfaces.extend(self.personal_setup_words(screen));
        }
        surfaces.extend(self.personal_setup_surfaces(screen));
        Drawn { is_cover, surfaces, black: self.personal_setup.black.clone() }
    }

    /// The shell's dot for a microphone in use on `screen` (render.rs). Only pieces have layer surfaces
    /// (globals.rs), so no other program draws over setup by taking the name.
    fn recording_dots(&self, screen: ScreenId) -> Vec<LayerSurface> {
        let map = layer_map_for_output(&self.screens[screen].output);
        map.layers()
            .filter(|l| l.namespace().rsplit('.').next() == Some(crate::render::RECORDING_DOT))
            .cloned()
            .collect()
    }

    /// What setup has under a point.
    pub fn personal_setup_under(&self, pos: Point<f64, Logical>) -> Option<(WlSurface, Point<f64, Logical>)> {
        let screen = self.screen_at(pos);
        let corner = self.output_rect(screen).loc;
        let surfaces = self.personal_setup_words(screen).into_iter().chain(self.personal_setup_surfaces(screen));
        for l in surfaces {
            let Some(geo) = layer_map_for_output(&self.screens[screen].output).layer_geometry(&l) else { continue };
            let on = pos - corner.to_f64() - geo.loc.to_f64();
            if let Some((s, at)) = l.surface_under(on, WindowSurfaceType::ALL) {
                return Some((s, (at + geo.loc + corner).to_f64()));
            }
        }
        None
    }

    /// The surface of setup that asks for the keyboard: the main screen's first.
    pub fn personal_setup_keyboard(&self) -> Option<WlSurface> {
        let main = self.main_screen();
        std::iter::once(main).chain(self.screens.ids()).find_map(|screen| {
            self.personal_setup_surfaces(screen)
                .into_iter()
                .find(|l| l.cached_state().keyboard_interactivity != KeyboardInteractivity::None)
                .map(|l| l.wl_surface().clone())
        })
    }

    /// The keyboard where setup has it: its panel's, or a menu's of its.
    pub fn personal_setup_follows(&mut self) {
        let focus = self.seat.get_keyboard().unwrap().current_focus();
        if focus.as_ref().is_some_and(is_of_setup) {
            return;
        }
        match self.personal_setup_keyboard() {
            Some(panel) => self.give_keyboard(Some(panel), SERIAL_COUNTER.next_serial()),
            None if focus.is_some() => self.keyboard_to_nobody(),
            None => {}
        }
    }

    /// A press or a release while setup is in front: its surfaces' alone, and nothing of the desktop looks at it.
    pub fn personal_setup_button(&mut self, button: u32, state: ButtonState, time: InputTime) {
        let pointer = self.seat.get_pointer().unwrap();
        let serial = SERIAL_COUNTER.next_serial();
        if state == ButtonState::Pressed {
            self.buttons_down.retain(|b| *b != button);
            if self.buttons_down.len() < 32 {
                self.buttons_down.push(button);
            }
            self.kept_presses.retain(|b| *b != button);
            let at = pointer.current_location();
            if self.word_list_press(at) {
                return self.press_kept(button);
            }
            if !pointer.is_grabbed() {
                self.refresh_pointer_focus();
            }
            let on = pointer.current_focus().map(|f| f.0);
            self.note_input(serial, on.as_ref());
            if let Some(panel) = on.filter(is_of_setup) {
                let panel = self.layer_root(&panel);
                if panel.as_ref().is_some_and(|p| self.layer_takes_keyboard(p)) {
                    self.give_keyboard(panel, SERIAL_COUNTER.next_serial());
                }
            }
        } else {
            self.buttons_down.retain(|b| *b != button);
            if let Some(i) = self.kept_presses.iter().position(|b| *b == button) {
                self.kept_presses.remove(i);
                return;
            }
        }
        pointer.button(self, &ButtonEvent { button, state, serial, time });
        pointer.frame(self);
    }

    /// The program's end of its line, at its start.
    pub fn personal_setup_attach(&mut self, stream: UnixStream) {
        self.personal_setup_line_gone();
        self.personal_setup.line = Some((stream, Vec::new()));
        self.personal_setup_say(&serde_json::json!({"setup": LINE}));
        self.personal_setup_turn();
    }

    /// Its program ended, or setup did.
    pub fn personal_setup_line_gone(&mut self) {
        self.personal_setup.level = None;
        if let Some((stream, _)) = self.personal_setup.line.take() {
            feed::close(stream);
        }
    }

    /// At the end of each turn of the loop: the screens, if they are others than were said.
    pub fn personal_setup_turn(&mut self) {
        if self.personal_setup.at != At::Up || self.personal_setup.line.is_none() {
            return;
        }
        let screens = self.screens_told(self.lock_program_main());
        if self.personal_setup.line.as_ref().is_some_and(|(_, said)| *said != screens) {
            self.personal_setup_say(&serde_json::json!({"screens": &screens}));
            if let Some((_, said)) = &mut self.personal_setup.line {
                *said = screens;
            }
        }
    }

    /// A line that is not taken at once ends the line, not the program: it goes on without it.
    fn personal_setup_say(&mut self, line: &serde_json::Value) {
        if self.personal_setup.line.as_ref().is_some_and(|(stream, _)| !own_line::write(stream, line)) {
            tracing::warn!("personal setup: its program does not take what it is told: its line is closed");
            self.personal_setup_line_gone();
        }
    }

    /// A system key went to the desktop's program behind setup, pressed or repeated.
    pub fn personal_setup_level_key(&mut self, key: SystemKey) {
        own_line::key_pressed(&mut self.personal_setup.level, key);
    }

    /// The desktop's program says how a level stands: passed on after a key for it alone, while setup is
    /// what is seen. (Locked over it, the locked screen's program is told, and this one is not.)
    pub fn personal_setup_level(&mut self, is: &LevelIs) {
        let is_seen = self.personal_setup.at == At::Up && !self.lock.is_shut() && !self.unused.rests();
        if is_seen && own_line::takes(&mut self.personal_setup.level, is.level) {
            self.personal_setup_say(&serde_json::json!(is));
        }
    }

    /// A layer surface of the piece committed a picture.
    pub fn personal_setup_drew(&mut self) {
        if self.personal_setup.at == At::Up {
            self.schedule_redraw();
        }
    }

    /// Its program was started: it has `DRAWS` to its first picture.
    pub fn personal_setup_started(&mut self, i: usize, generation: u64) {
        if self.personal_setup.at != At::Up || self.personal_setup.piece != Some(i) {
            return;
        }
        let draws = self.personal_setup_draws.unwrap_or(DRAWS);
        let late = self.handle.insert_source(smithay::reexports::calloop::timer::Timer::from_duration(draws), move |_, _, state| {
            if state.personal_setup.at == At::Up && state.shell[i].generation() == generation && state.shell[i].drew.is_none() {
                state.personal_setup_gives_up("its program drew nothing in time");
            }
            smithay::reexports::calloop::timer::TimeoutAction::Drop
        });
        if late.is_err() {
            self.personal_setup_gives_up("there is no clock for its program's first picture");
        }
    }

    /// Its program ended, or could not be started (shell.rs). True where it is not to be started again.
    pub fn personal_setup_died(&mut self, i: usize, is_for_good: bool) -> bool {
        if self.personal_setup.piece != Some(i) {
            return false;
        }
        match self.personal_setup.at {
            At::Off => true,
            At::Leaving => {
                self.personal_setup_over();
                true
            }
            At::Up => {
                let now = Instant::now();
                self.personal_setup.ends.retain(|at| now.duration_since(*at) < ENDS_IN);
                self.personal_setup.ends.push(now);
                let is_given_up = is_for_good || self.personal_setup.ends.len() >= ENDS;
                if is_given_up {
                    self.personal_setup_gives_up("its program keeps ending");
                }
                is_given_up
            }
        }
    }

    /// The account has no field any more: the desktop is there and has the input, and the piece fades out
    /// over it.
    pub fn personal_setup_ends(&mut self) {
        if self.personal_setup.at != At::Up {
            return;
        }
        tracing::info!("personal setup: finished: the desktop has the input");
        set_mark(&self.personal_setup.mark, None);
        let fade = self.after(FADE, |state| {
            state.personal_setup.fade = None;
            state.personal_setup_over();
        });
        self.personal_setup.fade = fade;
        let is_fading = self.personal_setup.fade.is_some();
        self.personal_setup_lets_go(At::Leaving);
        if !is_fading {
            self.personal_setup_over();
        }
    }

    /// The person gets the desktop, and setup stays due.
    fn personal_setup_gives_up(&mut self, why: &str) {
        tracing::warn!("personal setup: {why}: the desktop is shown, and it stays due");
        set_mark(&self.personal_setup.mark, None);
        self.personal_setup_lets_go(At::Off);
        self.personal_setup_stops();
    }

    /// Command-Escape: it is put away until the next sign-in.
    pub fn personal_setup_puts_away(&mut self) {
        if self.personal_setup.at != At::Up {
            return;
        }
        tracing::info!("personal setup: put away by the person for this sign-in");
        set_mark(&self.personal_setup.mark, Some(AWAY));
        self.personal_setup_lets_go(At::Off);
        self.personal_setup_stops();
    }

    /// The fade is over, or the program left.
    fn personal_setup_over(&mut self) {
        if let Some(clock) = self.personal_setup.fade.take() {
            self.handle.remove(clock);
        }
        self.personal_setup.at = At::Off;
        self.personal_setup_stops();
        self.schedule_redraw();
    }

    fn personal_setup_stops(&mut self) {
        self.personal_setup_line_gone();
        let Some(i) = self.personal_setup.piece else { return };
        self.shell[i].stopped = true;
        shell::ready_in(self, i, "personal setup is over");
        shell::end(self, i);
    }

    /// The cover is lifted, to `to`. **What went down under it is delivered to nobody else:** the program is
    /// told that it went up, and the real release goes nowhere.
    fn personal_setup_lets_go(&mut self, to: At) {
        let is_in_front = self.personal_setup_in_front();
        if is_in_front {
            let pointer = self.seat.get_pointer().unwrap();
            let time = InputTime::now();
            for button in self.buttons_down.clone() {
                if !self.kept_presses.contains(&button) {
                    pointer.button(self, &ButtonEvent { button, state: ButtonState::Released, serial: SERIAL_COUNTER.next_serial(), time });
                }
            }
            pointer.frame(self);
            self.end_menus_under_setup();
            pointer.unset_grab(self, SERIAL_COUNTER.next_serial(), time);
            for button in self.buttons_down.clone() {
                self.press_kept(button);
            }
            self.held_keys_end();
            self.typing_breaks_off();
            self.key_repeat_stop();
        }
        self.personal_setup.at = to;
        // The bar is seen again: it is no longer asked for the levels.
        self.feed_update();
        // Nothing pressed under it opens or asks for anything.
        self.recent_input.clear();
        self.activation.forget();
        self.cursor_status = CursorImageStatus::default_named();
        // (Behind the lock or a question, their end gives everything back.)
        if is_in_front {
            let had = self.focus_return.take();
            if !self.give_back(had.as_ref()) {
                self.keyboard_to_top();
            }
        }
        self.feed_sync();
        self.feed_area();
        self.dock_changed();
        self.refresh_pointer_focus();
        self.schedule_redraw();
    }

    /// Its own open menus go with it.
    fn end_menus_under_setup(&mut self) {
        if let Some((serial, grab)) = self.client_grab.as_ref().and_then(|g| Some((g.serial, g.popup.clone()?))) {
            self.end_menus(serial, grab);
        }
    }

    /// What the control socket says of it.
    pub fn personal_setup_report(&self) -> serde_json::Value {
        let piece = self.personal_setup.piece.map(|i| &self.shell[i]);
        serde_json::json!({"at": self.personal_setup.at.name(), "runs": piece.is_some_and(|p| p.is_running()), "drew": piece.is_some_and(|p| p.drew.is_some()), "ends": self.personal_setup.ends.len()})
    }

    /// On the compositor's clean exit: that was no death.
    pub fn personal_setup_leaves(&mut self) {
        if self.personal_setup.at == At::Up {
            set_mark(&self.personal_setup.mark, None);
        }
    }
}

/// Whether a surface is of the piece's program.
pub fn is_of_setup(surface: &WlSurface) -> bool {
    surface.client().is_some_and(|c| shell::draws_personal_setup(&c))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_the_own_row_says() {
        let file = std::env::temp_dir().join(format!("rouge-personal-setup-{}", std::process::id()));
        let of = |text: &str| {
            std::fs::write(&file, text).unwrap();
            read(&file)
        };
        let row = |own: bool, more: &str| format!(r#"{{"account":"a","own":{own},"name":"tom"{more}}}"#);
        let list = |rows: &[String]| format!(r#"{{"version":1,"complete":true,"accounts":[{}]}}"#, rows.join(","));
        assert_eq!(of(&list(&[row(true, r#","personal_setup":"due""#)])), Some(true));
        assert_eq!(of(&list(&[row(true, "")])), Some(false));
        assert_eq!(of(&list(&[row(true, r#","personal_setup":"later""#)])), Some(false));
        // Another's row says nothing of the reader.
        assert_eq!(of(&list(&[row(false, r#","personal_setup":"due""#), row(true, "")])), Some(false));
        assert_eq!(of(&list(&[row(false, r#","personal_setup":"due""#)])), None);
        for bad in ["", "{", r#"{"accounts":[]}"#, r#"{"version":2,"accounts":[{"own":true}]}"#, r#"{"version":1}"#] {
            assert_eq!(of(bad), None, "{bad}");
        }
        std::fs::remove_file(&file).unwrap();
        assert_eq!(read(&file), None, "no file");
        let long = list(&[row(true, &format!(r#","x":"{}""#, "a".repeat(LIST_MOST as usize)))]);
        assert_eq!(of(&long), None);
        std::fs::remove_file(&file).unwrap();
    }
}
