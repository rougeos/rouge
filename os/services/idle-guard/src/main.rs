// SPDX-License-Identifier: GPL-3.0-only
//! `rouge-idle-guard`: orders the idle sleep (spec 22 section 12, D166, D430).
//! logind's own idle action is off; where this program is not running, nobody
//! orders a sleep.
//!
//! 1. `/run/rouge/sleep/idle-after`: the desktop's wait, from the times and
//!    whether the computer is on battery. Written again at SIGHUP (a charger
//!    came or went) and when the times are set.
//! 2. A sleep, once for logind's `IdleActionSec` without a break the desktop
//!    has said that nobody is there, with somebody at a graphical session and
//!    nowhere else, and no inhibitor of idle or sleep held, weak ones counted.
//!    With a time of never, only where nobody has been there since the last
//!    wake. The record's word for it, `idle` or `nobody`, is in
//!    `/run/rouge/sleep/why`.
//!
//! Whatever cannot be read: no sleep, and another look later.
//!
//! It also answers who reads and sets the two times (com.rougeos.Sleep,
//! varlink.rs), on threads of their own that do nothing for 1 and 2.

mod battery;
mod choice;
mod rule;
mod varlink;

use std::collections::HashMap;
use std::os::fd::{AsRawFd, FromRawFd, OwnedFd};
use std::os::unix::net::UnixListener;
use std::path::Path;
use std::process::ExitCode;
use std::sync::Arc;
use std::time::Duration;

use futures_lite::{Stream, StreamExt};
use tokio::signal::unix::{SignalKind, signal};
use tokio::time::Instant;
use zbus::message::{Message, Type};
use zbus::zvariant::{OwnedObjectPath, OwnedValue};
use zbus::{Connection, MatchRule, MessageStream};

use rule::{Session, Times, Wake};
use varlink::Shared;

const LOGIN: &str = "org.freedesktop.login1";
const PATH: &str = "/org/freedesktop/login1";
const MANAGER: &str = "org.freedesktop.login1.Manager";
const SESSION: &str = "org.freedesktop.login1.Session";
const PROPERTIES: &str = "org.freedesktop.DBus.Properties";

/// The setting's folder, the image's own times, and the files in /run.
const SETTINGS: &str = "/var/lib/rouge/area/services/sleep";
const DEFAULTS: &str = "/usr/lib/rouge/idle-times.d";
const WAIT: &str = "/run/rouge/sleep/idle-after";
const WHY: &str = "/run/rouge/sleep/why";
/// The alarm's due time, in seconds of the boot clock, for the step of the
/// sleep that says whether the clock ended it (files/idle-guard/rouge-woke-by),
/// and that step's word.
const DUE: &str = "/run/rouge/sleep/alarm";
const WOKE_BY: &str = "/run/rouge/sleep/woke-by";
/// How many sleeps have succeeded: the record's sign of one that failed.
const SUCCESSES: &str = "/sys/power/suspend_stats/success";
/// SuspendWithFlags: a weak inhibitor holds against root too.
const CHECK_INHIBITORS: u64 = 1;
/// PowerOffWithFlags: no inhibitor's block holds; the delays are still waited for.
const SKIP_INHIBITORS: u64 = 16;
const SUPPLIES: &str = "/sys/class/power_supply";

/// Signals are gathered for this long from the first: a sign-in is several.
const GATHER: Duration = Duration::from_millis(250);
/// What logind does not answer in this time, as a sleep begins, is left.
const BEFORE_SLEEP: Duration = Duration::from_secs(1);
/// How long an ordered sleep may take to begin.
const BEGINS: Duration = Duration::from_secs(60);

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

/// Microseconds of the monotonic clock, logind's own; it stands still in sleep.
fn monotonic() -> u64 {
    let mut t = libc::timespec { tv_sec: 0, tv_nsec: 0 };
    // SAFETY: fills one timespec.
    unsafe { libc::clock_gettime(libc::CLOCK_MONOTONIC, &mut t) };
    t.tv_sec as u64 * 1_000_000 + t.tv_nsec as u64 / 1_000
}

