// SPDX-License-Identifier: GPL-3.0-only
//! The one thread that joins and leaves networks and says how things are.
//!
//! At every change it reads the whole state again (manager.rs), carries on
//! with what somebody asked for, writes the file, and only then answers.
//!
//! A network is tried in memory and saved once it is joined, so a join that
//! fails leaves nothing. A new password for a saved one is tried in a second
//! profile under the same identifier, which then takes the first one's place.
//! So what an earlier process left behind explains itself: see `tidy`.

use std::collections::{BTreeSet, HashMap, HashSet, VecDeque};
use std::io;
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::sync::mpsc::SyncSender;
use std::time::Duration;

use tokio::io::unix::AsyncFd;
use tokio::sync::watch;
use tokio::task::JoinHandle;
use tokio::time::Instant;

use crate::cable::Wired;
use crate::file::{Count, StateFile, since_start};
use crate::hub::{Hub, Order};
use crate::manager::{self, Fault, Heard, Lock, Manager, New, Picture, Point, Profile, Radio, Step};
use crate::networkd;
use crate::messages::{Cable, End, HeldBy, Internet, Joined, Joining, May, Name, NotJoined, Refused, Reply, Saved, SavedBy, Secret, Security, Seen, State, Unavailable, Wifi, Wish};
use crate::online::{self, Found};
use crate::people::{Account, People};
use crate::screen::{Changes, Who};

/// So long after the start the file waits for the cables.
const CABLES_TIME: Duration = Duration::from_secs(if cfg!(test) { 2 } else { 5 });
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
/// So often is a network given an address, while it is as it was.
const GIVEN_MAX: u8 = 3;
/// Until it is asked once more who has come to the screen, or Wi-Fi is set for
/// them, where that failed; and from one look to the next at who is there, where
/// nobody says that it is somebody else.
const PERSON_AGAIN: Duration = Duration::from_secs(if cfg!(test) { 1 } else { 10 });
/// From one change of the addresses that is said to the next: a network that
/// keeps changing them does not keep everybody who watches the file busy.
const ADDRESSES_EVERY: Duration = Duration::from_secs(1);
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
    /// Whose it is once it is saved for the first time; None: not known, or it
    /// is saved already.
    by: Option<Account>,
    /// Something was ended for it: another join, or what could not be saved.
    has_ended: bool,
    until: Instant,
    /// The computer went to sleep while it was under way.
    is_slept_on: bool,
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

/// What was taken, until the computer has done it.
struct Wait {
    tell: SyncSender<Reply>,
    until: Instant,
    what: What,
}

enum What {
    Left(String),
    Switched(bool),
    Changed { network: String, join_by_itself: Option<bool> },
    /// With the profiles it had.
    Forgotten { network: String, profiles: Vec<String> },
}

/// A saved network, as the list has it.
#[derive(PartialEq)]
struct Listed {
    /// Another one with each new password.
    profile: Profile,
    /// The count at the last change of that.
    revision: u64,
    wrong_password: bool,
    by: Option<Account>,
}

/// CheckInternet, for all who ask while it is under way.
struct Check {
    tells: Vec<SyncSender<Reply>>,
    /// None: not yet, it is too soon after the last one.
    asking: Option<Asking>,
}

struct Asking {
    /// Of these joins, and of no others. Empty: it says nothing any more.
    joins: Vec<String>,
    task: JoinHandle<Option<Found>>,
    /// It is over; inside, None: with no answer.
    end: Option<Option<Found>>,
}

