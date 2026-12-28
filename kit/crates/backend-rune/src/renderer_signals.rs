//! A signal rule that names its sender takes that sender's signals alone (patches/rune/README.md).

use std::io::{BufRead, BufReader};
use std::process::{Child, Command, Stdio};
use std::time::Duration;

use rune_dbus::{Connection, MatchRule, SubscriptionId};

const WITHIN: Duration = Duration::from_secs(5);
const NAME: &str = "com.rougeos.Check";

struct Bus(Child, String);

impl Bus {
    fn start() -> Bus {
        let mut child = Command::new("dbus-daemon").args(["--session", "--nofork", "--print-address"]).stdout(Stdio::piped()).spawn().unwrap();
        let mut address = String::new();
        BufReader::new(child.stdout.take().unwrap()).read_line(&mut address).unwrap();
        Bus(child, address.trim().to_string())
    }

    fn connect(&self) -> Connection {
        Connection::connect_address(&self.1, WITHIN).unwrap()
    }
}

impl Drop for Bus {
    fn drop(&mut self) {
        self.0.kill().ok();
        self.0.wait().ok();
    }
}

/// `from` sends `to` the signal the rule below asks for.
fn send(from: &Connection, to: &Connection) {
    from.emit_signal(to.unique_name(), "/check", NAME, "Ping", &()).unwrap();
    from.name_has_owner(NAME, WITHIN).unwrap();
}

/// How many signals `to` holds for `of`, once it has read all that was sent.
fn taken(to: &Connection, of: SubscriptionId) -> usize {
    to.name_has_owner(NAME, WITHIN).unwrap();
    std::iter::from_fn(|| to.try_next_signal(of)).count()
}

fn rule() -> MatchRule {
    MatchRule::signal().sender(NAME).path("/check").interface(NAME).member("Ping")
}

#[test]
fn a_name_nobody_owns_sends_nothing_until_one_takes_it() {
    let bus = Bus::start();
    let (app, other, owner) = (bus.connect(), bus.connect(), bus.connect());
    let pings = app.subscribe(rule(), WITHIN).unwrap();
    send(&other, &app);
    assert_eq!(taken(&app, pings), 0, "from another, the name unowned");
    owner.request_name(NAME, 0, WITHIN).unwrap();
    send(&owner, &app);
    assert_eq!(taken(&app, pings), 1, "from the owner");
    send(&other, &app);
    assert_eq!(taken(&app, pings), 0, "from another, the name owned");
    owner.release_name(NAME, WITHIN).unwrap();
    send(&owner, &app);
    assert_eq!(taken(&app, pings), 0, "from the owner that was");
}

#[test]
fn nothing_is_taken_before_the_owner_is_known() {
    let bus = Bus::start();
    let (app, other, owner) = (bus.connect(), bus.connect(), bus.connect());
    owner.request_name(NAME, 0, WITHIN).unwrap();
    // Waiting to be read as the rule is made.
    send(&other, &app);
    let pings = app.subscribe(rule(), WITHIN).unwrap();
    assert_eq!(taken(&app, pings), 0);
    send(&owner, &app);
    assert_eq!(taken(&app, pings), 1, "from the owner");
}

#[test]
fn the_bus_s_own_signals_come_from_the_bus_alone() {
    let bus = Bus::start();
    let (app, other) = (bus.connect(), bus.connect());
    let changes = MatchRule::signal().sender("org.freedesktop.DBus").path("/org/freedesktop/DBus").interface("org.freedesktop.DBus").member("NameOwnerChanged").arg(0, NAME);
    let changes = app.subscribe(changes, WITHIN).unwrap();
    other.emit_signal(app.unique_name(), "/org/freedesktop/DBus", "org.freedesktop.DBus", "NameOwnerChanged", &(NAME, "", ":1.99")).unwrap();
    other.name_has_owner(NAME, WITHIN).unwrap();
    assert_eq!(taken(&app, changes), 0);
    other.request_name(NAME, 0, WITHIN).unwrap();
    assert_eq!(taken(&app, changes), 1);
}
