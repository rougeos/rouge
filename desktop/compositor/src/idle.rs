//! Nobody is using the machine (T764; README, "When nobody is using the
//! machine"): a program that asks is told after the time it asks for, and
//! again at the first input (`ext_idle_notify_v1`), unless something keeps
//! the screen on (awake.rs).
//!
//! - **Who**: the shell's own pieces only (globals.rs), and the login service,
//!   which lets the machine sleep (away.rs). How long a person has been away is
//!   private (D184): it is told to nobody else, and no line of the log says it.
//! - **What counts as the person**: `person_input`'s callers, each device's
//!   event (udev.rs, `of_the_person`).
//! - **One timer** for everyone, always set for the very time the next one is
//!   due: each input moves it, while the machine is awake for that input. So
//!   it wakes the machine only to tell somebody, never while someone types,
//!   and never once everyone has been told.
//! - **A turn of the loop that comes late** reads the devices before the
//!   timers (calloop's order): a person who is back by then is not told gone.
//! - **Sleep**: the clock (monotonic) stands still while the machine sleeps,
//!   and waking is no input: who was told stays told until the person does
//!   something.
//!
//! The library's own module for the notices is not used: it tells a program
//! that the person is back when an app starts keeping the screen on
//! (docs/upstream.md).

use std::time::Duration;

use smithay::{
    backend::input::{Switch, SwitchState},
    reexports::{
        calloop::{
            RegistrationToken,
            timer::{TimeoutAction, Timer},
        },
        wayland_protocols::ext::idle_notify::v1::server::{
            ext_idle_notification_v1::{self as notice, ExtIdleNotificationV1},
            ext_idle_notifier_v1::{self as notifier, ExtIdleNotifierV1},
        },
        wayland_server::{
            Client, DataInit, DisplayHandle, New,
            backend::{ClientId, GlobalId},
        },
    },
    wayland::{Dispatch2, GlobalDispatch2},
};

use crate::state::Comp;

/// Whether a switch's change is the person's: a lid opened, a laptop folded
/// back from a tablet. Not the other way: a lid closed is someone leaving,
/// and a switch that is on is told again whenever its device appears.
pub fn switch_counts(switch: Option<Switch>, state: SwitchState) -> bool {
    matches!(switch, Some(Switch::Lid | Switch::TabletMode)) && state == SwitchState::Off
}

// The rule, on times since the compositor's start.

/// One program's request.
struct Asked<K> {
    key: K,
    /// None: no time without input is long enough.
    timeout: Option<Duration>,
    /// When it asked: its time counts from here at the earliest.
    since: Duration,
    /// Input alone counts, whatever keeps the screen on.
    input_only: bool,
    /// It was told that nobody is there, and not yet that someone is.
    idle: bool,
}

struct Rule<K> {
    asked: Vec<Asked<K>>,
    last_input: Duration,
    /// A surface on the screen keeps it on, or when the last one stopped.
    awake: bool,
    awake_until: Duration,
}

impl<K: Clone + PartialEq> Rule<K> {
    fn new() -> Self {
        Rule { asked: Vec::new(), last_input: Duration::ZERO, awake: false, awake_until: Duration::ZERO }
    }

    fn ask(&mut self, key: K, timeout: Option<Duration>, input_only: bool, now: Duration) {
        self.asked.push(Asked { key, timeout, since: now, input_only, idle: false });
    }

    fn forget(&mut self, key: &K) {
        self.asked.retain(|a| a.key != *key);
    }

    /// Another time for a request, which counts from now. Who was told stays
    /// told: only the person takes that back.
    fn change(&mut self, key: &K, timeout: Option<Duration>, now: Duration) {
        for a in self.asked.iter_mut().filter(|a| a.key == *key) {
            (a.timeout, a.since) = (timeout, now);
        }
    }

    /// Another time, counted from now, and told to it anew though it was told.
    fn again(&mut self, key: &K, timeout: Option<Duration>, now: Duration) {
        for a in self.asked.iter_mut().filter(|a| a.key == *key) {
            (a.timeout, a.since, a.idle) = (timeout, now, false);
        }
    }

    /// It is told now, whatever its time and whatever keeps the screen on;
    /// whether it was told before.
    fn told(&mut self, key: &K) -> bool {
        self.asked.iter_mut().find(|a| a.key == *key).is_some_and(|a| std::mem::replace(&mut a.idle, true))
    }

    /// Somebody may be there again, who has touched nothing yet: its time counts from now. Whether it
    /// was told that nobody is.
    fn back(&mut self, key: &K, now: Duration) -> bool {
        self.asked.iter_mut().find(|a| a.key == *key).is_some_and(|a| {
            a.since = now;
            std::mem::take(&mut a.idle)
        })
    }