async fn call<B>(bus: &Connection, path: &str, interface: &str, method: &str, body: &B) -> Result<Message>
where
    B: serde::Serialize + zbus::zvariant::DynamicType,
{
    let call = bus.call_method(Some(LOGIN), path, Some(interface), method, body);
    Ok(tokio::time::timeout(Duration::from_secs(20), call).await.map_err(|_| "logind does not answer")??)
}

struct Properties(HashMap<String, OwnedValue>);

impl Properties {
    async fn of(bus: &Connection, path: &str, interface: &str) -> Result<Properties> {
        Ok(Properties(call(bus, path, PROPERTIES, "GetAll", &interface).await?.body().deserialize()?))
    }

    fn take<T: TryFrom<OwnedValue>>(&mut self, name: &str) -> Result<T> {
        let value = self.0.remove(name).and_then(|v| T::try_from(v).ok());
        value.ok_or_else(|| format!("logind does not say {name}").into())
    }
}

/// One property of the manager, asked by itself and never with all the others:
/// to answer for all of them logind reads the EFI partition (the list of boot
/// entries) each time, which wakes /boot and holds logind while a disk is slow
/// (task T2027).
async fn manager<T: TryFrom<OwnedValue>>(bus: &Connection, name: &str) -> Result<T> {
    let value: OwnedValue = call(bus, PATH, PROPERTIES, "Get", &(MANAGER, name)).await?.body().deserialize()?;
    T::try_from(value).map_err(|_| format!("logind does not say {name}").into())
}

async fn sessions(bus: &Connection) -> Result<Vec<Session>> {
    type Listed = (String, u32, String, String, OwnedObjectPath);
    let listed: Vec<Listed> = call(bus, PATH, MANAGER, "ListSessions", &()).await?.body().deserialize()?;
    let mut sessions = Vec::new();
    for (.., path) in listed {
        let mut all = Properties::of(bus, path.as_str(), SESSION).await?;
        sessions.push(Session { class: all.take("Class")?, kind: all.take("Type")?, state: all.take("State")?, remote: all.take("Remote")?, idle: all.take("IdleHint")? });
    }
    Ok(sessions)
}

/// A new file renamed over the old one, only where it says something else: the
/// desktop starts its wait again at each change.
fn publish(path: &Path, line: &str) -> std::io::Result<()> {
    use std::os::unix::fs::PermissionsExt;
    if std::fs::read_to_string(path).is_ok_and(|now| now == line) {
        return Ok(());
    }
    let new = path.with_extension("new");
    std::fs::write(&new, line)?;
    std::fs::set_permissions(&new, std::fs::Permissions::from_mode(0o644))?;
    std::fs::rename(&new, path)
}

/// Says to systemd that we are ready.
fn ready() {
    use std::os::linux::net::SocketAddrExt;
    use std::os::unix::net::{SocketAddr, UnixDatagram};
    let Some(to) = std::env::var_os("NOTIFY_SOCKET") else {
        return;
    };
    let to = to.to_string_lossy().into_owned();
    let address = match to.strip_prefix('@') {
        Some(name) => SocketAddr::from_abstract_name(name),
        None => SocketAddr::from_pathname(&to),
    };
    let sent = address.and_then(|a| UnixDatagram::unbound()?.send_to_addr(b"READY=1", &a));
    if let Err(e) = sent {
        rouge_peer::log!("rouge-idle-guard: systemd is not told: {e}");
    }
}

fn successes() -> Option<u64> {
    std::fs::read_to_string(SUCCESSES).ok()?.trim().parse().ok()
}

/// Microseconds of the clock that counts sleep too.
fn boottime() -> u64 {
    let mut t = libc::timespec { tv_sec: 0, tv_nsec: 0 };
    // SAFETY: fills one timespec.
    unsafe { libc::clock_gettime(libc::CLOCK_BOOTTIME, &mut t) };
    t.tv_sec as u64 * 1_000_000 + t.tv_nsec as u64 / 1_000
}

