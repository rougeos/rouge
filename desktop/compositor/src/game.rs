//! Game mode, the desktop's half (T1961, D441): while a game fills the screen, the base gives it
//! more of the computer (specs/34-session.md, section 10). That is on while the unit
//! `rouge-game@UNIT.service` of the person's service manager runs, UNIT being the game's own.
//!
//! - **What a game is**: an app in a Flatpak sandbox whose installed entry has the category `Game`
//!   (translate.rs), with its window in front and full screen, or a dialog of it over that. What a
//!   window says of itself counts for nothing. What a launcher starts runs in the launcher's
//!   sandbox, so for us it is the launcher.
//! - **The mode is on** when the service manager says that the unit is active. What a piece shows
//!   and what keeps the screen on (awake.rs) go by that alone.
//! - **It ends** as the game has been out of the front for `GLANCE`, since each end makes the service
//!   manager read its units again; and at once when the person turns it off, which holds for the
//!   app until it has quit. The desktop out of sight is no front, nor is a paused app's window. Nor
//!   is any window while no piece can show the mode and turn it off (`awake_is_told`).
//! - **A start that fails** is not tried again before the game has left the front that long.
//! - **If the compositor ends**, the unit ends with `graphical-session.target`.
//! - **The service manager** is spoken to on a thread of its own, since it may take its time, from
//!   the first game on. The newest wish counts. On each new connection, the units of other games are
//!   stopped first: a word that was lost leaves none behind.

use std::{
    collections::{HashMap, HashSet},
    future::poll_fn,
    task::Poll,
    thread,
    time::Duration,
};

use smithay::{
    desktop::Window,
    reexports::{
        calloop::{
            LoopHandle, RegistrationToken,
            channel::{Event, Sender, channel},
            timer::{TimeoutAction, Timer},
        },
        wayland_server::Resource,
    },
};
use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender, unbounded_channel};
use zbus::{
    Connection, MatchRule, MessageStream, Proxy,
    message::Type,
    zvariant::{OwnedObjectPath, OwnedValue},
};

use crate::{
    awake::{Word, app_of_unit, id_of},
    login::{in_time, next_of},
    state::{ClientState, Comp},
};

/// How long a game may be out of the front.
const GLANCE: Duration = Duration::from_secs(2);
/// The pause before the service manager is asked again, twice as long each time, and the longest.
const PAUSE: Duration = Duration::from_secs(1);
const PAUSE_MAX: Duration = Duration::from_secs(60);
/// The longest name of a unit.
const NAME_MAX: usize = 255;

const BUS: &str = "org.freedesktop.DBus";
const PROPERTIES: &str = "org.freedesktop.DBus.Properties";
const SYSTEMD: &str = "org.freedesktop.systemd1";
const PATH: &str = "/org/freedesktop/systemd1";
const MANAGER: &str = "org.freedesktop.systemd1.Manager";
const UNIT: &str = "org.freedesktop.systemd1.Unit";

/// A game that runs.
#[derive(Clone, Debug, PartialEq)]
pub struct Played {
    /// Its app's.
    id: String,
    /// The unit it runs in.
    unit: String,
}

#[derive(Default)]
pub struct Game {
    /// To the thread, once there was a game.
    wishes: Option<UnboundedSender<Option<Played>>>,
    /// The game that is to have the mode.
    wanted: Option<Played>,
    /// It is out of the front, and until when it may be.
    leaves: Option<RegistrationToken>,
    /// The game that has it, by the service manager's word.
    on: Option<Played>,
    /// The app that had it last, until it has quit.
    last: Option<String>,
    /// The apps that the person turned it off for, until they have quit.
    stops: HashSet<String>,
}

impl Game {
    /// Whether a game is in front, which has the mode or is to have it.
    pub fn is_in_front(&self) -> bool {
        self.wanted.is_some()
    }

    /// The app that has the mode now.
    pub fn on(&self) -> Option<&str> {
        self.on.as_ref().map(|game| game.id.as_str())
    }