    /// The person did something: who is told that someone is back.
    fn input(&mut self, now: Duration) -> Vec<K> {
        self.last_input = now;
        self.asked.iter_mut().filter_map(|a| std::mem::take(&mut a.idle).then(|| a.key.clone())).collect()
    }

    /// Something keeps the screen on, or nothing does any more; whether that
    /// is a change. It holds back who was not told yet. It wakes nobody:
    /// only the person does.
    fn keep_awake(&mut self, on: bool, now: Duration) -> bool {
        if self.awake == on {
            return false;
        }
        self.awake = on;
        if !on {
            self.awake_until = now;
        }
        true
    }

    /// When a request is due (None: told already, or held back).
    fn due_at(&self, a: &Asked<K>) -> Option<Duration> {
        if a.idle || (self.awake && !a.input_only) {
            return None;
        }
        let from = self.last_input.max(a.since);
        let from = if a.input_only { from } else { from.max(self.awake_until) };
        Some(from + a.timeout?)
    }

    /// Who is told now that nobody is there.
    fn due(&mut self, now: Duration) -> Vec<K> {
        let due: Vec<usize> = (0..self.asked.len()).filter(|i| self.due_at(&self.asked[*i]).is_some_and(|at| at <= now)).collect();
        due.into_iter()
            .map(|i| {
                self.asked[i].idle = true;
                self.asked[i].key.clone()
            })
            .collect()
    }

    /// When the next one is due (None: nobody waits).
    fn next(&self) -> Option<Duration> {
        self.asked.iter().filter_map(|a| self.due_at(a)).min()
    }
}

// The protocols.

/// Who is told.
#[derive(Clone, PartialEq)]
enum Who {
    Notice(ExtIdleNotificationV1),
    /// The login service (away.rs).
    System,
    /// Ourselves: what the screen does then (unused.rs).
    Screen(Due),
}

/// What is due at the screen (unused.rs). The locked screen's dark counts input alone: nothing of an
/// app is on a locked screen to keep it on.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Due {
    Dim,
    Lock,
    Dark,
}

pub struct Idle {
    _notifier: GlobalId,
    rule: Rule<Who>,
    timer: Option<(RegistrationToken, Duration)>,
    /// How often the timer woke us (the check's `test_idle`).
    wakes: u64,
}

impl Idle {
    pub fn new(dh: &DisplayHandle) -> Self {
        Idle {
            _notifier: dh.create_global::<Comp, ExtIdleNotifierV1, _>(2, NotifierGlobal),
            rule: Rule::new(),
            timer: None,
            wakes: 0,
        }
    }

    /// For the check: the timer's wake-ups, the requests there are, whether
    /// something keeps the screen on.
    pub fn report(&self) -> (u64, usize, bool) {
        (self.wakes, self.rule.asked.iter().filter(|a| !matches!(a.key, Who::Screen(_))).count(), self.rule.awake)
    }

    pub fn is_kept_on(&self) -> bool {
        self.rule.awake
    }
}

pub struct NotifierGlobal;
pub struct NotifierData;
pub struct NoticeData;

impl GlobalDispatch2<ExtIdleNotifierV1, Comp> for NotifierGlobal {
    fn bind(&self, _: &mut Comp, _: &DisplayHandle, _: &Client, res: New<ExtIdleNotifierV1>, init: &mut DataInit<'_, Comp>) {
        init.init(res, NotifierData);
    }
}

impl Dispatch2<ExtIdleNotifierV1, Comp> for NotifierData {
    fn request(
        &self, state: &mut Comp, _: &Client, _: &ExtIdleNotifierV1, req: notifier::Request, _: &DisplayHandle,
        init: &mut DataInit<'_, Comp>,
    ) {
        // (There is one seat.)
        let (id, timeout, input_only) = match req {
            notifier::Request::GetIdleNotification { id, timeout, .. } => (id, timeout, false),
            notifier::Request::GetInputIdleNotification { id, timeout, .. } => (id, timeout, true),
            // Its notices go on without it.
            _ => return,
        };
        let n = init.init(id, NoticeData);
        let now = state.start.elapsed();
        state.idle.rule.ask(Who::Notice(n), Some(Duration::from_millis(timeout.into())), input_only, now);
        state.idle_timer();
    }
}

impl Dispatch2<ExtIdleNotificationV1, Comp> for NoticeData {
    fn request(
        &self, _: &mut Comp, _: &Client, _: &ExtIdleNotificationV1, _: notice::Request, _: &DisplayHandle,
        _: &mut DataInit<'_, Comp>,
    ) {
    }