/// The timer that wakes a sleeping computer (the kernel sets the hardware
/// clock's alarm for it as it goes to sleep). Needs CAP_WAKE_ALARM. There only
/// while on battery: closed, not disarmed, or the kernel still reports its
/// last time (fdinfo).
#[derive(Default)]
struct Alarm {
    timer: Option<OwnedFd>,
    failed: bool,
}

impl Alarm {
    /// At `due` on the boot clock.
    fn set(&mut self, due: u64) {
        if self.timer.is_none() {
            // SAFETY: a new descriptor, or -1.
            let fd = unsafe { libc::timerfd_create(libc::CLOCK_BOOTTIME_ALARM, libc::TFD_CLOEXEC | libc::TFD_NONBLOCK) };
            // SAFETY: the descriptor is new and ours.
            self.timer = (fd >= 0).then(|| unsafe { OwnedFd::from_raw_fd(fd) });
        }
        // SAFETY: zeros are a valid itimerspec.
        let mut spec: libc::itimerspec = unsafe { std::mem::zeroed() };
        spec.it_value.tv_sec = (due / 1_000_000) as libc::time_t;
        let set = self.timer.as_ref().is_some_and(|timer| {
            // SAFETY: a timer of ours and one itimerspec.
            unsafe { libc::timerfd_settime(timer.as_raw_fd(), libc::TFD_TIMER_ABSTIME, &spec, std::ptr::null_mut()) == 0 }
        });
        if set {
            if let Err(e) = publish(Path::new(DUE), &format!("{}\n", due / 1_000_000)) {
                rouge_peer::log!("rouge-idle-guard: the alarm's time is not said: {e}");
            }
        } else if !std::mem::replace(&mut self.failed, true) {
            rouge_peer::log!("rouge-idle-guard: a sleep is not woken for the battery: {}", std::io::Error::last_os_error());
        }
    }

    fn stop(&mut self) {
        self.timer = None;
        let _ = std::fs::remove_file(DUE);
    }
}

/// What the empty battery's rule keeps between two looks.
struct Battery {
    rule: battery::Rule,
    alarm: Alarm,
    /// The charge and the boot clock as the sleep under way began.
    before: Option<(f64, u64)>,
    /// The lid then.
    closed: bool,
    /// logind's delay of a sleep, held while awake: the lid is read and the
    /// alarm set before the computer goes down.
    delay: Option<zbus::zvariant::OwnedFd>,
    /// The word of a sleep has come and is not acted on yet.
    begins: bool,
    /// The sleep under way, or ordered, is ours after our own alarm.
    again: bool,
    /// Said once that a system's inhibitor is waited for.
    waits: bool,
}

/// Twice as long each time, from 5 s to five minutes.
fn backoff(tries: u32) -> u64 {
    (5u64 << tries.min(6)).min(300) * 1_000_000
}

/// What the guard remembers between two looks. Times are monotonic.
struct Guard {
    bus: Connection,
    shared: Arc<Shared>,
    /// Since when every look has found nothing against a sleep.
    quiet: Option<u64>,
    /// The last wake, while nobody has been there since.
    wake: Option<Wake>,
    /// When the sleep under way was heard of.
    preparing: Option<u64>,
    /// The sleeps that had succeeded at the last wake, or at the start.
    successes: Option<u64>,
    /// The desktop's line, and the time in force it was made from.
    wait_for: (String, Option<u64>),
    times: Option<Times>,
    fault: Option<String>,
    /// The sleep under way, or the last, is one this program ordered.
    ours: bool,
    /// An order whose sleep has not begun.
    ordered: bool,
    /// No order before this: after one, and after one that came to nothing.
    held_until: u64,
    tries: u32,
    /// No look before this, after one that failed.
    retry_at: u64,
    misreads: u32,
    battery: Battery,
}

impl Guard {
    /// What the batteries say now, and the alarm set by it.
    fn read_battery(&mut self) -> (Option<bool>, Option<battery::Charge>) {
        let supplies = Path::new(SUPPLIES);
        // What cannot be read is nothing to go by.
        let on_battery = rule::on_battery(supplies).ok();
        let charge = on_battery.and_then(|b| battery::charge(supplies, !b));
        match battery::clock(on_battery, charge) {
            battery::Clock::Set(percent) => {
                let after = battery::alarm_after(percent, self.battery.rule.drain);
                self.battery.alarm.set(boottime() + after * 1_000_000);
            }
            battery::Clock::Keep => {}
            battery::Clock::Stop => self.battery.alarm.stop(),
        }
        (on_battery, charge)
    }