/// What was found. It goes for good once the computer is joined to anything
/// else, or to anything less.
struct Checked {
    joins: Vec<String>,
    found: Found,
    /// In seconds since the computer's start.
    at: u64,
    /// No check has begun after it.
    is_last: bool,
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
    GiveAddress,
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
    wired: Option<watch::Receiver<Option<Wired>>>,
    /// Until then no file is written while the cables are not known.
    cables_until: Option<Instant>,
    people: People,
    /// Who is at the screen, once Wi-Fi is as they left it.
    person: Option<u32>,
    /// What somebody chose while it could not be told which account they are:
    /// kept as soon as it can.
    said: Option<(u32, bool)>,
    /// Who was there at the last look. Where Wi-Fi could not be set for them: not
    /// tried again before this, and said in the log.
    seen_person: Option<u32>,
    person_again: Option<Instant>,
    is_person_told: bool,
    count: Count,
    /// None: not known.
    now: Option<Picture>,
    must_read: bool,
    read_again: Option<Instant>,
    /// Told once the file says it.
    told: Vec<(SyncSender<Reply>, Reply)>,
    /// Told then what the file says of the internet.
    told_internet: Vec<SyncSender<Reply>>,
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
    /// How often a network was given an address, by its uuid, and how it was
    /// then. One that does not keep it would be written to for ever: each write
    /// is heard as a change.
    given: HashMap<String, (u8, Profile)>,
    /// What was tried for a join that was given up, by its uuid. It can be
    /// joined all the same, and is never saved: only taken away.
    given_up: HashSet<String>,
    bars: HashMap<(Vec<u8>, Security), u8>,
    joined_bars: Option<(String, u8)>,
    /// The addresses that the file says, of which join and since when; and when
    /// the ones it has not said yet are due.
    addresses: Option<(String, Vec<String>, Instant)>,
    addresses_due: Option<Instant>,
    saved: Vec<Listed>,
    /// What the callers' side was told last.
    hindered: Option<Unavailable>,
}

pub async fn run(hub: &Hub, file: StateFile, people: People) -> io::Result<()> {
    // Connected here: the library would start a thread for it.
    let stream = tokio::net::UnixStream::connect(SOCKET).await?;
    let bus = zbus::connection::Builder::unix_stream(stream).build().await.map_err(|_| io::Error::other("the bus does not take the service"))?;
    // The wired cards are networkd's on this computer: looked after beside
    // what NetworkManager does.
    let wired = Path::new(networkd::WORD).exists().then(|| {
        let (said, wired) = watch::channel(None);
        tokio::spawn(networkd::run(bus.clone(), SOCKET, said));
        wired
    });
    let changes = Changes::new();
    if changes.is_none() {
        rouge_peer::log!("rouge-network: not told when another person comes to the screen: looked at every {} s", PERSON_AGAIN.as_secs());
    }
    serve(hub, file, people, bus, Path::new(AREA), Path::new(online::SOCKET), changes, wired).await
}

/// `wired`: where the cables are networkd's, what its watch says of them.
#[allow(clippy::too_many_arguments)]
pub async fn serve(
    hub: &Hub,
    file: StateFile,
    people: People,
    bus: zbus::Connection,
    area: &Path,
    online: &Path,
    changes: Option<AsyncFd<Changes>>,
    wired: Option<watch::Receiver<Option<Wired>>>,
) -> io::Result<()> {
    let (manager, mut heard) = Manager::new(bus).await.map_err(|e| io::Error::other(format!("the bus: {e}")))?;
    let mut me = Network {
        hub,
        manager,
        file,
        area,
        online: online.into(),
        cables_until: wired.as_ref().map(|_| Instant::now() + CABLES_TIME),
        wired,
        people,
        person: None,
        said: None,
        seen_person: None,
        person_again: None,
        is_person_told: false,
        count: Count::new(),
        now: None,
        must_read: true,
        read_again: None,
        told: Vec::new(),
        told_internet: Vec::new(),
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
        given: HashMap::new(),
        given_up: HashSet::new(),
        bars: HashMap::new(),
        joined_bars: None,
        addresses: None,
        addresses_due: None,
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
            // How things are is read before anything is said of it.
            () = check_ends(&mut me.check) => me.must_read = true,
            () = cables_change(&mut me.wired) => me.must_read = true,
            // Looked at in each turn.
            () = screen_changes(changes.as_ref()) => {}
            () = tokio::time::sleep_until(wake.unwrap_or_else(Instant::now)), if wake.is_some() => {}
        }
    }
}

