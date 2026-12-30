// SPDX-License-Identifier: GPL-3.0-only
use super::*;

fn session(class: &str, kind: &str, state: &str, remote: bool) -> Session {
    Session { class: class.into(), kind: kind.into(), state: state.into(), remote, idle: true }
}

fn graphical() -> Session {
    session("user", "wayland", "active", false)
}

#[test]
fn who_keeps_the_computer_awake() {
    let user_manager = || session("manager", "unspecified", "active", false);
    assert!(keeps_awake(&[]), "nobody at all");
    assert!(keeps_awake(&[user_manager()]));
    assert!(!keeps_awake(&[graphical(), user_manager()]));
    assert!(!keeps_awake(&[session("greeter", "wayland", "online", false)]));
    // A session behind another is still graphical: logind joins their hints.
    assert!(!keeps_awake(&[graphical(), session("user", "x11", "online", false)]));
    assert!(keeps_awake(&[graphical(), session("user", "tty", "active", false)]), "a console");
    assert!(keeps_awake(&[graphical(), session("user", "tty", "online", true)]), "a remote sign-in");
    assert!(keeps_awake(&[graphical(), session("user", "unspecified", "active", true)]), "a remote command");
    assert!(keeps_awake(&[session("user", "wayland", "active", true)]), "a remote screen");
    assert!(!keeps_awake(&[graphical(), session("user", "tty", "closing", false)]));
    assert!(keeps_awake(&[session("user", "wayland", "closing", false)]));
    for nobody in ["background", "background-light", "manager", "manager-early"] {
        assert!(!keeps_awake(&[graphical(), session(nobody, "unspecified", "active", false)]), "{nobody}");
    }
    for class in ["lock-screen", "user-incomplete", "a-new-one"] {
        assert!(keeps_awake(&[graphical(), session(class, "wayland", "active", false)]), "{class}");
    }
    assert!(keeps_awake(&[graphical(), session("user", "wayland", "a-new-one", false)]), "a new state");
}

#[test]
fn inhibitors_and_the_moment() {
    assert!(blocked("shutdown:sleep") && blocked("idle") && blocked("handle-lid-switch:idle"));
    assert!(!somebody_else(&[]) && !somebody_else(&[graphical(), session("manager", "unspecified", "active", false)]));
    assert!(somebody_else(&[graphical(), session("user", "tty", "active", false)]));
    assert!(!blocked("") && !blocked("shutdown:handle-lid-switch"));
    assert_eq!(due(10, 1, 5), 15, "logind's idle time began later");
    assert_eq!(due(10, 30, 5), 35, "something was against it until then");
    assert_eq!(due(10, 30, NO_SLEEP), NO_SLEEP);
    let wake = Some(Wake { from: 100_000_000, at: 101_000_000 });
    assert_eq!(why(101_000_000, None), "idle");
    assert_eq!(why(101_000_000, wake), "nobody");
    assert_eq!(why(96_000_000, wake), "nobody", "said as the computer woke");
    assert_eq!(why(131_000_000, wake), "nobody");
    assert_eq!(why(131_000_001, wake), "idle", "later than a wake's word");
    assert_eq!(why(94_999_999, wake), "idle", "said long before the sleep");
}

struct Folder(std::path::PathBuf);

