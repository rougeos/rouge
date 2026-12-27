// SPDX-License-Identifier: MIT
//! The one thread that joins and leaves networks and says how things are.
//!
//! At every change it reads the whole state again (manager.rs), carries on
//! with what somebody asked for, writes the file, and only then answers.
//!
//! A network is tried in memory and saved once it is joined, so a join that
//! fails leaves nothing. A new password for a saved one is tried in a second
//! profile under the same identifier, which then takes the first one's place.
//! So what an earlier process left behind explains itself: see `tidy`.

use std::collections::{HashMap, HashSet, VecDeque};
use std::io;
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::sync::mpsc::SyncSender;
use std::time::Duration;

use tokio::task::JoinHandle;
use tokio::time::Instant;

use crate::file::{Count, StateFile, since_start};
use crate::hub::{Hub, Order};
use crate::manager::{self, Fault, Heard, Lock, Manager, New, Picture, Point, Profile, Radio, Step};
use crate::messages::{Cable, End, HeldBy, Internet, Joined, Joining, Name, NotJoined, Refused, Reply, Secret, Security, Seen, State, Unavailable, Wifi, Wish};
use crate::online::{self, Found};

const SOCKET: &str = "/run/dbus/system_bus_socket";
/// The protected store. Mounted: what is saved is there at the next start.
const AREA: &str = "/var/lib/rouge/area";
/// Of everything somebody asks for, from when it was asked, inside what the
/// interface promises: 75 s and 15 s. The rest is for the last answers.
const JOIN: Duration = Duration::from_secs(if cfg!(test) { 6 } else { 65 });
const OTHER: Duration = Duration::from_secs(if cfg!(test) { 3 } else { 10 });
/// A look around is over after this long, whatever is said. One takes 3 s, and
/// 10 s on a computer that is joined: the radio goes back to its own channel in
/// between.
const LOOK: Duration = Duration::from_secs(if cfg!(test) { 1 } else { 20 });
/// From the end of one to the next, while a list is open.
const LOOK_AGAIN: Duration = Duration::from_secs(10);
/// After something that was refused or not understood.
const TRY_AGAIN: Duration = Duration::from_secs(1);
/// What happens at once is several messages.
const GATHER: Duration = Duration::from_millis(30);
/// For a reason that is heard after the state was read. Longer in the tests,
/// which run on slow machines too.
const REASON: Duration = Duration::from_millis(if cfg!(test) { 3000 } else { 300 });
const TRIES: usize = 8;
/// Reads in a row, each because the one before led to a change.
const ROUNDS: usize = 8;
/// Until a profile is saved or taken away once more that is still as it was,
/// whatever the answer was; and where there was none.
const TIDY_AGAIN: Duration = Duration::from_secs(600);
const UNANSWERED_AGAIN: Duration = Duration::from_secs(if cfg!(test) { 1 } else { 10 });
const SAVED_MAX: usize = 300;
/// From the start of one check of the internet to the next, whoever asks. With
/// the check's own time (online.rs) that is less than its callers wait.
const CHECK_AGAIN: Duration = Duration::from_millis(if cfg!(test) { 1000 } else { 3000 });

/// A look around that was asked for: when the last one was, and the longest
/// that it is waited for.
type Looking = (i64, Instant);

struct Join {
    tell: SyncSender<Reply>,
    /// Asked for by its name: the reply names the network.
    is_by_name: bool,
    name: Vec<u8>,
    security: Security,
    /// Until it is tried: no longer in memory than that.
    password: Option<Secret>,
    /// One was sent.
    has_password: bool,
    /// The one that is saved already.
    saved: Option<Profile>,
    /// Something was ended for it: another join, or what could not be saved.
    has_ended: bool,
    until: Instant,
    at: At,
}

enum At {
    /// It is not near, or not known to be. First everything is looked for; then
    /// it is called by its name, as one needs that hides it.
    Seeking { is_called: bool, looking: Option<Looking>, again: Option<Instant> },
    /// `profile`: the one made for this, in memory. None: the saved one, as it
    /// is. `since`: in seconds since the computer's start. `gone`: it is over,
    /// and its reason is waited for until then.
    Trying { joined: String, profile: Option<String>, since: i64, gone: Option<Instant> },
}

/// Leave and SetWifi, until the computer has done it.
struct Wait {
    tell: SyncSender<Reply>,
    until: Instant,
    what: What,
}

enum What {
    Left(String),
    Switched(bool),
}

/// CheckInternet, for all who ask while it is under way.
struct Check {
    tells: Vec<SyncSender<Reply>>,
    /// Of these joins, and of no others. None: it says nothing any more.
    joins: Vec<String>,
    /// None: it is too soon after the last one.
    asking: Option<JoinHandle<Option<Found>>>,
    /// It is over; inside, None: with no answer.
    end: Option<Option<Found>>,
}

/// What the last one found, for as long as the computer is on the same joins.
struct Checked {
    joins: Vec<String>,
    found: Found,
    /// In seconds since the computer's start.
    at: u64,
}

#[derive(Default)]
struct Look {
    looking: Option<Looking>,
    again: Option<Instant>,
}

/// What is done to a profile.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Act {
    Save,
    Delete,
}

/// The network that was left. NetworkManager does not go back to it by itself,
/// not even once Wi-Fi was off and on; people expect that it does then.
struct Left {
    network: String,
    was_off: bool,
}

/// An attempt to join, anybody's, as it is heard: NetworkManager makes its own
/// too, and the reason of one that is over is not in its state.
struct Try {
    path: String,
    profile: String,
    device: String,
    /// It is over: the reason.
    end: Option<NotJoined>,
}