/// Until the cables come to something else; for ever where nobody says it.
async fn cables_change(wired: &mut Option<watch::Receiver<Option<Wired>>>) {
    if let Some(wired) = wired
        && wired.changed().await.is_ok()
    {
        return;
    }
    std::future::pending().await
}

/// Until the check under way is over; for ever when there is none.
async fn check_ends(check: &mut Option<Check>) {
    match check {
        Some(Check { asking: Some(Asking { task, end: end @ None, .. }), .. }) => *end = Some(task.await.ok().flatten()),
        _ => std::future::pending().await,
    }
}

/// Until the login service has written something; for a while where that is not
/// told.
async fn screen_changes(changes: Option<&AsyncFd<Changes>>) {
    if let Some(changes) = changes
        && let Ok(mut ready) = changes.readable().await
    {
        changes.get_ref().flush();
        return ready.clear_ready();
    }
    tokio::time::sleep(PERSON_AGAIN).await;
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

impl Listed {
    /// Whose it is, for this caller; None: no person's account.
    fn saved_by(&self, caller: Option<&Account>) -> SavedBy {
        match &self.by {
            None => SavedBy::Unknown,
            by if by.as_ref() == caller => SavedBy::Me,
            Some(_) => SavedBy::Another,
        }
    }

    fn told(&self, caller: Option<&Account>, by_administrator: bool) -> Saved {
        let saved_by = self.saved_by(caller);
        let may = [
            (May::Change, true),
            (May::Forget, by_administrator || saved_by == SavedBy::Me),
            (May::Password, self.profile.security == Security::Password),
        ];
        Saved {
            network: self.profile.network.clone(),
            revision: self.revision,
            name: Name::new(&self.profile.name),
            security: self.profile.security,
            join_by_itself: self.profile.joins_by_itself,
            wrong_password: self.wrong_password,
            // Not a word of root's.
            address: self.profile.address.clone().filter(|a| a.contains(':')),
            saved_by,
            may: may.into_iter().filter_map(|(word, may)| may.then_some(word)).collect(),
        }
    }
}

impl Check {
    /// Who asked. What is under way is ended.
    fn give_up(self) -> Vec<SyncSender<Reply>> {
        if let Some(asking) = self.asking {
            asking.task.abort();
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
            Heard::Sleeps(is_going) => {
                // Before the sleep and after it.
                self.forget_check();
                if is_going && let Some(join) = &mut self.join {
                    join.is_slept_on = true;
                    // It may have come to its end already.
                    self.must_read = true;
                }
            }
            Heard::Near => self.must_read |= self.is_looking(),
            Heard::Strength { point, strength } => {
                let points = self.now.iter_mut().flat_map(|n| &mut n.points);
                points.filter(|p| p.path == point).for_each(|p| p.strength = strength);
            }
            Heard::Profile(path) => {
                self.manager.forget(&path);
                // One that was refused since somebody else was faster.
                self.asked.remove(&(Act::GiveAddress, path));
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
            Ok(mut now) => {
                self.wire(&mut now);
                self.checked.take_if(|c| c.joins != now.joins());
                self.now = Some(now);
                self.note();
            }
            Err(e) => self.lose(&e),
        }
    }

    /// Puts what the cables are in the place of what NetworkManager says of
    /// them, which holds none then.
    fn wire(&mut self, now: &mut Picture) {
        let Some(wired) = &mut self.wired else { return };
        let wired = wired.borrow_and_update().clone().unwrap_or_default();
        // Whether a cable's traffic costs, nobody says yet.
        if wired.cable == Cable::Joined {
            now.metered = None;
        }
        (now.cable, now.cable_joins) = (Some(wired.cable), wired.joins);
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
            // Before anything is said of them, however the turn began.
            if self.wired.as_ref().is_some_and(|w| w.has_changed().unwrap_or(false)) {
                self.must_read = true;
            }
            if self.must_read {
                self.read().await;
            }
            self.tidy().await;
            self.follow_person().await;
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
        let of_check = self.check.take().map(Check::give_up).unwrap_or_default();
        let waits = self.waits.drain(..).map(|w| w.tell).chain(of_check).chain(self.told_internet.drain(..));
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
        let next = self.count.now() + 1;
        let networks: BTreeSet<_> = now.profiles.iter().filter(|p| p.is_saved).map(|p| &p.network).collect();
        self.wrong.retain(|w| networks.contains(w));
        let saved = networks.iter().filter_map(|network| now.saved(|p| p.network == **network));
        let list = |p: &Profile| Listed {
            revision: self.saved.iter().find(|l| l.profile == *p).map_or(next, |l| l.revision),
            wrong_password: self.wrong.contains(&p.network),
            by: self.people.saved_by(&p.network).cloned(),
            profile: p.clone(),
        };
        let saved: Vec<_> = saved.map(list).collect();
        if saved != self.saved {
            self.saved = saved;
            self.count.next();
        }
    }

    /// Puts in order what a join leaves, of this process or of one before it:
    /// one that is joined is saved, one that is not is taken away, and so is one
    /// that was given up. Of two that are saved for one network the one that is
    /// joined stays, or else the one with the newer password. And one that root
    /// saved without a hardware address of its own gets one.
    async fn tidy(&mut self) {
        let Some(now) = &self.now else { return };
        self.asked.retain(|(_, path), until| Instant::now() < *until && now.profiles.iter().any(|p| p.path == *path));
        self.given_up.retain(|uuid| now.profiles.iter().any(|p| p.uuid == *uuid));
        self.given.retain(|uuid, _| now.profiles.iter().any(|p| p.uuid == *uuid));
        let joined = now.radio.as_ref().and_then(|r| r.joined.as_ref());
        let ours = self.join.as_ref().and_then(Join::profile);
        let is_joined = |p: &Profile| joined.is_some_and(|j| j.profile == p.path && j.step == Step::Joined);
        let wants_address = |p: &Profile| p.address.is_none() && self.times_given(p) < GIVEN_MAX;
        let act = |p: &Profile| {
            if p.is_saved {
                let stays = now.saved(|q| q.network == p.network).filter(|q| is_joined(q) || q.turn > p.turn);
                let is_over = stays.is_some_and(|q| q.is_ours && q.path != p.path);
                if is_over { Some(Act::Delete) } else { wants_address(p).then_some(Act::GiveAddress) }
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
        let is_new = |(act, p): &(Act, &Profile)| !self.asked.contains_key(&(*act, p.path.clone()));
        let to_do: Vec<_> = others.filter_map(|p| Some((act(p)?, p))).filter(is_new).map(|(act, p)| (act, p.clone())).collect();
        for (act, profile) in to_do {
            match act {
                Act::Save => drop(self.save(&profile.path).await),
                Act::Delete => drop(self.delete(&profile.path).await),
                Act::GiveAddress => self.give_address(&profile).await,
            }
        }
    }

    /// None, once somebody has changed it.
    fn times_given(&self, profile: &Profile) -> u8 {
        self.given.get(&profile.uuid).filter(|(_, was)| was == profile).map_or(0, |(times, _)| *times)
    }

    async fn give_address(&mut self, profile: &Profile) {
        self.given.insert(profile.uuid.clone(), (self.times_given(profile) + 1, profile.clone()));
        let given = self.manager.set_address(profile, &manager::new_address()).await;
        self.note_asked(Act::GiveAddress, &profile.path, &given);
        if let Err(e) = given {
            rouge_peer::log!("rouge-network: a network has no address of its own yet: {e}");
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

    // ---- Whose Wi-Fi ----

    /// Another person has come to the screen: Wi-Fi as they left it. The same
    /// one again, nobody, the sign-in screen, or somebody who cannot be told:
    /// it stays as it is.
    async fn follow_person(&mut self) {
        let person = self.hub.person();
        if self.person != person {
            self.person = None;
        }
        if self.seen_person != person {
            (self.seen_person, self.person_again, self.is_person_told) = (person, None, false);
        }
        let (Some(number), None, Some(now)) = (person, self.person, &self.now) else { return };
        let is_on = now.is_on;
        if self.person_again.is_some_and(|at| Instant::now() < at) {
            return;
        }
        self.person_again = None;
        match self.arrive(number, is_on).await {
            Ok(()) => self.person = Some(number),
            Err(why) => {
                // Once for each time that somebody comes.
                if !std::mem::replace(&mut self.is_person_told, true) {
                    rouge_peer::log!("rouge-network: Wi-Fi is not set for user {number}: {why}");
                }
                self.person_again = Some(Instant::now() + PERSON_AGAIN);
            }
        }
    }

    async fn arrive(&mut self, number: u32, is_on: bool) -> Result<(), String> {
        let account = self.people.account(number).map_err(|e| e.to_string())?;
        let said = self.said.filter(|(n, _)| *n == number).map(|(_, is_on)| is_on);
        if said.is_none() && self.people.is_last(&account) {
            return Ok(());
        }
        let wants_on = said.unwrap_or_else(|| self.people.is_on(&account));
        if wants_on != is_on {
            // Where nobody says whether it was done, whoever comes next finds it
            // set for them too.
            self.people.nobody();
            self.switch(wants_on).await.map_err(|e| e.to_string())?;
        }
        self.said.take_if(|(n, _)| *n == number);
        self.people.set(account, wants_on);
        self.people.drop_gone();
        // Whose the networks are.
        self.must_read = true;
        Ok(())
    }

    /// Off ends the join under way.
    async fn switch(&mut self, is_on: bool) -> Result<(), Fault> {
        self.must_read = true;
        self.manager.switch(is_on).await?;
        if !is_on {
            self.drop_join(NotJoined::Interrupted).await;
        }
        Ok(())
    }

    /// The account of the person who calls, also where somebody else has come to
    /// the screen since. None: root, the setup, or it cannot be told.
    fn account_of(&self, who: Who) -> Option<Account> {
        let number = who.person()?;
        let account = self.people.account(number);
        account.inspect_err(|e| rouge_peer::log!("rouge-network: which account user {number} is cannot be told: {e}")).ok()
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
        // And by the switch as the one at the screen left it, who may have come
        // just now.
        self.follow_person().await;
        if self.must_read {
            self.read().await;
        }
        // None: its caller has left meanwhile.
        let Some(Order { who, wish, asked, tell, .. }) = self.hub.take() else { return };
        if !self.hub.may(who) {
            return self.tell(tell, Reply::End(End::Refused(Refused::NotAllowed)));
        }
        let saved = match self.judge(who, &wish) {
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
        self.begin(who, wish, saved, until, tell).await;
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
    fn judge(&self, who: Who, wish: &Wish) -> Result<Option<Profile>, End> {
        let hindrance = match (wish, self.hindrance()) {
            // By cable too, and with Wi-Fi off.
            (Wish::CheckInternet | Wish::ListSaved { .. } | Wish::Change { .. } | Wish::Forget { .. }, hindrance) => {
                hindrance.filter(|why| *why == Unavailable::NotRunning)
            }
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
            Wish::Leave | Wish::SetWifi(_) | Wish::CheckInternet | Wish::ListSaved { .. } => return Ok(None),
            Wish::Change { network, revision, .. } | Wish::Forget { network, revision, .. } => {
                let is_it = |l: &&Listed| l.profile.network == *network && l.revision == *revision;
                let listed = self.saved.iter().find(is_it).ok_or(End::Refused(Refused::Changed))?;
                let is_barred = matches!(wish, Wish::Forget { by_administrator: false, .. }) && listed.saved_by(self.account_of(who).as_ref()) != SavedBy::Me;
                return if is_barred { Err(End::Refused(Refused::NotAdministrator)) } else { Ok(None) };
            }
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

    async fn begin(&mut self, who: Who, wish: Wish, saved: Option<Profile>, until: Instant, tell: SyncSender<Reply>) {
        match wish {
            Wish::Join { name, is_open, password } => {
                let security = if is_open { Security::Open } else { Security::Password };
                let by = if saved.is_none() { self.account_of(who) } else { None };
                self.begin_join((tell, until), true, (name, security), password, saved, by).await;
            }
            Wish::JoinSaved { password, .. } => {
                let Some(saved) = saved else { return self.tell(tell, Reply::End(End::Refused(Refused::Changed))) };
                self.begin_join((tell, until), false, (saved.name.clone(), saved.security), password, Some(saved), None).await;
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
                let before = self.now.clone();
                match self.switch(is_on).await {
                    Ok(()) => {
                        // Root and the setup have no choice of their own.
                        if let Some(account) = self.account_of(who) {
                            self.people.set(account, is_on);
                        } else if let Some(number) = who.person() {
                            (self.said, self.person) = (Some((number, is_on)), None);
                            self.person_again = Some(Instant::now() + PERSON_AGAIN);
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
            Wish::ListSaved { by_administrator } => {
                self.people.drop_gone();
                self.note();
                let caller = self.account_of(who);
                // Root can save more than are kept from here.
                let networks = self.saved.iter().take(SAVED_MAX).map(|l| l.told(caller.as_ref(), by_administrator)).collect();
                self.tell(tell, Reply::Saved { networks, revision: self.count.now() });
            }
            Wish::Change { network, join_by_itself, .. } => {
                let before = self.now.clone();
                // One that is being tried with a new password too: it takes the
                // saved one's place.
                let others = self.profiles_of(&network).into_iter().filter(|p| join_by_itself.is_some_and(|on| on != p.joins_by_itself));
                for profile in others {
                    self.must_read = true;
                    if let Err(e) = self.manager.set_joins_by_itself(&profile, join_by_itself == Some(true)).await {
                        let end = self.not_done(&e, before.as_ref()).await;
                        return self.tell(tell, end);
                    }
                }
                self.waits.push(Wait { tell, until, what: What::Changed { network, join_by_itself } });
            }
            Wish::Forget { network, .. } => {
                // First, so that it is not saved once more.
                let has_ended = self.join.as_ref().is_some_and(|j| j.saved.as_ref().is_some_and(|s| s.network == network));
                if has_ended {
                    self.drop_join(NotJoined::Replaced).await;
                    self.read().await;
                }
                self.must_read = true;
                let Some(before) = self.now.clone() else { return self.tell(tell, Reply::End(End::NotKnown)) };
                let profiles: Vec<_> = self.profiles_of(&network).into_iter().map(|p| p.path).collect();
                for profile in &profiles {
                    if let Err(e) = self.delete(profile).await {
                        let end = self.not_done(&e, (!has_ended).then_some(&before)).await;
                        return self.tell(tell, end);
                    }
                }
                self.waits.push(Wait { tell, until, what: What::Forgotten { network, profiles } });
            }
        }
    }

    /// The saved one, and what is tried or left beside it.
    fn profiles_of(&self, network: &str) -> Vec<Profile> {
        self.now.iter().flat_map(|n| &n.profiles).filter(|p| p.network == network).cloned().collect()
    }

    // ---- Whether the internet is there ----

    /// What was found is no longer said, nor what is being asked: the network
    /// may have changed its mind meanwhile.
    fn forget_check(&mut self) {
        self.checked = None;
        if let Some(asking) = self.check.as_mut().and_then(|c| c.asking.as_mut()) {
            asking.joins.clear();
        }
    }

    fn is_too_soon(&self) -> bool {
        self.check_began.is_some_and(|began| Instant::now() < began + CHECK_AGAIN)
    }

    fn begin_check(&mut self, tell: SyncSender<Reply>) {
        // One of a join that is over is no longer under way.
        self.follow_check();
        if let Some(check) = &mut self.check {
            check.tells.push(tell);
        } else if self.is_too_soon() && self.checked.as_ref().is_some_and(|c| c.is_last) {
            self.told_internet.push(tell);
        } else {
            self.check = Some(Check { tells: vec![tell], asking: None });
        }
    }

    fn follow_check(&mut self) {
        let is_too_soon = self.is_too_soon();
        // Its end counts only with a look at how things are after it.
        let Some(joins) = self.now.as_ref().filter(|_| !self.must_read).map(Picture::joins) else { return };
        let Some(check) = &mut self.check else { return };
        let mut is_answered = true;
        match &mut check.asking {
            // On nothing there is nobody to ask.
            _ if joins.is_empty() => {}
            None if is_too_soon => return,
            None => {
                self.check_began = Some(Instant::now());
                self.checked.iter_mut().for_each(|c| c.is_last = false);
                let online = self.online.clone();
                // By itself, so that nothing else waits for it.
                let task = tokio::spawn(async move { online::ask(&online).await });
                check.asking = Some(Asking { joins, task, end: None });
                return;
            }
            // It says nothing of these.
            Some(asking) if asking.joins != joins => {}
            Some(Asking { end: None, .. }) => return,
            Some(Asking { end: Some(Some(found)), .. }) => {
                self.checked = Some(Checked { joins, found: found.clone(), at: since_start().as_secs(), is_last: true });
            }
            // The file goes on saying what was found before.
            Some(Asking { end: Some(None), .. }) => is_answered = false,
        }
        let tells = self.check.take().map(Check::give_up).unwrap_or_default();
        if is_answered {
            self.told_internet.extend(tells);
        } else {
            tells.into_iter().for_each(|tell| self.tell(tell, Reply::End(End::Unavailable(Unavailable::Failed))));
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

    async fn begin_join(&mut self, (tell, until): (SyncSender<Reply>, Instant), is_by_name: bool, which: (Vec<u8>, Security), password: Option<Secret>, saved: Option<Profile>, by: Option<Account>) {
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
        self.join = Some(Join { tell, is_by_name, name, security, password, has_password, saved, by, has_ended, until, is_slept_on: false, at });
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
        let Some(saved) = saved.filter(|p| !left.was_off || (p.joins_by_itself && !is_elsewhere)) else {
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
        let (is_late, is_slept_on) = (Instant::now() >= join.until, join.is_slept_on);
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
                            Err(Fault::Refused(_)) => false,
                            // The profile says so, whatever the answer was, and
                            // also where that is lost.
                            Ok(()) | Err(Fault::Unknown(_)) => {
                                self.read().await;
                                let Some(profile) = self.profile(&profile) else { return Some(Reply::End(End::NotKnown)) };
                                profile.is_saved
                            }
                        };
                        let network = self.profile(&profile).map(|p| p.network.clone());
                        Some(join.joined(network.filter(|_| is_saved || join.saved.is_some()), is_saved))
                    }
                    // Whatever NetworkManager makes of the sleep: one that hears
                    // of it just as a join begins goes on with the join.
                    _ if is_slept_on => {
                        // A saved one that joins by itself is left to that:
                        // ending it would keep NetworkManager from doing so.
                        if profile.is_none() && join.saved.as_ref().is_some_and(|s| s.joins_by_itself) {
                            not_joined(NotJoined::Interrupted)
                        } else {
                            Some(self.take_back(join, NotJoined::Interrupted).await)
                        }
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
                if is_slept_on {
                    return not_joined(NotJoined::Interrupted);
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
        let is_over = match answer {
            Ok(()) => true,
            Err(Fault::Unknown(_)) => false,
            // A no: it was over already, or it goes on.
            Err(Fault::Refused(_)) => {
                self.read().await;
                self.now.as_ref().is_some_and(|now| now.radio.as_ref().is_none_or(|r| r.step(joined).is_none()))
            }
        };
        if is_over { end } else { Reply::End(End::NotKnown) }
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
                let address = saved.as_ref().and_then(|s| s.address.clone()).unwrap_or_else(manager::new_address);
                // Before there is anything that can be saved, by a service that
                // starts anew too: a network is never nobody's in between.
                if let Some(by) = join.by.take() {
                    let is_there = |n: &str| self.now.iter().flat_map(|now| &now.profiles).any(|p| p.network == n);
                    self.people.save(made.clone(), by, is_there);
                }
                let new = New { network, name: &join.name, is_hidden, lock, like: saved.as_ref(), address: &address, turn };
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
            (What::Changed { network, join_by_itself }, _) => match self.saved.iter().find(|l| l.profile.network == *network) {
                // Also of one that is tried with a new password, and takes the
                // saved one's place.
                Some(l) => {
                    let mut all = now.profiles.iter().filter(|p| p.network == *network);
                    all.all(|p| join_by_itself.is_none_or(|on| on == p.joins_by_itself)).then_some(Reply::Changed { revision: l.revision })
                }
                // Forgotten meanwhile.
                None => Some(Reply::End(End::NotKnown)),
            },
            (What::Forgotten { network, profiles }, radio) => {
                let is_joined = radio.iter().flat_map(|r| &r.joins).any(|j| profiles.contains(&j.profile));
                (!is_joined && now.profiles.iter().all(|p| p.network != *network)).then_some(Reply::Done)
            }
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
        let all = join.chain(until.map(Some)).chain([look, self.read_again, self.person_again, self.must_read.then(Instant::now)]);
        // Never at once: whatever is late is tried a little later again.
        all.chain([self.cables_until, self.addresses_due]).flatten().min().map(|at| at.max(Instant::now() + Duration::from_millis(20)))
    }

    // ---- What is said ----

    /// The file, then the list, then the answers.
    fn say(&mut self) -> io::Result<()> {
        let hindrance = self.hindrance();
        if hindrance != self.hindered {
            self.hindered = hindrance;
            self.hub.hinder(hindrance);
        }
        // No file before the cables are known, for a while: it carries the
        // Wi-Fi too, which a networkd that never answers must not take away.
        if let Some(until) = self.cables_until {
            let is_known = self.wired.as_ref().is_some_and(|w| w.borrow().is_some());
            if is_known || until <= Instant::now() {
                self.cables_until = None;
                if !is_known {
                    rouge_peer::log!("rouge-network: networkd has not said how the cables are: said as none until it does");
                }
            }
        }
        let state = if self.cables_until.is_none() { self.state() } else { None };
        let internet = state.as_ref().map(|s| s.internet);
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
        if let Some(internet) = internet.filter(|_| !is_old) {
            self.told_internet.drain(..).for_each(|tell| drop(tell.try_send(Reply::Internet(internet))));
        }
        Ok(())
    }

    fn state(&mut self) -> Option<State> {
        let now = self.now.as_ref()?;
        let on = now.radio.as_ref().and_then(|r| r.joined.as_ref());
        let is_on = now.is_on && !now.is_held_off;
        let profile = on.and_then(|j| now.profiles.iter().find(|p| p.path == j.profile)).filter(|_| is_on);
        let mut joined = None;
        let said = self.addresses.take();
        self.addresses_due = None;
        if let (Some((on, profile)), Some(radio)) = (now.on(), &now.radio) {
            let point = now.points.iter().find(|p| radio.point.as_ref() == Some(&p.path));
            let before = self.joined_bars.take().filter(|(path, _)| *path == on.path).map(|(_, bars)| bars);
            // Between two base stations it is on none for a moment.
            let bars = point.map_or(before.unwrap_or(1), |p| bars(p.strength, before));
            self.joined_bars = Some((on.path.clone(), bars));
            let (addresses, since) = match said.filter(|(path, ..)| *path == on.path) {
                Some((_, was, since)) if was == radio.addresses => (was, since),
                Some((_, was, since)) if since.elapsed() < ADDRESSES_EVERY => {
                    self.addresses_due = Some(since + ADDRESSES_EVERY);
                    (was, since)
                }
                _ => (radio.addresses.clone(), Instant::now()),
            };
            self.addresses = Some((on.path.clone(), addresses.clone(), since));
            joined = Some(Joined { name: Name::new(&profile.name), security: profile.security, bars, network: self.saved_network(profile), addresses });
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
        let is_joined = !now.joins().is_empty();
        Some(State {
            version: 1,
            kept: self.is_kept(),
            saved: self.count.now(),
            internet: match &self.checked {
                _ if !is_joined => Internet::Offline,
                Some(checked) => checked.found.internet,
                None => Internet::Unknown,
            },
            internet_checked: self.checked.as_ref().map(|c| c.at),
            sign_in_open: self.checked.as_ref().and_then(|c| c.found.open.clone()),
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