impl Folder {
    fn new(name: &str) -> Folder {
        let path = std::env::temp_dir().join(format!("rouge-idle-guard-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&path);
        fs::create_dir_all(&path).unwrap();
        Folder(path)
    }

    fn write(&self, name: &str, content: &str) {
        let file = self.0.join(name);
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(file, content).unwrap();
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn the_times() {
    let d = Folder::new("times");
    let image = d.0.join("image");
    let read = || Times::read(&d.0, &image).0;
    let times = |battery, plugged| Times { battery, plugged };
    assert_eq!(read(), NEVER, "nothing anywhere");
    d.write("image/50-rouge.conf", "# D430\nbattery=600\nplugged=1800\n");
    assert_eq!(read(), times(Some(600), Some(1800)));
    d.write("image/60-test.conf", "battery=never\nplugged=never\n");
    assert_eq!(read(), NEVER, "the file that sorts last, never on battery too");
    d.write("times", "battery=300\nplugged=never\n");
    assert_eq!(read(), times(Some(300), None));
    d.write("image/60-test.conf", "battery=never\nplugged=600\n");
    d.write("times", "plugged=900\n");
    assert_eq!(read(), times(None, Some(900)), "the one not set is the image's");
    d.write("image/60-test.conf", "battery=600\nplugged=600\n");
    let long = format!("battery=300\nplugged=600\n{}", "\n".repeat(SETTING_MAX));
    for bad in ["", "battery=never\n", "battery=0\n", "battery=179\n", "plugged=86401\n", "battery=300\nother=1\n",
                "battery=300\nbattery=300\n", "battery=ten\n", "battery=300 \n", long.as_str()] {
        d.write("times", bad);
        let (times, fault) = Times::read(&d.0, &image);
        assert!(times == NEVER && fault.is_some(), "{bad:?} is never");
    }
}

#[test]
fn who_touched_and_what_holds() {
    let mut s = graphical();
    assert!(!touched(&[s]));
    s = graphical();
    s.idle = false;
    assert!(touched(&[s]));
    let mut tty = session("user", "tty", "active", false);
    tty.idle = false;
    assert!(!touched(&[tty]), "not graphical");
    let line = |what: &str, who: &str, mode: &str, uid| (what.into(), who.into(), String::new(), mode.into(), uid, 1);
    let held: Vec<Inhibitor> = vec![line("sleep", "app", "block", 1000), line("sleep", "weak", "block-weak", 0), line("shutdown", "flash", "block", 0)];
    assert_eq!(system_holds(&held, "sleep"), None, "a person's, and a weak one");
    assert_eq!(system_holds(&held, "shutdown"), Some("flash"));
}

#[test]
fn a_wake_by_the_clock_starts_the_wait() {
    // The desktop says "nobody" alone there, so logind's idle time is old; the
    // wait still runs from the wake, after the battery was judged (10 s).
    assert_eq!(due(5_000_000, 900_000_000, 120_000_000), 1_020_000_000);
}

#[test]
fn the_compositors_line() {
    let t = Times { battery: Some(600), plugged: None };
    assert_eq!(line(t.in_force(true), 120_000_000), "480\n");
    assert_eq!(line(t.in_force(false), 120_000_000), "1680\n", "never: still a time");
    assert_eq!(line(t.in_force(true), NO_SLEEP), "1680\n", "no sleep, whatever the times are");
    assert_eq!(line(Some(60), 120_000_000), "1\n");
}

#[test]
fn battery_or_mains() {
    let d = Folder::new("power");
    assert!(!on_battery(&d.0).unwrap(), "a desktop");
    d.write("hidpp/type", "Battery\n");
    d.write("hidpp/scope", "Device\n");
    assert!(!on_battery(&d.0).unwrap(), "a mouse's battery");
    d.write("BAT0/type", "Battery\n");
    assert!(on_battery(&d.0).unwrap());
    d.write("AC/type", "Mains\n");
    d.write("AC/online", "0\n");
    assert!(on_battery(&d.0).unwrap());
    d.write("ucsi/type", "USB\n");
    d.write("ucsi/online", "1\n");
    assert!(!on_battery(&d.0).unwrap());
    d.write("ucsi/scope", "Device\n");
    assert!(on_battery(&d.0).unwrap(), "a device's supply of any kind");
    fs::create_dir_all(d.0.join("broken/type")).unwrap();
    assert!(on_battery(&d.0).is_err(), "what cannot be read is not guessed");
}

#[test]
fn what_may_be_set() {
    let set = Stored::called(Some(600), Some(0)).unwrap();
    assert_eq!(set.file(), "battery=600\nplugged=never\n");
    assert_eq!(Stored::parse(&set.file()), Some(set));
    let one = Stored::called(None, Some(86_400)).unwrap();
    assert_eq!(one.file(), "plugged=86400\n");
    assert_eq!(set.with(one).file(), "battery=600\nplugged=86400\n");
    assert!(Stored::called(Some(180), None).is_some());
    for (battery, plugged) in [(None, None), (Some(0), None), (Some(179), Some(600)), (Some(600), Some(179)), (None, Some(86_401))] {
        assert_eq!(Stored::called(battery, plugged), None, "{battery:?} {plugged:?}");
    }
}