    /// For a piece's state line. None: no game that had it runs.
    pub fn told(&self) -> Option<serde_json::Value> {
        let id = self.last.as_ref()?;
        Some(serde_json::json!({"id": id, "on": self.on() == Some(id.as_str()), "stopped": self.stops.contains(id)}))
    }
}

/// `{"game":"stop","id":"…"}`, `{"game":"allow","id":"…"}`: what a piece says back on its feed (feed.rs).
#[derive(Debug, PartialEq, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Say {
    game: Word,
    id: String,
}

/// The unit that the app `id` runs in, by the one that its connection came from. An X11 app's comes
/// from its X server, whose unit has the rest of the app's name in its own (os/docs/x11-apps.md, "The
/// contract"). None: it is not that app's.
fn unit_of_app(unit: &str, id: &str) -> Option<String> {
    let server = unit.strip_prefix("rouge-x11@").and_then(|name| name.strip_suffix(".service"));
    let unit = server.map_or_else(|| unit.to_string(), |name| format!("app-flatpak-{name}.scope"));
    (app_of_unit(&unit).as_deref() == Some(id)).then_some(unit)
}

/// The unit that is the mode for the app's unit `unit`, the name written as `systemd-escape` does.
fn service_of(unit: &str) -> String {
    let mut name = String::from("rouge-game@");
    for (i, b) in unit.bytes().enumerate() {
        match b {
            b'/' => name.push('-'),
            b if b.is_ascii_alphanumeric() || matches!(b, b':' | b'_') || b == b'.' && i > 0 => name.push(b.into()),
            b => name.push_str(&format!("\\x{b:02x}")),
        }
    }
    name + ".service"
}

impl Comp {
    /// The game in front, if a piece can show that it has the mode, and the person has not turned
    /// it off for that app.
    fn game_in_front(&self) -> Option<Played> {
        if !self.is_desktop_seen() || !self.awake_is_told() {
            return None;
        }
        let mut full = self.screens.ids().filter_map(|screen| self.front_fullscreen(screen));
        full.find_map(|w| self.game_of(&w)).filter(|game| !self.game.stops.contains(&game.id))
    }

    fn game_of(&self, w: &Window) -> Option<Played> {
        let client = w.toplevel()?.wl_surface().client()?;
        let data = client.get_data::<ClientState>()?;
        if crate::paused::is_paused(w.toplevel()?.wl_surface()) || !self.translate.is_game(data.app.as_deref()?) {
            return None;
        }
        let id = id_of(data)?;
        let unit = unit_of_app(data.unit.as_deref()?, id).filter(|unit| service_of(unit).len() <= NAME_MAX)?;
        Some(Played { id: id.into(), unit })
    }

    /// Whether a game is in front, looked at again: where `keep_awake_look` is.
    pub fn game_look(&mut self) {
        let now = self.game_in_front();
        if now == self.game.wanted {
            // (Back in time.)
            if let Some(timer) = self.game.leaves.take() {
                self.handle.remove(timer);
            }
        } else if now.is_some() || self.game.wanted.as_ref().is_some_and(|game| self.game.stops.contains(&game.id)) {
            self.game_wish(now);
        } else if self.game.leaves.is_none() {
            let timer = self.handle.insert_source(Timer::from_duration(GLANCE), |_, _, state| {
                state.game.leaves = None;
                if state.game_in_front() != state.game.wanted {
                    state.game_wish(None);
                }
                TimeoutAction::Drop
            });
            match timer {
                Ok(timer) => self.game.leaves = Some(timer),
                // Nothing would end it.
                Err(_) => self.game_wish(None),
            }
        }
    }

    /// The game that is to have the mode from now on.
    fn game_wish(&mut self, game: Option<Played>) {
        if let Some(timer) = self.game.leaves.take() {
            self.handle.remove(timer);
        }
        self.game.wanted = game.clone();
        if self.game.wishes.is_none() {
            match start(&self.handle) {
                Ok(wishes) => self.game.wishes = Some(wishes),
                Err(e) => return tracing::warn!("no game gets more of the computer: {e}"),
            }
        }
        // (The thread is there as long as this end of it.)
        let _ = self.game.wishes.as_ref().map(|wishes| wishes.send(game));
    }