    /// The empty battery (battery.rs): tells the watchers, sets the clock's
    /// alarm, and turns off or sleeps again where that is due. The moment to
    /// look again. On its own: nothing that cannot be read elsewhere stops it.
    async fn battery(&mut self) -> Option<u64> {
        // From the word that it goes to sleep to the wake, nothing: the alarm
        // that was set is the one the wake is held against.
        if self.preparing.is_some() {
            return None;
        }
        let (on_battery, charge) = self.read_battery();
        let low = charge.is_some_and(|c| self.battery.rule.low(c));
        if charge.is_none() && on_battery == Some(false) {
            self.battery.rule.charging();
        }
        self.shared.charged(on_battery == Some(true), charge, low);
        let Some(charge) = charge else {
            self.battery.waits = false;
            let present = battery::present(Path::new(SUPPLIES));
            let again = if on_battery == Some(false) {
                self.battery.rule.forget();
                None
            } else {
                self.battery.rule.unread()
            };
            // A battery may start to drain, or be read again, with no word of
            // it. A computer without one is not looked at again.
            return again.map(|w| monotonic() + w).or_else(|| present.then(|| monotonic() + 300_000_000));
        };
        let seen = if self.battery.rule.after_wake() { self.seen().await.ok() } else { None };
        match self.battery.rule.step(charge, monotonic(), seen) {
            battery::Step::Stay(wait) => {
                // The next wait for a system's inhibitor is said again.
                self.battery.waits = false;
                Some(monotonic() + wait)
            }
            battery::Step::Sleep => {
                // Asked again until a sleep begins: an order under way, or one
                // that came to nothing, waits its turn.
                if monotonic() < self.held_until {
                    return Some(self.held_until);
                }
                match self.sleep_again(charge).await {
                    Ok(true) => Some(self.held_until),
                    Ok(false) => Some(monotonic() + 10_000_000),
                    Err(e) => {
                        self.battery.again = false;
                        self.came_to_nothing(&e.to_string());
                        Some(self.held_until)
                    }
                }
            }
            battery::Step::PowerOff(at) => {
                if let Err(e) = self.power_off(at).await {
                    rouge_peer::log!("rouge-idle-guard: not turned off: {e}");
                }
                Some(monotonic() + 10_000_000)
            }
        }
    }

    /// Whether the lid is closed, and whether something was touched.
    async fn seen(&self) -> Result<(bool, bool)> {
        Ok((manager(&self.bus, "LidClosed").await?, rule::touched(&sessions(&self.bus).await?)))
    }

    /// False, and said once, where the system's own block on `what` holds.
    async fn system_allows(&mut self, what: &str) -> Result<bool> {
        let held: Vec<rule::Inhibitor> = call(&self.bus, PATH, MANAGER, "ListInhibitors", &()).await?.body().deserialize()?;
        let Some(who) = rule::system_holds(&held, what) else {
            return Ok(true);
        };
        if !std::mem::replace(&mut self.battery.waits, true) {
            let not = if what == "shutdown" { "not turned off" } else { "not asleep again" };
            rouge_peer::log!("rouge-idle-guard: the battery is low; {not} while {who} holds it");
        }
        Ok(false)
    }

    /// Back to the sleep that our alarm ended. The person had put the computer
    /// to sleep over whatever holds it now, but for the system's own.
    async fn sleep_again(&mut self, charge: battery::Charge) -> Result<bool> {
        if !self.system_allows("sleep").await? {
            return Ok(false);
        }
        self.battery.waits = false;
        rouge_peer::log!("rouge-idle-guard: battery at {:.0} %: asleep again", charge.percent);
        let _ = publish(Path::new(WHY), "nobody");
        self.battery.again = true;
        call(&self.bus, PATH, MANAGER, "SuspendWithFlags", &SKIP_INHIBITORS).await?;
        (self.ours, self.ordered, self.held_until) = (true, true, monotonic() + BEGINS.as_micros() as u64);
        Ok(true)
    }