struct Network<'a> {
    hub: &'a Hub,
    manager: Manager,
    file: StateFile,
    area: &'a Path,
    /// Where rouge-online listens.
    online: PathBuf,
    count: Count,
    /// None: not known.
    now: Option<Picture>,
    must_read: bool,
    read_again: Option<Instant>,
    /// Told once the file says it.
    told: Vec<(SyncSender<Reply>, Reply)>,
    join: Option<Join>,
    waits: Vec<Wait>,
    check: Option<Check>,
    checked: Option<Checked>,
    /// When the last check began.
    check_began: Option<Instant>,
    look: Look,
    /// The last look around has ended, and the list does not say so yet.
    is_look_over: bool,
    away_from: Option<Left>,
    /// The last ones.
    tries: VecDeque<Try>,
    /// Why a device failed, until the attempt is over that this ends.
    fault: Option<(String, u32)>,
    /// Saved networks whose password did not work at the last try.
    wrong: HashSet<String>,
    /// What was asked for each profile, and until when `tidy` does not ask it
    /// again. One that could not be saved can still be taken away.
    asked: HashMap<(Act, String), Instant>,
    /// What was tried for a join that was given up, by its uuid. It can be
    /// joined all the same, and is never saved: only taken away.
    given_up: HashSet<String>,
    bars: HashMap<(Vec<u8>, Security), u8>,
    joined_bars: Option<(String, u8)>,
    saved: Vec<(String, Vec<u8>, Security)>,
    /// What the callers' side was told last.
    hindered: Option<Unavailable>,
}

pub async fn run(hub: &Hub, file: StateFile) -> io::Result<()> {
    // Connected here: the library would start a thread for it.
    let stream = tokio::net::UnixStream::connect(SOCKET).await?;
    let bus = zbus::connection::Builder::unix_stream(stream).build().await.map_err(|_| io::Error::other("the bus does not take the service"))?;
    serve(hub, file, bus, Path::new(AREA), Path::new(online::SOCKET)).await
}

pub async fn serve(hub: &Hub, file: StateFile, bus: zbus::Connection, area: &Path, online: &Path) -> io::Result<()> {
    let (manager, mut heard) = Manager::new(bus).await.map_err(|e| io::Error::other(format!("the bus: {e}")))?;
    let mut me = Network {
        hub,
        manager,
        file,
        area,
        online: online.into(),
        count: Count::new(),
        now: None,
        must_read: true,
        read_again: None,
        told: Vec::new(),
        join: None,
        waits: Vec::new(),
        check: None,
        checked: None,
        check_began: None,
        look: Look::default(),
        is_look_over: false,
        away_from: None,
        tries: VecDeque::new(),
        fault: None,
        wrong: HashSet::new(),
        asked: HashMap::new(),
        given_up: HashSet::new(),
        bars: HashMap::new(),
        joined_bars: None,
        saved: Vec::new(),
        hindered: Some(Unavailable::NotRunning),
    };
    loop {
        me.turn().await?;
        let wake = me.wake();
        tokio::select! {
            () = hub.is_wanted() => me.serve_one().await,
            what = heard.recv() => {
                let gone = || io::Error::other("the bus is gone");
                me.hear(what.ok_or_else(gone)?);
                let end = Instant::now() + GATHER;
                while let Ok(more) = tokio::time::timeout_at(end, heard.recv()).await {
                    me.hear(more.ok_or_else(gone)?);
                }
            }
            end = check_ends(&mut me.check) => me.end_check(end),
            () = tokio::time::sleep_until(wake.unwrap_or_else(Instant::now)), if wake.is_some() => {}
        }
    }
}

/// Until the check under way is over; for ever when there is none.
async fn check_ends(check: &mut Option<Check>) -> Option<Found> {
    match check {
        Some(Check { asking: Some(asking), end: None, .. }) => asking.await.ok().flatten(),
        _ => std::future::pending().await,
    }
}

/// Up at the step, down a little below it: a signal that moves about a step
/// does not change the bars all the time.
fn bars(strength: u8, before: Option<u8>) -> u8 {
    const STEPS: [u8; 2] = [40, 65];
    const LESS: u8 = 8;
    let of = |less: u8| 1 + STEPS.iter().filter(|s| strength >= **s - less).count() as u8;
    before.map_or(of(0), |before| before.clamp(of(0), of(LESS)))
}

/// What the reason of a join that ended says to a person. The numbers are of
/// NetworkManager's interface (NMDeviceStateReason); which one stands for what
/// was seen with virtual radios (os/tests/network-answers-guest.py).
fn why(reason: Option<u32>) -> NotJoined {
    match reason {
        Some(7) => NotJoined::WrongPassword,
        Some(53) => NotJoined::OutOfReach,
        Some(5 | 6 | 15..=17) => NotJoined::NoAddress,
        Some(37 | 38) => NotJoined::Interrupted,
        Some(39 | 60) => NotJoined::Replaced,
        _ => NotJoined::Refused,
    }
}

/// Whether a network is joined with WPA3 alone. Once so, never again with less.
fn is_strong_only<'a>(near: impl IntoIterator<Item = &'a Point>, saved: Option<&Profile>) -> bool {
    near.into_iter().all(|p| !p.is_weak_too) || saved.is_some_and(|s| s.is_strong_only)
}

impl Check {
    /// Who asked. What is under way is ended.
    fn give_up(self) -> Vec<SyncSender<Reply>> {
        if let Some(asking) = self.asking {
            asking.abort();
        }
        self.tells
    }
}

impl Join {
    fn is_it(&self, name: &[u8], security: Security) -> bool {
        self.name == name && self.security == security
    }

    fn profile(&self) -> Option<&str> {
        if let At::Trying { profile, .. } = &self.at { profile.as_deref() } else { None }
    }

    /// The reply when it is joined. `is_saved`: with the password that was sent.
    fn joined(&self, network: Option<String>, is_saved: bool) -> Reply {
        let password_saved = is_saved || !self.has_password;
        if self.is_by_name { Reply::Joined { network, password_saved } } else { Reply::JoinedSaved { password_saved } }
    }
}