    /// The service manager's word: which game has the mode.
    fn game_told(&mut self, on: Option<Played>) {
        tracing::info!("game mode is {}", if on.is_some() { "on" } else { "off" });
        self.game.on = on;
        // (The app may have quit meanwhile.)
        if let Some(id) = self.game.on().map(str::to_string)
            && !self.connected(|i| i == id).is_empty()
        {
            self.game.last = Some(id);
        }
        self.keep_awake_look();
        self.feed_awake();
    }

    /// The person turned the mode off for an app, on the piece that shows it, or on again. One that
    /// has not had it is not turned off: that would hold for its next start.
    pub fn game_said(&mut self, said: Say) {
        match said.game {
            Word::Stop if self.game.last.as_ref() == Some(&said.id) => _ = self.game.stops.insert(said.id),
            Word::Stop => {}
            Word::Allow => _ = self.game.stops.remove(&said.id),
        }
        self.keep_awake_look();
        self.feed_awake();
    }

    /// Programs went (`clients_left`): an app whose last connection has gone has quit.
    pub fn game_left(&mut self) {
        let (last, stops) = (&self.game.last, &self.game.stops);
        if last.is_none() && stops.is_empty() {
            return;
        }
        let connected = self.connected(|id| last.as_deref() == Some(id) || stops.contains(id));
        self.game.last.take_if(|id| !connected.contains(&*id));
        self.game.stops.retain(|id| connected.contains(id));
        self.feed_awake();
    }
}

/// What the thread knows, whichever connection it is on.
#[derive(Default)]
struct Known {
    wish: Option<Played>,
    /// As the compositor was told it last.
    on: Option<Played>,
}

impl Known {
    fn tells(&mut self, tell: &Sender<Option<Played>>, on: Option<Played>) {
        if on != self.on {
            self.on = on.clone();
            // (Nobody to tell is seen at the next wish.)
            let _ = tell.send(on);
        }
    }
}

/// What is sent to it is the game that is to have the mode.
fn start(handle: &LoopHandle<'static, Comp>) -> Result<UnboundedSender<Option<Played>>, String> {
    let (tell, told) = channel();
    let heard = move |event, _: &mut (), state: &mut Comp| {
        if let Event::Msg(on) = event {
            state.game_told(on);
        }
    };
    handle.insert_source(told, heard).map_err(|e| e.to_string())?;
    let runtime = tokio::runtime::Builder::new_current_thread().enable_all().build().map_err(|e| e.to_string())?;
    let (wish, mut wishes) = unbounded_channel();
    let follows = move || {
        let (mut known, mut pause, mut is_said) = (Known::default(), PAUSE, false);
        runtime.block_on(async {
            loop {
                let over = follow(&tell, &mut wishes, &mut known, &mut pause).await;
                // Nobody says any more that it is on.
                known.tells(&tell, None);
                let Err(e) = over else { return };
                if !std::mem::replace(&mut is_said, true) {
                    tracing::warn!("the service manager is not there for game mode, and is asked again: {e}");
                }
                match tokio::time::timeout(pause, wishes.recv()).await {
                    Ok(Some(wish)) => known.wish = wish,
                    Ok(None) => return,
                    Err(_) => {}
                }
                pause = (pause * 2).min(PAUSE_MAX);
            }
        });
    };
    thread::Builder::new().name("game".into()).spawn(follows).map(|_| wish).map_err(|e| e.to_string())
}