    /// As if the person had asked, but no program's line holds it: only a
    /// full block of the system's own on shutdown (firmware being written).
    async fn power_off(&mut self, at: f64) -> Result<()> {
        if !self.system_allows("shutdown").await? {
            return Ok(());
        }
        // Read once more: a charger may have come.
        let supplies = Path::new(SUPPLIES);
        let charge = rule::on_battery(supplies).ok().and_then(|b| battery::charge(supplies, !b));
        if !battery::still_empty(charge, at) {
            return Ok(());
        }
        rouge_peer::log!("rouge-idle-guard: battery at {:.0} %: turning off", charge.map_or(0.0, |c| c.percent));
        call(&self.bus, PATH, MANAGER, "PowerOffWithFlags", &SKIP_INHIBITORS).await?;
        Ok(())
    }

    /// Asks logind to wait for us before a sleep, where it does not yet.
    async fn delay_sleeps(&mut self) {
        if self.battery.delay.is_some() || self.preparing.is_some() || !battery::present(Path::new(SUPPLIES)) {
            return;
        }
        let args = ("sleep", "rouge-idle-guard", "The battery's alarm is set", "delay");
        let reply = call(&self.bus, PATH, MANAGER, "Inhibit", &args).await;
        self.battery.delay = reply.and_then(|r| Ok(r.body().deserialize()?)).ok();
    }

    /// A sleep begins: the lid and the charge as they are now, the alarm by
    /// them, and logind is let go on.
    async fn before_sleep(&mut self) {
        if !std::mem::take(&mut self.battery.begins) {
            return;
        }
        let delayed = self.battery.delay.take();
        let lid = tokio::time::timeout(BEFORE_SLEEP, manager::<bool>(&self.bus, "LidClosed")).await;
        self.battery.closed = matches!(lid, Ok(Ok(true)));
        self.battery.rule.new_sleep(self.battery.again);
        let (_, charge) = self.read_battery();
        // Heard with nothing to delay it, the word may be an old one.
        self.battery.before = delayed.as_ref().and(charge).filter(|c| !c.charger).map(|c| (c.percent, boottime()));
        drop(delayed);
    }

    /// Reads everything and writes the desktop's file. The moment a sleep is
    /// due and its word, where one is.
    async fn look(&mut self) -> Result<Option<(u64, &'static str)>> {
        let (times, fault) = Times::read(Path::new(SETTINGS), Path::new(DEFAULTS));
        if fault != self.fault {
            if let Some(fault) = &fault {
                rouge_peer::log!("rouge-idle-guard: never, the saved times are not used: {fault}");
            }
            self.fault = fault;
        }
        if self.times != Some(times) {
            self.times = Some(times);
            self.shared.changed();
        }
        // The sessions first and logind's own word last, the newest there is.
        let sessions = sessions(&self.bus).await;
        let on_battery = rule::on_battery(Path::new(SUPPLIES))?;
        let wait: u64 = manager(&self.bus, "IdleActionUSec").await?;
        let time = times.in_force(on_battery);
        let line = rule::line(time, wait);
        publish(Path::new(WAIT), &line)?;
        // The line alone does not tell the times apart.
        if (&line, time) != (&self.wait_for.0, self.wait_for.1) {
            self.wait_for = (line, time);
            self.quiet = None;
        }
        let sessions = sessions?;
        let hint: bool = manager(&self.bus, "IdleHint").await?;
        let since: u64 = manager(&self.bus, "IdleSinceHintMonotonic").await?;
        let strong: String = manager(&self.bus, "BlockInhibited").await?;
        let weak: String = manager(&self.bus, "BlockWeakInhibited").await?;
        let preparing: bool = manager(&self.bus, "PreparingForSleep").await?;

        // Somebody has been there since the wake. An inhibitor of idle makes
        // the hint false by itself, and says nothing of anybody.
        let idle_held = rule::holds(&strong, "idle") || rule::holds(&weak, "idle");
        let touched = !hint && !idle_held && self.wake.is_some_and(|w| monotonic() > w.at + rule::SAID_AT_WAKE);
        if rule::somebody_else(&sessions) || touched {
            self.wake = None;
        }

        let why = rule::why(since, self.wake);
        // Never is never by itself; a wake that nobody follows is another thing.
        let never = time.is_none() && why != "nobody";
        let against = !hint
            || preparing
            || wait == rule::NO_SLEEP
            || never
            || rule::blocked(&strong)
            || rule::blocked(&weak)
            || rule::keeps_awake(&sessions);
        if against {
            self.quiet = None;
            return Ok(None);
        }
        let quiet = *self.quiet.get_or_insert_with(monotonic);
        Ok(Some((rule::due(since, quiet, wait), why)))
    }