impl Network<'_> {
    fn radio(&self) -> Option<&Radio> {
        self.now.as_ref()?.radio.as_ref()
    }

    /// The saved one with this name and this security.
    fn saved(&self, name: &[u8], security: Security) -> Option<&Profile> {
        self.now.as_ref()?.saved(|p| p.name == name && p.security == security)
    }

    /// The saved one that the interface calls so.
    fn saved_as(&self, network: &str) -> Option<&Profile> {
        self.now.as_ref()?.saved(|p| p.network == network)
    }

    /// The network that a profile is of, if that is saved.
    fn saved_network(&self, profile: &Profile) -> Option<String> {
        let is_saved = self.now.as_ref()?.profiles.iter().any(|p| p.is_saved && p.network == profile.network);
        is_saved.then(|| profile.network.clone())
    }

    fn profile(&self, path: &str) -> Option<&Profile> {
        self.now.as_ref()?.profiles.iter().find(|p| p.path == path)
    }

    /// Whether a list is open, or somebody or something waits for a network to
    /// be seen.
    fn is_looking(&self) -> bool {
        self.hub.is_looked_at() || self.away_from.as_ref().is_some_and(|l| l.was_off) || self.join.as_ref().is_some_and(|j| matches!(j.at, At::Seeking { .. }))
    }

    /// The looks around that are waited for: the join's, and the list's.
    fn looks(&self) -> impl Iterator<Item = Looking> {
        let of_join = self.join.as_ref().and_then(|j| if let At::Seeking { looking, .. } = j.at { looking } else { None });
        of_join.into_iter().chain(self.look.looking)
    }

    /// In the middle of a join nobody looks around: the radio has one channel at
    /// a time.
    fn is_trying(&self) -> bool {
        self.join.as_ref().is_some_and(|j| matches!(j.at, At::Trying { .. }))
    }

    fn hear(&mut self, what: Heard) {
        match what {
            Heard::Changed => self.must_read = true,
            // Before the sleep and after it, also where a join lasts through it.
            Heard::Slept => self.forget_check(),
            Heard::Near => self.must_read |= self.is_looking(),
            Heard::Strength { point, strength } => {
                let points = self.now.iter_mut().flat_map(|n| &mut n.points);
                points.filter(|p| p.path == point).for_each(|p| p.strength = strength);
            }
            Heard::Profile(path) => {
                self.manager.forget(&path);
                self.must_read = true;
            }
            Heard::Device { path, from, to, reason } => {
                self.must_read = true;
                // A new one (40), or from a join under way (40 to 90) to a
                // failure (120) or to nothing. A network that was joined and is
                // lost is no join.
                let is_joining = |state| (40..100).contains(&state);
                if is_joining(from) && !is_joining(to) && to != 100 {
                    self.fault = Some((path, reason));
                } else if is_joining(to) && !is_joining(from) {
                    self.fault = None;
                }
            }
            Heard::Begun { path, profile, device } => {
                self.must_read = true;
                self.tries.truncate(TRIES - 1);
                self.tries.push_front(Try { path, profile, device, end: None });
            }
            Heard::Ended(path) => {
                self.must_read = true;
                let Some(tried) = self.tries.iter_mut().find(|t| t.path == path) else { return };
                let end = why(self.fault.take_if(|(device, _)| *device == tried.device).map(|(_, reason)| reason));
                tried.end = Some(end);
                if end == NotJoined::WrongPassword {
                    let profiles = self.now.iter().flat_map(|n| &n.profiles);
                    self.wrong.extend(profiles.filter(|p| p.is_saved && p.path == tried.profile).map(|p| p.network.clone()));
                }
            }
        }
    }

    fn tell(&mut self, tell: SyncSender<Reply>, reply: Reply) {
        // What was not even begun is the caller's business alone.
        if let Reply::End(end @ (End::NotJoined(_) | End::NotKnown | End::Unavailable(Unavailable::Failed))) = &reply {
            rouge_peer::log!("rouge-network: ended: {end:?}");
        }
        self.told.push((tell, reply));
    }

    async fn read(&mut self) {
        self.must_read = false;
        match self.manager.read().await {
            Ok(now) => {
                self.now = Some(now);
                self.note();
            }
            Err(e) => self.lose(&e),
        }
    }

    /// Looks, acts, and says how things are.
    async fn turn(&mut self) -> io::Result<()> {
        #[cfg(test)]
        self.hub.turns.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        for _ in 0..ROUNDS {
            if self.read_again.take_if(|at| *at <= Instant::now()).is_some() {
                self.must_read = true;
            }
            // One whose end was not said may have found something all the same.
            if self.looks().any(|(_, until)| until <= Instant::now()) {
                self.must_read = true;
            }
            if self.manager.has_missed() {
                // Whose reason this is cannot be told any more, nor whether the
                // computer has slept.
                self.fault = None;
                self.forget_check();
                self.must_read = true;
            }
            if self.must_read {
                self.read().await;
            }
            self.tidy().await;
            self.follow_join().await;
            self.go_back().await;
            self.follow_waits();
            self.follow_check();
            self.look_around().await;
            if !self.must_read {
                break;
            }
        }
        self.say()
    }

    /// Not known how things are: nor how anything ends that is under way.
    fn lose(&mut self, why: &Fault) {
        if self.now.take().is_some() {
            rouge_peer::log!("rouge-network: not known how things are: {why}");
        }
        if self.manager.is_there() {
            self.read_again = Some(Instant::now() + TRY_AGAIN);
        }
        // Nor what the file was about to say.
        for (_, reply) in self.told.iter_mut().filter(|(_, r)| !matches!(r, Reply::End(_))) {
            *reply = Reply::End(End::NotKnown);
        }
        // What it was on may have the same names again later.
        self.forget_check();
        let of_check = self.check.take().map(|c| c.give_up()).unwrap_or_default();
        let waits = self.waits.drain(..).map(|w| w.tell).chain(of_check);
        let tells: Vec<_> = self.join.take().map(|j| j.tell).into_iter().chain(waits).collect();
        for tell in tells {
            self.tell(tell, Reply::End(End::NotKnown));
        }
        self.asked.clear();
        self.tries.clear();
        self.fault = None;
    }

    /// What has changed since the last look: a password that works again, the
    /// saved networks.
    fn note(&mut self) {
        let Some(now) = &self.now else { return };
        let joined = now.radio.as_ref().and_then(|r| r.joined.as_ref());
        if let Some(joined) = joined.filter(|j| j.step == Step::Joined)
            && let Some(profile) = now.profiles.iter().find(|p| p.path == joined.profile)
        {
            self.wrong.remove(&profile.network);
        }
        // One that had begun before anything was heard.
        if let Some(radio) = &now.radio {
            for j in radio.joins.iter().filter(|j| j.step == Step::Joining) {
                if self.tries.iter().all(|t| t.path != j.path) {
                    self.tries.truncate(TRIES - 1);
                    self.tries.push_front(Try { path: j.path.clone(), profile: j.profile.clone(), device: radio.path.clone(), end: None });
                }
            }
        }
        let mut saved: Vec<_> = now.profiles.iter().filter(|p| p.is_saved).map(|p| (p.network.clone(), p.name.clone(), p.security)).collect();
        saved.sort();
        saved.dedup();
        if saved != self.saved {
            self.wrong.retain(|w| saved.iter().any(|(network, ..)| network == w));
            self.saved = saved;
            self.count.next();
        }
    }

    /// Puts in order what a join leaves, of this process or of one before it:
    /// one that is joined is saved, one that is not is taken away, and so is one
    /// that was given up. Of two that are saved for one network the one that is
    /// joined stays, or else the one with the newer password.
    async fn tidy(&mut self) {
        let Some(now) = &self.now else { return };
        self.asked.retain(|(_, path), until| Instant::now() < *until && now.profiles.iter().any(|p| p.path == *path));
        self.given_up.retain(|uuid| now.profiles.iter().any(|p| p.uuid == *uuid));
        let joined = now.radio.as_ref().and_then(|r| r.joined.as_ref());
        let ours = self.join.as_ref().and_then(Join::profile);
        let is_joined = |p: &Profile| joined.is_some_and(|j| j.profile == p.path && j.step == Step::Joined);
        let act = |p: &Profile| {
            if p.is_saved {
                let stays = now.saved(|q| q.network == p.network).filter(|q| is_joined(q) || q.turn > p.turn);
                stays.is_some_and(|q| q.is_ours && q.path != p.path).then_some(Act::Delete)
            } else if self.given_up.contains(&p.uuid) {
                Some(Act::Delete)
            } else if !p.is_ours {
                // Root's own, by its own name.
                None
            } else if is_joined(p) {
                Some(Act::Save)
            } else {
                now.radio.as_ref().is_none_or(|r| r.joins.iter().all(|j| j.profile != p.path)).then_some(Act::Delete)
            }
        };
        let others = now.profiles.iter().filter(|p| ours != Some(&*p.path));
        let to_do: Vec<_> = others.filter_map(|p| Some((act(p)?, p.path.clone()))).filter(|what| !self.asked.contains_key(what)).collect();
        for (act, path) in to_do {
            match act {
                Act::Save => drop(self.save(&path).await),
                Act::Delete => drop(self.delete(&path).await),
            }
        }
    }

    async fn save(&mut self, profile: &str) -> Result<(), Fault> {
        let saved = self.manager.save(profile).await;
        self.note_asked(Act::Save, profile, &saved);
        if let Err(e) = &saved {
            rouge_peer::log!("rouge-network: joined, and not saved: {e}");
        }
        saved
    }

    async fn delete(&mut self, profile: &str) -> Result<(), Fault> {
        let deleted = self.manager.delete(profile).await;
        self.note_asked(Act::Delete, profile, &deleted);
        if let Err(e) = &deleted {
            rouge_peer::log!("rouge-network: not taken away: {e}");
        }
        deleted
    }

    fn note_asked(&mut self, act: Act, profile: &str, answer: &Result<(), Fault>) {
        self.must_read = true;
        let is_unanswered = matches!(answer, Err(Fault::Unknown(_)));
        let until = Instant::now() + if is_unanswered { UNANSWERED_AGAIN } else { TIDY_AGAIN };
        self.asked.insert((act, profile.into()), until);
        if is_unanswered {
            self.read_again = Some(self.read_again.map_or(until, |at| at.min(until)));
        }
    }

    /// Gives up the join under way.
    async fn drop_join(&mut self, why: NotJoined) {
        let Some(join) = self.join.take() else { return };
        let reply = self.take_back(&join, why).await;
        self.tell(join.tell, reply);
    }

    // ---- What is asked for ----

    /// The oldest thing that somebody asks for.
    async fn serve_one(&mut self) {
        if self.hub.is_opened() {
            self.look.again = None;
            self.must_read = true;
        }
        if !self.hub.has_orders() {
            return;
        }
        // Judged by how things are now: while nobody looks, what is near is not
        // read, and nothing is ended for an order that is then refused.
        self.read().await;
        // None: its caller has left meanwhile.
        let Some(Order { who, wish, asked, tell, .. }) = self.hub.take() else { return };
        if !self.hub.may(who) {
            return self.tell(tell, Reply::End(End::Refused(Refused::NotAllowed)));
        }
        let saved = match self.judge(&wish) {
            Ok(saved) => saved,
            Err(end) => return self.tell(tell, Reply::End(end)),
        };
        // From when it was asked. Past that before it has begun: nothing is
        // ended for it.
        let is_join = matches!(wish, Wish::Join { .. } | Wish::JoinSaved { .. });
        let until = Instant::from_std(asked) + if is_join { JOIN } else { OTHER };
        if until <= Instant::now() {
            let end = if is_join { End::NotJoined(NotJoined::TimedOut) } else { End::Unavailable(Unavailable::Failed) };
            return self.tell(tell, Reply::End(end));
        }
        self.begin(wish, saved, until, tell).await;
    }

    fn hindrance(&self) -> Option<Unavailable> {
        match &self.now {
            None => Some(Unavailable::NotRunning),
            Some(now) if now.radio.is_none() => Some(Unavailable::NoDevice),
            Some(now) if now.is_held_off => Some(Unavailable::HeldOff),
            Some(now) => (!now.is_on).then_some(Unavailable::Off),
        }
    }

    /// Why this cannot be done, where that is known before anything is changed;
    /// else the network that it is about, if that is a saved one.
    fn judge(&self, wish: &Wish) -> Result<Option<Profile>, End> {
        let hindrance = match (wish, self.hindrance()) {
            // By cable too.
            (Wish::CheckInternet, hindrance) => hindrance.filter(|why| *why == Unavailable::NotRunning),
            // On none it is no error.
            (Wish::Leave, Some(Unavailable::Off | Unavailable::HeldOff | Unavailable::NoDevice)) => None,
            (Wish::SetWifi(_), Some(Unavailable::Off)) | (Wish::SetWifi(false), Some(Unavailable::HeldOff)) => None,
            (_, hindrance) => hindrance,
        };
        if let Some(why) = hindrance {
            return Err(End::Unavailable(why));
        }
        const PASSWORD: End = End::Refused(Refused::Value("password"));
        let (name, security, password, saved) = match wish {
            Wish::Leave | Wish::SetWifi(_) | Wish::CheckInternet => return Ok(None),
            Wish::Join { name, is_open, password } => {
                let security = if *is_open { Security::Open } else { Security::Password };
                let saved = self.saved(name, security);
                if saved.is_none() && !is_open && password.is_none() {
                    return Err(PASSWORD);
                }
                if saved.is_none() && self.saved.len() >= SAVED_MAX {
                    return Err(End::Refused(Refused::Full));
                }
                (name, security, password, saved)
            }
            Wish::JoinSaved { network, password } => {
                let saved = self.saved_as(network).ok_or(End::Refused(Refused::Changed))?;
                match saved.security {
                    Security::Enterprise | Security::Other => return Err(End::Refused(Refused::Unsupported)),
                    Security::Open if password.is_some() => return Err(PASSWORD),
                    Security::Open | Security::Password => (&saved.name, saved.security, password, Some(saved)),
                }
            }
        };
        // One that is not near is judged when it is.
        let near: Vec<_> = self.now.iter().flat_map(|n| &n.points).filter(|p| p.name == *name && p.security == security).collect();
        let is_wrong = |p: &Secret| !near.is_empty() && !p.is_for_wpa2() && !is_strong_only(near.iter().copied(), saved);
        if password.as_ref().is_some_and(is_wrong) { Err(PASSWORD) } else { Ok(saved.cloned()) }
    }

    async fn begin(&mut self, wish: Wish, saved: Option<Profile>, until: Instant, tell: SyncSender<Reply>) {
        match wish {
            Wish::Join { name, is_open, password } => {
                let security = if is_open { Security::Open } else { Security::Password };
                self.begin_join(tell, until, true, (name, security), password, saved).await;
            }
            Wish::JoinSaved { password, .. } => {
                let Some(saved) = saved else { return self.tell(tell, Reply::End(End::Refused(Refused::Changed))) };
                self.begin_join(tell, until, false, (saved.name.clone(), saved.security), password, Some(saved)).await;
            }
            Wish::Leave => {
                let has_ended = self.join.is_some();
                if has_ended {
                    self.drop_join(NotJoined::Replaced).await;
                    self.read().await;
                }
                self.must_read = true;
                let Some(before) = self.now.clone() else { return self.tell(tell, Reply::End(End::NotKnown)) };
                let joined = before.radio.as_ref().and_then(|r| r.joined.as_ref()).filter(|j| j.step != Step::Ending);
                let Some(joined) = joined else { return self.tell(tell, Reply::Done) };
                let network = self.profile(&joined.profile).and_then(|p| self.saved_network(p));
                self.away_from = network.map(|network| Left { network, was_off: false });
                match self.manager.end(&joined.path).await {
                    Ok(()) => self.waits.push(Wait { tell, until, what: What::Left(joined.path.clone()) }),
                    Err(e) => {
                        let end = self.not_done(&e, (!has_ended).then_some(&before)).await;
                        self.tell(tell, end);
                    }
                }
            }
            Wish::SetWifi(is_on) => {
                self.must_read = true;
                let before = self.now.clone();
                match self.manager.switch(is_on).await {
                    Ok(()) => {
                        if !is_on {
                            self.drop_join(NotJoined::Interrupted).await;
                        }
                        self.waits.push(Wait { tell, until, what: What::Switched(is_on) });
                    }
                    Err(e) => {
                        let end = self.not_done(&e, before.as_ref()).await;
                        self.tell(tell, end);
                    }
                }
            }
            Wish::CheckInternet => self.begin_check(tell),
        }
    }

    // ---- Whether the internet is there ----

    /// What the computer is joined to, by cable and by Wi-Fi. Nothing: offline.
    fn joins(&self) -> Vec<String> {
        let Some(now) = &self.now else { return Vec::new() };
        let on = now.radio.as_ref().filter(|_| now.is_on && !now.is_held_off).and_then(|r| r.joined.as_ref());
        now.cable_joins.iter().cloned().chain(on.filter(|j| j.step == Step::Joined).map(|j| j.path.clone())).collect()
    }

    /// The last check, if it was of what the computer is on now.
    fn checked(&self) -> Option<&Checked> {
        self.checked.as_ref().filter(|c| !c.joins.is_empty() && c.joins == self.joins())
    }

    fn internet(&self) -> Internet {
        if self.joins().is_empty() { Internet::Offline } else { self.checked().map_or(Internet::Unknown, |c| c.found.internet()) }
    }

    /// What was found is no longer said, nor what is being asked: the network
    /// may have changed its mind meanwhile.
    fn forget_check(&mut self) {
        self.checked = None;
        if let Some(check) = &mut self.check {
            check.joins.clear();
        }
    }

    fn is_too_soon(&self) -> bool {
        self.check_began.is_some_and(|began| Instant::now() < began + CHECK_AGAIN)
    }

    fn begin_check(&mut self, tell: SyncSender<Reply>) {
        // One of a join that is over is no longer under way.
        self.follow_check();
        if let Some(check) = &mut self.check {
            return check.tells.push(tell);
        }
        let joins = self.joins();
        if joins.is_empty() || self.is_too_soon() && self.checked().is_some() {
            let internet = self.internet();
            return self.tell(tell, Reply::Internet(internet));
        }
        self.check = Some(Check { tells: vec![tell], joins, asking: None, end: None });
    }

    /// How things are is read before it is said of anything.
    fn end_check(&mut self, end: Option<Found>) {
        self.must_read = true;
        if let Some(check) = &mut self.check {
            check.end = Some(end);
        }
    }

    fn follow_check(&mut self) {
        let joins = self.joins();
        let is_too_soon = self.is_too_soon();
        // Its end counts only with a look at how things are after it.
        let Some(check) = self.check.as_mut().filter(|_| self.now.is_some() && !self.must_read) else { return };
        let reply = if check.joins.is_empty() || check.joins != joins {
            // It says nothing of these.
            None
        } else if let Some(end) = check.end.take() {
            match end {
                Some(found) => {
                    self.checked = Some(Checked { joins, found, at: since_start().as_secs() });
                    None
                }
                // The file goes on saying what was found before.
                None => Some(Reply::End(End::Unavailable(Unavailable::Failed))),
            }
        } else {
            if check.asking.is_none() && !is_too_soon {
                self.check_began = Some(Instant::now());
                let online = self.online.clone();
                // By itself, so that nothing else waits for it.
                check.asking = Some(tokio::spawn(async move { online::ask(&online).await }));
            }
            return;
        };
        let reply = reply.unwrap_or_else(|| Reply::Internet(self.internet()));
        for tell in self.check.take().map(Check::give_up).unwrap_or_default() {
            self.tell(tell, reply.clone());
        }
    }

    /// The end of a change that was not taken, or not answered. That nothing has
    /// changed is said only where a look after it shows so. `before`: how things
    /// were; None: something was ended for it already.
    async fn not_done(&mut self, e: &Fault, before: Option<&Picture>) -> Reply {
        rouge_peer::log!("rouge-network: {e}");
        if let (Fault::Refused(_), Some(before)) = (e, before) {
            self.read().await;
            if self.now.as_ref().is_some_and(|now| now.is_like(before)) {
                return Reply::End(End::Unavailable(Unavailable::Failed));
            }
        }
        Reply::End(End::NotKnown)
    }

    async fn begin_join(&mut self, tell: SyncSender<Reply>, until: Instant, is_by_name: bool, which: (Vec<u8>, Security), password: Option<Secret>, saved: Option<Profile>) {
        let mut has_ended = self.join.is_some();
        self.drop_join(NotJoined::Replaced).await;
        self.away_from = None;
        let (name, security) = which;
        // One that is only in memory since it could not be saved gives way.
        let is_kept_out = |p: &&Profile| !p.is_saved && self.asked.contains_key(&(Act::Save, p.path.clone()));
        let old: Vec<_> = self.now.iter().flat_map(|n| &n.profiles).filter(is_kept_out).filter(|p| p.name == name && p.security == security).map(|p| p.path.clone()).collect();
        for path in old {
            has_ended = true;
            let _ = self.delete(&path).await;
        }
        let at = At::Seeking { is_called: false, looking: None, again: None };
        let has_password = password.is_some();
        self.join = Some(Join { tell, is_by_name, name, security, password, has_password, saved, has_ended, until, at });
    }

    /// To the network that was left, once Wi-Fi was off and on. One try: from
    /// then on NetworkManager does it by itself.
    async fn go_back(&mut self) {
        let (Some(now), Some(left)) = (&self.now, &mut self.away_from) else { return };
        let Some(radio) = &now.radio else { return };
        if !now.is_on || now.is_held_off {
            left.was_off = true;
            return;
        }
        let saved = now.saved(|p| p.network == left.network);
        let is_elsewhere = radio.joined.as_ref().is_some_and(|j| j.step == Step::Joined);
        let Some(saved) = saved.filter(|_| !(left.was_off && is_elsewhere)) else {
            self.away_from = None;
            return;
        };
        let is_near = now.points.iter().any(|p| p.name == saved.name && p.security == saved.security);
        if left.was_off && radio.joins.is_empty() && self.join.is_none() && is_near {
            if let Err(e) = self.manager.try_saved(radio, &saved.path).await {
                rouge_peer::log!("rouge-network: not back to the network that was left: {e}");
            }
            self.away_from = None;
            self.must_read = true;
        }
    }

    async fn follow_join(&mut self) {
        let Some(mut join) = self.join.take() else { return };
        match self.step(&mut join).await {
            None => self.join = Some(join),
            Some(reply) => self.tell(join.tell, reply),
        }
    }

    /// One step of a join; its end, when it has come.
    async fn step(&mut self, join: &mut Join) -> Option<Reply> {
        let not_joined = |why| Some(Reply::End(End::NotJoined(why)));
        let now = self.now.as_ref()?;
        let (is_on, radio) = (now.is_on && !now.is_held_off, now.radio.clone());
        let is_late = Instant::now() >= join.until;
        let Some(radio) = radio.filter(|_| is_on) else {
            return Some(self.take_back(join, NotJoined::Interrupted).await);
        };
        match &mut join.at {
            At::Trying { joined, profile, since, gone } => {
                let profile = profile.clone();
                match radio.step(joined) {
                    Some(Step::Joined) => {
                        let Some(profile) = profile else {
                            return Some(join.joined(join.saved.as_ref().map(|s| s.network.clone()), true));
                        };
                        let is_saved = match self.save(&profile).await {
                            Ok(()) => true,
                            Err(Fault::Refused(_)) => false,
                            // The answer is lost, and it can be saved all the
                            // same: the profile says so.
                            Err(Fault::Unknown(_)) => {
                                self.read().await;
                                let Some(profile) = self.profile(&profile) else { return Some(Reply::End(End::NotKnown)) };
                                profile.is_saved
                            }
                        };
                        let network = self.profile(&profile).map(|p| p.network.clone());
                        Some(join.joined(network.filter(|_| is_saved || join.saved.is_some()), is_saved))
                    }
                    Some(Step::Joining) if !is_late => None,
                    Some(Step::Joining) => Some(self.take_back(join, NotJoined::TimedOut).await),
                    _ => {
                        let end = self.tries.iter().find(|t| t.path == *joined).and_then(|t| t.end);
                        if end.is_none() && Instant::now() < *gone.get_or_insert(Instant::now() + REASON) {
                            return None;
                        }
                        // One that lets nobody in ends as one that does not
                        // answer. Heard well since this began, it is the
                        // network that says no.
                        let since = *since;
                        let is_well_heard = now.points.iter().any(|p| join.is_it(&p.name, p.security) && p.seen >= since && bars(p.strength, None) > 1);
                        let end = match end {
                            Some(NotJoined::OutOfReach) if is_well_heard => NotJoined::Refused,
                            end => end.unwrap_or(NotJoined::Refused),
                        };
                        Some(self.take_back(join, end).await)
                    }
                }
            }
            At::Seeking { is_called, looking, again } => {
                // On it already.
                let on = radio.joined.as_ref().filter(|j| j.step == Step::Joined);
                if let (Some(on), Some(saved), false) = (on, &join.saved, join.has_password)
                    && on.profile == saved.path
                {
                    return Some(join.joined(Some(saved.network.clone()), true));
                }
                if is_late {
                    return not_joined(NotJoined::TimedOut);
                }
                let near: Vec<Point> = now.points.iter().filter(|p| p.name == join.name && p.security == join.security).cloned().collect();
                if !near.is_empty() {
                    let is_hidden = *is_called;
                    return self.try_it(join, &radio, &near, is_hidden).await;
                }
                if again.is_some_and(|at| Instant::now() < at) {
                    return None;
                }
                *again = None;
                if let Some((before, until)) = *looking {
                    if radio.looked == before && Instant::now() < until {
                        return None;
                    }
                    *looking = None;
                    if *is_called {
                        // There, and of a kind that nobody can type a password for.
                        let is_other = now.points.iter().any(|p| p.name == join.name && matches!(p.security, Security::Enterprise | Security::Other));
                        return if is_other { Some(Reply::End(End::Refused(Refused::Unsupported))) } else { not_joined(NotJoined::OutOfReach) };
                    }
                    *is_called = true;
                }
                match self.manager.look(&radio, is_called.then_some(&*join.name)).await {
                    Ok(()) => *looking = Some((radio.looked, Instant::now() + LOOK)),
                    // Another look is under way.
                    Err(Fault::Refused(_)) => *again = Some(Instant::now() + TRY_AGAIN),
                    Err(Fault::Unknown(_)) => return Some(Reply::End(End::NotKnown)),
                }
                None
            }
        }
    }

    /// Takes away what was made for a join that is over, and gives its end: `why`,
    /// or not known when there is no answer, since it can still be joined then.
    async fn take_back(&mut self, join: &Join, why: NotJoined) -> Reply {
        let end = Reply::End(End::NotJoined(why));
        let At::Trying { joined, profile, .. } = &join.at else { return end };
        self.must_read = true;
        let answer = if let Some(path) = profile {
            let uuid = self.profile(path).map(|p| p.uuid.clone());
            self.given_up.extend(uuid);
            self.delete(path).await
        } else {
            let ended = self.manager.end(joined).await;
            if let Err(e) = &ended {
                rouge_peer::log!("rouge-network: a join that was given up was not ended: {e}");
            }
            ended
        };
        if matches!(answer, Err(Fault::Unknown(_))) { Reply::End(End::NotKnown) } else { end }
    }

    async fn try_it(&mut self, join: &mut Join, radio: &Radio, near: &[Point], is_hidden: bool) -> Option<Reply> {
        let is_strong_only = is_strong_only(near, join.saved.as_ref());
        let since = since_start().as_secs() as i64;
        let tried = match (&join.password, &join.saved) {
            (None, Some(saved)) => self.manager.try_saved(radio, &saved.path).await.map(|joined| (None, joined)),
            (password, saved) => {
                let lock = match password {
                    // Shorter ones, and other characters, are for WPA3 alone.
                    Some(p) if !p.is_for_wpa2() && !is_strong_only => return Some(Reply::End(End::Refused(Refused::Value("password")))),
                    Some(p) => Lock::Password { text: p.text(), is_strong_only },
                    None => Lock::Open { is_encrypted: near.iter().any(|p| p.is_encrypted) },
                };
                let made = manager::new_network();
                let network = saved.as_ref().map_or(&*made, |s| &*s.network);
                // Above every one there is of this network.
                let turns = self.now.iter().flat_map(|n| &n.profiles).filter(|p| p.network == network).map(|p| p.turn);
                let turn = turns.max().map_or(0, |t| t.saturating_add(1));
                let new = New { network, name: &join.name, is_hidden, lock, like: saved.as_ref(), turn };
                self.manager.try_new(radio, &new).await.map(|(profile, joined)| (Some(profile), joined))
            }
        };
        join.password = None;
        self.must_read = true;
        match tried {
            Ok((profile, joined)) => {
                join.at = At::Trying { joined, profile, since, gone: None };
                None
            }
            Err(e) => {
                let before = self.now.clone().filter(|_| !join.has_ended);
                Some(self.not_done(&e, before.as_ref()).await)
            }
        }
    }

    fn follow_waits(&mut self) {
        let Some(now) = &self.now else { return };
        // As the file is about to say it.
        let end = |what: &What| match (what, &now.radio) {
            // Ended, and not only ending.
            (What::Left(path), radio) => radio.as_ref().is_none_or(|r| r.joins.iter().all(|j| j.path != *path)).then_some(Reply::Done),
            (What::Switched(_), None) => Some(Reply::End(End::Unavailable(Unavailable::NoDevice))),
            (What::Switched(true), _) if now.is_held_off => Some(Reply::End(End::Unavailable(Unavailable::HeldOff))),
            (What::Switched(on), _) => (now.is_on == *on).then_some(Reply::Done),
        };
        // Late: it was taken, and can still happen.
        let late = |w: &Wait| (w.until <= Instant::now()).then_some(Reply::End(End::NotKnown));
        let mut ends = Vec::new();
        for wait in std::mem::take(&mut self.waits) {
            match end(&wait.what).or_else(|| late(&wait)) {
                Some(reply) => ends.push((wait.tell, reply)),
                None => self.waits.push(wait),
            }
        }
        for (tell, reply) in ends {
            self.tell(tell, reply);
        }
    }

    /// While a list is open: one look around after the other.
    async fn look_around(&mut self) {
        let radio = self.radio().cloned().filter(|_| self.hub.is_looked_at());
        let point = self.radio().and_then(|r| r.point.clone());
        if self.now.is_some()
            && let Err(e) = self.manager.listen_to(self.hub.is_looked_at(), point.as_deref()).await
        {
            rouge_peer::log!("rouge-network: {e}");
        }
        let Some(radio) = radio else {
            self.look = Look::default();
            return;
        };
        if let Some((before, until)) = self.look.looking {
            if radio.looked == before && Instant::now() < until {
                return;
            }
            self.look.looking = None;
            self.look.again = self.look.again.or(Some(Instant::now() + LOOK_AGAIN));
            self.is_look_over = true;
        }
        if self.is_trying() || self.look.again.is_some_and(|at| Instant::now() < at) {
            return;
        }
        match self.manager.look(&radio, None).await {
            Ok(()) => {
                self.look = Look { looking: Some((radio.looked, Instant::now() + LOOK)), again: None };
                self.hub.look_begins();
            }
            Err(_) => self.look.again = Some(Instant::now() + TRY_AGAIN),
        }
    }

    /// When something has to be done, though nothing is heard.
    fn wake(&self) -> Option<Instant> {
        let join = self.join.iter().map(|j| match j.at {
            At::Seeking { again, .. } => Some(again.map_or(j.until, |at| at.min(j.until))),
            At::Trying { gone, .. } => Some(gone.unwrap_or(j.until)),
        });
        let look = self.look.again.filter(|_| self.hub.is_looked_at() && !self.is_trying() && self.radio().is_some());
        let check = self.check.iter().filter(|c| c.asking.is_none()).filter_map(|_| self.check_began).map(|began| began + CHECK_AGAIN);
        let until = self.waits.iter().map(|w| w.until).chain(self.looks().map(|(_, until)| until)).chain(check);
        let all = join.chain(until.map(Some)).chain([look, self.read_again, self.must_read.then(Instant::now)]);
        // Never at once: whatever is late is tried a little later again.
        all.flatten().min().map(|at| at.max(Instant::now() + Duration::from_millis(20)))
    }

    // ---- What is said ----

    /// The file, then the list, then the answers.
    fn say(&mut self) -> io::Result<()> {
        let hindrance = self.hindrance();
        if hindrance != self.hindered {
            self.hindered = hindrance;
            self.hub.hinder(hindrance);
        }
        let state = self.state();
        self.file.say(state)?;
        let is_look_over = std::mem::take(&mut self.is_look_over);
        if self.hub.is_looked_at() && self.now.is_some() {
            let near = self.near();
            self.hub.show(near, is_look_over);
        } else {
            self.bars.clear();
        }
        // Something has changed since the file was made: a success waits for the
        // next one.
        let is_old = self.must_read;
        for (tell, reply) in self.told.extract_if(.., |(_, r)| !is_old || matches!(r, Reply::End(_))) {
            let _ = tell.try_send(reply);
        }
        Ok(())
    }

    fn state(&mut self) -> Option<State> {
        let now = self.now.as_ref()?;
        let on = now.radio.as_ref().and_then(|r| r.joined.as_ref());
        let is_on = now.is_on && !now.is_held_off;
        let profile = on.and_then(|j| now.profiles.iter().find(|p| p.path == j.profile)).filter(|_| is_on);
        let mut joined = None;
        if let (Some(on), Some(profile), Some(radio)) = (on, profile, &now.radio)
            && on.step == Step::Joined
        {
            let point = now.points.iter().find(|p| radio.point.as_ref() == Some(&p.path));
            let before = self.joined_bars.take().filter(|(path, _)| *path == on.path).map(|(_, bars)| bars);
            // Between two base stations it is on none for a moment.
            let bars = point.map_or(before.unwrap_or(1), |p| bars(p.strength, before));
            self.joined_bars = Some((on.path.clone(), bars));
            joined = Some(Joined { name: Name::new(&profile.name), security: profile.security, bars, network: self.saved_network(profile) });
        }
        let joining = match (&self.join, on, profile) {
            (Some(join), ..) => Some(Joining {
                name: Name::new(&join.name),
                security: join.security,
                network: join.saved.as_ref().map(|s| s.network.clone()),
                asked: true,
            }),
            (None, Some(on), Some(profile)) if on.step == Step::Joining => {
                Some(Joining { name: Name::new(&profile.name), security: profile.security, network: self.saved_network(profile), asked: false })
            }
            _ => None,
        };
        let cable = now.cable.unwrap_or(Cable::None);
        let is_joined = cable == Cable::Joined || joined.is_some();
        let checked = self.checked().filter(|_| is_joined);
        Some(State {
            version: 1,
            kept: self.is_kept(),
            saved: self.count.now(),
            internet: if is_joined { checked.map_or(Internet::Unknown, |c| c.found.internet()) } else { Internet::Offline },
            internet_checked: checked.map(|c| c.at),
            sign_in_page: checked.and_then(|c| c.found.page().cloned()),
            metered: now.metered.filter(|_| is_joined),
            cable,
            wifi: now.radio.as_ref().map(|_| Wifi { on: is_on, held_off_by: now.is_held_off.then_some(HeldBy::Switch), joined, joining }),
        })
    }

    /// Whether the protected store is open, so that what is saved is there at
    /// the next start. What cannot be told is a no.
    fn is_kept(&self) -> bool {
        let device = |path: &Path| path.metadata().ok().map(|m| m.dev());
        self.area.parent().is_some_and(|above| device(self.area).is_some_and(|d| Some(d) != device(above)))
    }

    /// The networks near by, strongest first: by their bars, and with the same
    /// bars always in the same order, so that rows do not change places.
    fn near(&mut self) -> Vec<Seen> {
        let mut strengths: HashMap<(Vec<u8>, Security), u8> = HashMap::new();
        for p in self.now.iter().flat_map(|n| &n.points) {
            let strength = strengths.entry((p.name.clone(), p.security)).or_default();
            *strength = p.strength.max(*strength);
        }
        self.bars = strengths.into_iter().map(|(which, strength)| (which.clone(), bars(strength, self.bars.get(&which).copied()))).collect();
        let mut near: Vec<_> = self.bars.iter().collect();
        near.sort_by_key(|(which, bars)| (std::cmp::Reverse(**bars), (*which).clone()));
        near.into_iter()
            .map(|((name, security), bars)| {
                let network = self.saved(name, *security).map(|p| p.network.clone());
                Seen { name: Name::new(name), security: *security, bars: *bars, wrong_password: network.as_ref().map(|n| self.wrong.contains(n)), network }
            })
            .collect()
    }
}

#[cfg(test)]
mod tests;