    fn destroyed(&self, state: &mut Comp, _: ClientId, n: &ExtIdleNotificationV1) {
        state.idle.rule.forget(&Who::Notice(n.clone()));
        state.idle_timer();
    }
}

impl Comp {
    /// The person did something with a device: who was told that nobody is
    /// there is told now that someone is.
    pub fn person_input(&mut self, is_key: bool) {
        // (What a device still says as another session takes it is that keys were let go.)
        if self.is_behind() {
            return;
        }
        self.sleep_draws();
        self.unused_input(is_key);
        let now = self.start.elapsed();
        self.away.input(now);
        for who in self.idle.rule.input(now) {
            self.idle_say(who, false);
        }
        self.idle_timer();
    }

    fn idle_say(&mut self, who: Who, is_idle: bool) {
        match who {
            Who::Notice(n) if is_idle => n.idled(),
            Who::Notice(n) => n.resumed(),
            Who::System => self.away_say(is_idle),
            // After the timer's own turn: what follows may ask for other times, which moves it.
            Who::Screen(due) if is_idle => {
                self.handle.insert_idle(move |state| state.unused_due(due, true));
            }
            Who::Screen(due) => self.unused_due(due, false),
        }
    }

    /// The screen's own times, none of them asked for yet (unused.rs).
    pub fn idle_ask_ours(&mut self) {
        let now = self.start.elapsed();
        for due in [Due::Dim, Due::Lock, Due::Dark] {
            self.idle.rule.ask(Who::Screen(due), None, due == Due::Dark, now);
        }
    }

    pub fn idle_again(&mut self, due: Due, timeout: Option<Duration>) {
        self.idle.rule.again(&Who::Screen(due), timeout, self.start.elapsed());
        self.idle_timer();
    }

    /// The login service is told too, after `timeout` (None: only after a wake
    /// that nobody follows).
    pub fn idle_system(&mut self, timeout: Option<Duration>) {
        self.idle.rule.ask(Who::System, timeout, false, self.start.elapsed());
        self.idle_timer();
    }

    pub fn idle_system_change(&mut self, timeout: Option<Duration>) {
        self.idle.rule.change(&Who::System, timeout, self.start.elapsed());
        self.idle_timer();
    }

    /// The machine woke, and nobody did anything since: the login service's own
    /// time counts from now, so it is told that someone is there first.
    pub fn idle_system_woke(&mut self) {
        if self.idle.rule.told(&Who::System) {
            self.idle_say(Who::System, false);
        }
        self.idle_say(Who::System, true);
        self.idle_timer();
    }

    /// The machine woke by its clock: nobody is there, as before the sleep, and nobody was in between.
    pub fn idle_system_stays(&mut self) {
        self.idle.rule.told(&Who::System);
        self.idle_say(Who::System, true);
        self.idle_timer();
    }

    /// Another session is in front (unseen.rs): the login service is told that nobody is there, at once.
    pub fn idle_behind(&mut self) {
        if !self.idle.rule.told(&Who::System) {
            self.idle_say(Who::System, true);
        }
        self.idle_timer();
    }

    /// We are in front again.
    pub fn idle_in_front(&mut self) {
        if self.idle.rule.back(&Who::System, self.start.elapsed()) {
            self.idle_say(Who::System, false);
        }
        self.idle_timer();
    }

    /// Something on the screen keeps it on, or nothing does (awake.rs).
    pub fn idle_kept_on(&mut self, on: bool) {
        if self.idle.rule.keep_awake(on, self.start.elapsed()) {
            if on {
                self.unused_kept_on();
            }
            self.idle_timer();
        }
    }