    /// An order that came to nothing.
    fn came_to_nothing(&mut self, what: &str) {
        if self.tries == 0 {
            rouge_peer::log!("rouge-idle-guard: no sleep: {what}");
        }
        self.held_until = monotonic() + backoff(self.tries);
        self.tries += 1;
    }

    /// Orders the sleep, unless what has arrived meanwhile speaks against it.
    async fn order(&mut self, why: &str, signals: &mut Signals) -> Result<()> {
        let end = Instant::now() + GATHER;
        let mut again = false;
        while !self.battery.begins
            && let Some(signal) = gather(signals, end.min(Instant::now() + Duration::from_millis(20)), end).await
        {
            again |= self.hear(&signal?);
        }
        self.before_sleep().await;
        if again {
            return Ok(());
        }
        if let Err(e) = publish(Path::new(WHY), why) {
            rouge_peer::log!("rouge-idle-guard: the record is not told why: {e}");
        }
        match call(&self.bus, PATH, MANAGER, "SuspendWithFlags", &CHECK_INHIBITORS).await {
            Ok(_) => {
                self.ours = true;
                self.ordered = true;
                self.held_until = monotonic() + BEGINS.as_micros() as u64;
            }
            Err(e) => {
                let _ = std::fs::remove_file(WHY);
                self.came_to_nothing(&e.to_string());
            }
        }
        Ok(())
    }

    /// Reads everything, orders the sleep where it is due, and says when to
    /// look again without a signal.
    async fn turn(&mut self, signals: &mut Signals) -> Result<Option<u64>> {
        if self.ordered && monotonic() >= self.held_until {
            self.ordered = false;
            self.ours = false;
            self.battery.again = false;
            let _ = std::fs::remove_file(WHY);
            self.came_to_nothing("the sleep did not begin");
        }
        let found = match self.look().await {
            Ok(found) => found,
            Err(e) => {
                // What cannot be read is against a sleep.
                self.quiet = None;
                if monotonic() >= self.retry_at {
                    if self.misreads == 0 {
                        rouge_peer::log!("rouge-idle-guard: no sleep: {e}");
                    }
                    self.retry_at = monotonic() + backoff(self.misreads);
                    self.misreads += 1;
                }
                return Ok(Some(self.retry_at));
            }
        };
        self.misreads = 0;
        self.retry_at = 0;
        let Some((at, why)) = found else {
            return Ok(self.ordered.then_some(self.held_until));
        };
        let at = at.max(self.held_until);
        if at > monotonic() {
            return Ok(Some(at));
        }
        self.order(why, signals).await?;
        // At once again where nothing was ordered.
        Ok(Some(self.held_until))
    }