/// On one connection. Ok: the compositor is gone.
async fn follow(tell: &Sender<Option<Played>>, wishes: &mut UnboundedReceiver<Option<Played>>, known: &mut Known, pause: &mut Duration) -> zbus::Result<()> {
    let (bus, mut owners) = in_time(async {
        let bus = Connection::session().await?;
        let rule = MatchRule::builder().msg_type(Type::Signal).sender(BUS)?.interface(BUS)?.member("NameOwnerChanged")?;
        let owners = MessageStream::for_match_rule(rule.arg(0, SYSTEMD)?.build(), &bus, None).await?;
        zbus::Result::Ok((bus, owners))
    })
    .await??;
    let manager = Proxy::new(&bus, SYSTEMD, PATH, MANAGER).await?;
    in_time(async {
        // Without it no change of a unit is told.
        manager.call::<_, _, ()>("Subscribe", &()).await?;
        for name in running(&manager).await? {
            if known.wish.as_ref().is_none_or(|game| service_of(&game.unit) != name) {
                stop(&manager, &name).await?;
            }
        }
        zbus::Result::Ok(())
    })
    .await??;
    let mut heard = None;
    let mut asked: Option<Played> = None;
    *pause = PAUSE;
    loop {
        while let Ok(wish) = wishes.try_recv() {
            known.wish = wish;
        }
        if known.wish != asked {
            // The new one first: then the base never gives back what it takes again at once.
            heard = match &known.wish {
                Some(game) => in_time(begin(&manager, game)).await??,
                None => None,
            };
            if let Some(before) = asked {
                in_time(stop(&manager, &service_of(&before.unit))).await??;
            }
            asked = known.wish.clone();
            // (It may run already.)
            let is_on = match &heard {
                Some((path, _)) => in_time(is_active(&bus, path)).await??,
                None => false,
            };
            known.tells(tell, asked.clone().filter(|_| is_on));
        }
        let next = poll_fn(|cx| {
            if let Poll::Ready(wish) = wishes.poll_recv(cx) {
                return Poll::Ready(Ok(Next::Wish(wish)));
            }
            if let Some((_, changes)) = &mut heard
                && let Poll::Ready(change) = next_of(changes, cx)
            {
                return Poll::Ready(change.map(Next::Changed));
            }
            next_of(&mut owners, cx).map(|owner| owner.map(|_| Next::Another))
        });
        match next.await? {
            Next::Wish(None) => return Ok(()),
            Next::Wish(Some(wish)) => known.wish = wish,
            Next::Changed(change) => {
                let (_, changed, _): (String, HashMap<String, OwnedValue>, Vec<String>) = change.body().deserialize()?;
                match changed.get("ActiveState").and_then(|state| <&str>::try_from(state).ok()) {
                    // (One on its way says nothing: its answer to `is_active` may be newer.)
                    None | Some("activating" | "reloading") => {}
                    Some("active") => known.tells(tell, asked.clone()),
                    Some(state) => {
                        if state == "failed" && known.on.is_none() {
                            tracing::warn!("a game does not get more of the computer: its unit did not start");
                        }
                        known.tells(tell, None);
                    }
                }
            }
            // What it knew of us went with it.
            Next::Another => return Err(zbus::Error::Failure("the service manager started again".into())),
        }
    }
}

/// What there is to do next, on the thread.
enum Next {
    /// None: the compositor is gone.
    Wish(Option<Option<Played>>),
    /// Of the unit that is the mode.
    Changed(zbus::Message),
    /// Another service manager has the name, or none.
    Another,
}

/// The names of the games' units that run.
async fn running(manager: &Proxy<'_>) -> zbus::Result<Vec<String>> {
    type Row = (String, String, String, String, String, String, OwnedObjectPath, u32, String, OwnedObjectPath);
    let states = ["active", "activating", "reloading"];
    let rows: Vec<Row> = manager.call("ListUnitsByPatterns", &(&states[..], &["rouge-game@*.service"][..])).await?;
    Ok(rows.into_iter().map(|row| row.0).collect())
}