    /// The timer, moved to when the next one is due.
    fn idle_timer(&mut self) {
        let next = self.idle.rule.next();
        if self.idle.timer.map(|(_, at)| at) == next {
            return;
        }
        let Some(at) = next else {
            if let Some((token, _)) = self.idle.timer.take() {
                self.handle.remove(token);
            }
            return;
        };
        match self.handle.insert_source(Timer::from_deadline(self.start + at), |_, _, state| {
            state.idle.wakes += 1;
            for who in state.idle.rule.due(state.start.elapsed()) {
                state.idle_say(who, true);
            }
            // The same timer for the next one: nothing to register that
            // could fail with nobody there to set it again.
            match (&mut state.idle.timer, state.idle.rule.next()) {
                (Some((_, at)), Some(next)) => {
                    *at = next;
                    TimeoutAction::ToInstant(state.start + next)
                }
                _ => {
                    state.idle.timer = None;
                    TimeoutAction::Drop
                }
            }
        }) {
            // The one before goes only now: with no new one it still fires,
            // and is then set for the right time.
            Ok(token) => {
                if let Some((before, _)) = self.idle.timer.replace((token, at)) {
                    self.handle.remove(before);
                }
            }
            Err(e) => tracing::error!("the timer for an unused machine could not be moved ({e}): tried again at the next input"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ms(n: u64) -> Duration {
        Duration::from_millis(n)
    }

    /// The compositor's loop with a clock moved by hand.
    struct Loop {
        rule: Rule<&'static str>,
        now: Duration,
        timer: Option<Duration>,
        wakes: u32,
        told: Vec<(u64, &'static str, &'static str)>,
    }

    impl Loop {
        fn new() -> Self {
            Loop { rule: Rule::new(), now: Duration::ZERO, timer: None, wakes: 0, told: Vec::new() }
        }

        fn set(&mut self) {
            self.timer = self.rule.next();
        }

        fn to(&mut self, t: u64) {
            while let Some(at) = self.timer.filter(|at| *at <= ms(t)) {
                (self.now, self.timer) = (at, None);
                self.wakes += 1;
                for k in self.rule.due(at) {
                    self.told.push((at.as_millis() as u64, k, "idled"));
                }
                self.set();
            }
            self.now = ms(t);
        }

        fn ask(&mut self, key: &'static str, timeout: u64, input_only: bool) {
            self.rule.ask(key, Some(ms(timeout)), input_only, self.now);
            self.set();
        }

        fn change(&mut self, key: &'static str, timeout: Option<u64>) {
            self.rule.change(&key, timeout.map(ms), self.now);
            self.set();
        }

        fn input(&mut self) {
            for k in self.rule.input(self.now) {
                self.told.push((self.now.as_millis() as u64, k, "resumed"));
            }
            self.set();
        }

        fn keep_awake(&mut self, on: bool) {
            self.rule.keep_awake(on, self.now);
            self.set();
        }
    }

    #[test]
    fn told_after_its_time_and_at_the_first_input() {
        let mut l = Loop::new();
        l.ask("light", 30_000, true);
        l.to(10_000);
        l.input();
        l.to(100_000);
        assert_eq!(l.told, [(40_000, "light", "idled")], "from the last input, and once");
        l.input();
        l.input();
        l.to(100_500);
        l.input();
        l.to(200_000);
        assert_eq!(l.told[1..], [(100_000, "light", "resumed"), (130_500, "light", "idled")]);
    }

    /// Another session comes to the front, and later ours again.
    #[test]
    fn behind_nobody_is_there_and_back_in_front_its_time_begins() {
        let mut l = Loop::new();
        l.ask("system", 60_000, false);
        l.keep_awake(true);
        l.to(10_000);
        assert!(!l.rule.told(&"system"), "at once, whatever keeps the screen on");
        l.keep_awake(false);
        l.to(500_000);
        assert_eq!((l.told.len(), l.timer), (0, None), "nothing more to say, and nothing to wake for");
        assert!(l.rule.back(&"system", l.now) && !l.rule.back(&"system", l.now));
        l.set();
        l.to(600_000);
        assert_eq!(l.told, [(560_000, "system", "idled")]);
    }

    /// Asked for after a long absence, or at a wake: its time counts from
    /// the request, and it is not told at once that nobody is there.
    #[test]
    fn a_request_counts_from_when_it_is_made() {
        let mut l = Loop::new();
        l.to(3_600_000);
        l.ask("sleep again", 60_000, true);
        assert!(l.rule.due(l.now).is_empty());
        l.to(4_000_000);
        assert_eq!(l.told, [(3_660_000, "sleep again", "idled")]);
    }

    /// Whatever the time between two keys, also one nearly as long as the
    /// time asked for.
    #[test]
    fn typing_wakes_nothing() {
        for gap in [100, 10_000, 18_000, 29_990] {
            let mut l = Loop::new();
            l.ask("light", 30_000, true);
            for t in 1..=100 {
                l.to(t * gap);
                l.input();
            }
            assert_eq!((l.wakes, l.told.len()), (0, 0), "a key every {gap} ms");
        }
    }

    #[test]
    fn once_everyone_is_told_nothing_wakes() {
        let mut l = Loop::new();
        l.ask("light", 30_000, true);
        l.ask("screen", 300_000, false);
        l.to(10_000);
        l.input();
        l.to(90_000_000);
        assert_eq!(l.told, [(40_000, "light", "idled"), (310_000, "screen", "idled")]);
        assert_eq!((l.wakes, l.timer), (2, None));
        // The first input sets it for the shortest again.
        l.input();
        assert_eq!(l.timer, Some(ms(90_030_000)));
    }

    #[test]
    fn a_shorter_request_moves_the_timer_and_one_that_goes_ends_it() {
        let mut l = Loop::new();
        l.ask("screen", 300_000, false);
        l.ask("light", 5_000, true);
        assert_eq!(l.timer, Some(ms(5_000)));
        l.rule.forget(&"light");
        l.set();
        l.to(6_000);
        assert_eq!((l.told.len(), l.wakes, l.timer), (0, 0, Some(ms(300_000))));
        l.rule.forget(&"screen");
        l.set();
        assert_eq!(l.timer, None);
    }

    #[test]
    fn keeping_awake_holds_the_screen_and_not_what_asks_for_input_alone() {
        let mut l = Loop::new();
        l.ask("light", 30_000, true);
        l.ask("screen", 60_000, false);
        l.to(10_000);
        l.keep_awake(true);
        l.to(500_000);
        assert_eq!(l.told, [(30_000, "light", "idled")]);
        assert_eq!(l.timer, None, "nothing is waited for");
        // The film ends: the screen's whole time from then.
        l.keep_awake(false);
        l.to(700_000);
        assert_eq!(l.told[1..], [(560_000, "screen", "idled")]);
    }

    /// An app that starts keeping the screen on is not the person coming
    /// back; it holds from the next time on.
    #[test]
    fn keeping_awake_wakes_nobody() {
        let mut l = Loop::new();
        l.ask("screen", 60_000, false);
        l.to(100_000);
        l.keep_awake(true);
        l.to(200_000);
        assert_eq!(l.told, [(60_000, "screen", "idled")]);
        l.input();
        l.to(900_000);
        assert_eq!(l.told[1..], [(200_000, "screen", "resumed")]);
        // Its end does not tell a second time who is told already.
        l.keep_awake(false);
        l.to(960_000);
        l.keep_awake(true);
        l.keep_awake(false);
        l.to(2_000_000);
        assert_eq!(l.told[2..], [(960_000, "screen", "idled")]);
    }

    /// "As soon as possible": told at once, once after each input.
    #[test]
    fn no_time_at_all_is_told_at_once_and_does_not_loop() {
        let mut l = Loop::new();
        l.ask("now", 0, false);
        l.to(10);
        l.input();
        l.to(5_000);
        assert_eq!(l.told, [(0, "now", "idled"), (10, "now", "resumed"), (10, "now", "idled")]);
        assert_eq!((l.wakes, l.timer), (2, None));
    }

    /// Another time counts from when it comes; who was told stays told.
    #[test]
    fn another_time_counts_from_when_it_comes() {
        let mut l = Loop::new();
        l.ask("system", 480_000, false);
        l.to(400_000);
        l.change("system", Some(1_680_000));
        l.to(2_000_000);
        assert_eq!(l.told, []);
        l.to(2_080_000);
        l.change("system", Some(480_000));
        l.to(9_000_000);
        assert_eq!(l.told, [(2_080_000, "system", "idled")]);
        l.input();
        l.to(9_480_000);
        assert_eq!(l.told[1..], [(9_000_000, "system", "resumed"), (9_480_000, "system", "idled")]);
        // Never: told until somebody comes, and then no more.
        l.change("system", None);
        l.input();
        l.to(99_000_000);
        assert_eq!((l.told[3..].to_vec(), l.timer), (vec![(9_480_000, "system", "resumed")], None));
    }

    /// Told at a wake: whatever its time and whatever keeps the screen on, until
    /// somebody comes.
    #[test]
    fn told_at_once_it_stays_so_until_somebody_comes() {
        let mut l = Loop::new();
        l.rule.ask("system", None, false, l.now);
        l.keep_awake(true);
        assert!(!l.rule.told(&"system"));
        assert!(l.rule.told(&"system"), "a second wake with nobody there");
        l.keep_awake(false);
        l.to(5_000_000);
        assert_eq!((l.wakes, l.told.len()), (0, 0), "told once");
        l.input();
        assert_eq!(l.told, [(5_000_000, "system", "resumed")]);
    }

    #[test]
    fn a_lid_counts_when_it_opens() {
        for s in [Switch::Lid, Switch::TabletMode] {
            assert!(switch_counts(Some(s), SwitchState::Off));
            assert!(!switch_counts(Some(s), SwitchState::On));
        }
        assert!(!switch_counts(None, SwitchState::Off));
    }
}