    /// Takes in a signal. True where it speaks against ordering a sleep before
    /// another look.
    fn hear(&mut self, signal: &Message) -> bool {
        let header = signal.header();
        match header.member().map(|m| m.as_str()) {
            Some("PrepareForSleep") => {
                match signal.body().deserialize::<bool>() {
                    Ok(true) => {
                        self.preparing = Some(monotonic());
                        self.battery.begins = true;
                        if !std::mem::take(&mut self.ordered) {
                            // Somebody else's sleep: no word of ours in it.
                            self.ours = false;
                            let _ = std::fs::remove_file(WHY);
                        }
                    }
                    Ok(false) => self.woke(),
                    Err(_) => {}
                }
                true
            }
            // A new logind: the wait starts again, and no sleep is under way.
            Some("NameOwnerChanged") => {
                if signal.body().deserialize::<(String, String, String)>().is_ok_and(|(.., new)| !new.is_empty()) {
                    self.quiet = None;
                    self.preparing = None;
                    self.battery.delay = None;
                }
                true
            }
            // An interruption counts, also one that is over before the look.
            Some("PropertiesChanged") => {
                type Changed = (String, HashMap<String, OwnedValue>, Vec<String>);
                let Ok((interface, mut changed, _)) = signal.body().deserialize::<Changed>() else {
                    return false;
                };
                let hint = changed.remove("IdleHint").and_then(|v| bool::try_from(v).ok());
                let mut held = |name| changed.remove(name).and_then(|v| String::try_from(v).ok()).is_some_and(|l| rule::blocked(&l));
                let against = interface == MANAGER && (hint == Some(false) || held("BlockInhibited") | held("BlockWeakInhibited"));
                if against {
                    self.quiet = None;
                }
                against
            }
            // Somebody may have signed in: look again. Not against the wait, or a
            // job every minute would keep a computer awake for good.
            Some("SessionNew") => true,
            _ => false,
        }
    }

    fn woke(&mut self) {
        let now = monotonic();
        let count = successes();
        // As the record tells it: the count of sleeps that succeeded stands.
        let failed = count.is_some() && count == self.successes;
        let before = self.battery.before.take();
        self.battery.again = false;
        // A sleep that failed is no wake: what an earlier one began goes on.
        if !failed {
            let supplies = Path::new(SUPPLIES);
            // With a charger, now or then, no drain is learned.
            let after = rule::on_battery(supplies).ok().filter(|b| *b).and_then(|_| battery::charge(supplies, false));
            // The word is written before logind says that the computer is awake.
            let ours = Path::new(WOKE_BY).exists();
            self.battery.rule.woke(now, ours, self.battery.closed, before, after.map(|c| c.percent), boottime());
        }
        self.successes = count;
        self.quiet = None;
        let _ = std::fs::remove_file(WHY);
        let heard = self.preparing.take().unwrap_or(now);
        if !failed {
            self.wake = Some(Wake { from: heard, at: now });
            self.tries = 0;
            self.held_until = 0;
        } else if self.ours {
            self.came_to_nothing("the sleep failed");
        }
        self.ours = false;
        self.ordered = false;
    }
}

type Signals = std::pin::Pin<Box<dyn Stream<Item = zbus::Result<Message>> + Send>>;

/// The next signal that comes by `wait`, and none from `end` on, also where
/// they never stop.
async fn gather<S: Stream + Unpin>(signals: &mut S, wait: Instant, end: Instant) -> Option<S::Item> {
    if Instant::now() >= end {
        return None;
    }
    tokio::time::timeout_at(wait, signals.next()).await.ok().flatten()
}

/// What is heard, on a connection of its own that is only listened on.
async fn listen(bus: &Connection) -> Result<Signals> {
    let manager = |member| -> Result<MatchRule<'static>> {
        Ok(MatchRule::builder().msg_type(Type::Signal).sender(LOGIN)?.path(PATH)?.interface(MANAGER)?.member(member)?.build())
    };
    let properties = |interface: &'static str, under: &'static str| -> Result<MatchRule<'static>> {
        let rule = MatchRule::builder().msg_type(Type::Signal).sender(LOGIN)?.path_namespace(under)?;
        Ok(rule.interface(PROPERTIES)?.member("PropertiesChanged")?.arg(0, interface)?.build())
    };
    let owner = MatchRule::builder()
        .msg_type(Type::Signal)
        .sender("org.freedesktop.DBus")?
        .interface("org.freedesktop.DBus")?
        .member("NameOwnerChanged")?
        .arg(0, LOGIN)?
        .build();
    let rules = [
        manager("SessionNew")?,
        manager("SessionRemoved")?,
        manager("PrepareForSleep")?,
        properties(MANAGER, PATH)?,
        properties(SESSION, "/org/freedesktop/login1/session")?,
        owner,
    ];
    let mut signals: Option<Signals> = None;
    for rule in rules {
        let one: Signals = Box::pin(MessageStream::for_match_rule(rule, bus, Some(16)).await?);
        signals = Some(match signals {
            Some(others) => Box::pin(others.or(one)),
            None => one,
        });
    }
    Ok(signals.ok_or("no rules")?)
}