/// Starts the mode for `game`: the unit's path, and its changes from before the start on. None: it
/// was refused, which the log says.
async fn begin(manager: &Proxy<'_>, game: &Played) -> zbus::Result<Option<(OwnedObjectPath, MessageStream)>> {
    let name = service_of(&game.unit);
    let path: OwnedObjectPath = manager.call("LoadUnit", &(&name,)).await?;
    let rule = MatchRule::builder().msg_type(Type::Signal).sender(SYSTEMD)?.path(path.as_ref())?.interface(PROPERTIES)?.member("PropertiesChanged")?;
    let changes = MessageStream::for_match_rule(rule.arg(0, UNIT)?.build().to_owned(), manager.connection(), None).await?;
    match manager.call::<_, _, OwnedObjectPath>("StartUnit", &(&name, "replace")).await {
        Ok(_) => Ok(Some((path, changes))),
        Err(zbus::Error::MethodError(why, ..)) => {
            tracing::warn!("a game does not get more of the computer: the service manager says {why}");
            Ok(None)
        }
        Err(e) => Err(e),
    }
}

/// Stops the unit `name`. One that has gone is stopped.
async fn stop(manager: &Proxy<'_>, name: &str) -> zbus::Result<()> {
    match manager.call::<_, _, OwnedObjectPath>("StopUnit", &(name, "replace")).await {
        Ok(_) | Err(zbus::Error::MethodError(..)) => Ok(()),
        Err(e) => Err(e),
    }
}

async fn is_active(bus: &Connection, path: &OwnedObjectPath) -> zbus::Result<bool> {
    let said = bus.call_method(Some(SYSTEMD), path, Some(PROPERTIES), "Get", &(UNIT, "ActiveState")).await;
    match said {
        Ok(said) => Ok(String::try_from(said.body().deserialize::<OwnedValue>()?)? == "active"),
        // (Forgotten already: it did not start.)
        Err(zbus::Error::MethodError(..)) => Ok(false),
        Err(e) => Err(e),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_apps_unit_is_the_one_with_its_id() {
        let game = "org.example.Game";
        for (unit, want) in [
            ("app-flatpak-org.example.Game-7.scope", Some("app-flatpak-org.example.Game-7.scope")),
            ("rouge-x11@org.example.Game-7.service", Some("app-flatpak-org.example.Game-7.scope")),
            ("app-flatpak-org.example.Other-7.scope", None),
            ("rouge-x11@org.example.Other-7.service", None),
            ("rouge-x11@org.example.Game-7.socket", None),
            ("vte-spawn-7.scope", None),
        ] {
            assert_eq!(unit_of_app(unit, game).as_deref(), want, "{unit}");
        }
        assert_eq!(unit_of_app(r"rouge-x11@org.example.A\x2dGame-7.service", "org.example.A-Game").as_deref(), Some(r"app-flatpak-org.example.A\x2dGame-7.scope"));
    }

    /// As `systemd-escape --template=rouge-game@.service` prints them.
    #[test]
    fn a_name_is_written_as_the_service_manager_does() {
        for (unit, want) in [
            ("app-flatpak-org.example.Game-7.scope", r"rouge-game@app\x2dflatpak\x2dorg.example.Game\x2d7.scope.service"),
            (r"app-flatpak-org.example.A\x2dGame-7.scope", r"rouge-game@app\x2dflatpak\x2dorg.example.A\x5cx2dGame\x2d7.scope.service"),
            (".a:b_c@1/2", r"rouge-game@\x2ea:b_c\x401-2.service"),
        ] {
            assert_eq!(service_of(unit), want, "{unit}");
        }
    }

    #[test]
    fn a_piece_says_which_app() {
        let say = |line: &str| serde_json::from_str::<Say>(line).ok();
        assert_eq!(say(r#"{"game":"stop","id":"org.example.Game"}"#), Some(Say { game: Word::Stop, id: "org.example.Game".into() }));
        assert_eq!(say(r#"{"game":"allow","id":"a"}"#).map(|s| s.game), Some(Word::Allow));
        assert!(say(r#"{"game":"stop"}"#).is_none() && say(r#"{"game":"on","id":"a"}"#).is_none());
    }
}