async fn run(listeners: Vec<UnixListener>) -> Result<()> {
    // First: a reload that comes before this handler would end the process.
    let mut hup = signal(SignalKind::hangup())?;
    let mut term = signal(SignalKind::terminate())?;

    let set = Arc::new(tokio::sync::Notify::new());
    let shared = Arc::new(Shared::new(Path::new(SETTINGS), Path::new(DEFAULTS), set.clone()));
    let Ok([sleep, choice]) = <[UnixListener; 2]>::try_from(listeners) else {
        return Err("not the two sockets".into());
    };
    varlink::serve(sleep, choice, shared.clone())?;

    let bus = Connection::system().await?;
    let listening = Connection::system().await?;
    // Before the first look: nothing happens unheard.
    let mut signals = listen(&listening).await?;

    // Of a guard before this one.
    let _ = std::fs::remove_file(WHY);
    let mut guard = Guard {
        bus: bus.clone(),
        shared,
        quiet: None,
        wake: None,
        preparing: None,
        successes: successes(),
        wait_for: (String::new(), None),
        times: None,
        fault: None,
        ours: false,
        ordered: false,
        held_until: 0,
        tries: 0,
        retry_at: 0,
        misreads: 0,
        battery: Battery { rule: battery::Rule::default(), alarm: Alarm::default(), before: None, closed: false, delay: None, begins: false, again: false, waits: false },
    };
    let mut told = false;
    loop {
        guard.delay_sleeps().await;
        // The battery first: a wake's alarm is judged before another is set.
        let empty = guard.battery().await;
        let next = guard.turn(&mut signals).await?;
        let next = [next, empty].into_iter().flatten().min();
        if !told {
            ready();
            told = true;
        }
        let wait = next.map(|at| Duration::from_micros(at.saturating_sub(monotonic())).max(GATHER));
        tokio::select! {
            _ = term.recv() => return Ok(()),
            // Ends, to be started again on a bus that is there.
            () = bus.closed() => return Err("the bus is gone".into()),
            () = listening.closed() => return Err("the bus is gone".into()),
            _ = hup.recv() => {}
            () = set.notified() => {}
            () = tokio::time::sleep(wait.unwrap_or_default()), if wait.is_some() => {}
            first = signals.next() => {
                guard.hear(&first.ok_or("the bus says nothing more")??);
                let end = Instant::now() + GATHER;
                while !guard.battery.begins
                    && let Some(more) = gather(&mut signals, end, end).await
                {
                    guard.hear(&more?);
                }
                guard.before_sleep().await;
            }
        }
    }
}

fn main() -> ExitCode {
    // First, while there is one thread: it changes the environment.
    let listeners = match rouge_peer::listen_activated_named(&["sleep", "choice"]) {
        Ok(listeners) => listeners,
        Err(e) => {
            rouge_peer::log!("rouge-idle-guard: {e}");
            return ExitCode::FAILURE;
        }
    };
    let runtime = match tokio::runtime::Builder::new_current_thread().enable_all().build() {
        Ok(r) => r,
        Err(e) => {
            rouge_peer::log!("rouge-idle-guard: {e}");
            return ExitCode::FAILURE;
        }
    };
    match runtime.block_on(run(listeners)) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            rouge_peer::log!("rouge-idle-guard: {e}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn gathering_ends_by_the_clock() {
        let mut never_stops = futures_lite::stream::repeat(());
        let end = Instant::now() + Duration::from_millis(20);
        while gather(&mut never_stops, end, end).await.is_some() {
            assert!(Instant::now() < end + Duration::from_secs(1), "it does not end");
        }
    }
}
