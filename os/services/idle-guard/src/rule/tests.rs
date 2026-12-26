// SPDX-License-Identifier: MIT
use super::*;

fn session(class: &str, kind: &str, state: &str, remote: bool) -> Session {
    Session { class: class.into(), kind: kind.into(), state: state.into(), remote }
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
    assert!(keeps_awake(&[graphical(), Session::unknown()]));
    assert!(!keeps_awake(&[graphical(), session("user", "tty", "closing", false)]));
    assert!(keeps_awake(&[session("user", "wayland", "closing", false)]));
    assert!(!keeps_awake(&[graphical(), session("background", "unspecified", "active", false)]), "cron");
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
    let (setting, image) = (d.0.join("times"), d.0.join("image"));
    let read = || Times::read(&setting, &image);
    let times = |battery, plugged| Times { battery, plugged };
    assert_eq!(read(), NEVER, "nothing anywhere");
    d.write("image/50-rouge.conf", "# D430\nbattery=600\nplugged=1800\n");
    assert_eq!(read(), times(Some(600), Some(1800)));
    d.write("image/60-test.conf", "battery=never\nplugged=never\n");
    assert_eq!(read(), NEVER, "the file that sorts last, never on battery too");
    d.write("times", "battery=300\nplugged=never\n");
    assert_eq!(read(), times(Some(300), None));
    for bad in ["", "battery=300\n", "battery=never\nplugged=600\n", "battery=0\nplugged=600\n",
                "battery=300\nplugged=600\nother=1\n", "battery=300\nbattery=300\nplugged=600\n",
                "battery=ten\nplugged=600\n", "battery=300 \nplugged=600\n"] {
        d.write("times", bad);
        assert_eq!(read(), NEVER, "{bad:?} leaves the image's");
    }
}

#[test]
fn the_compositors_line() {
    let t = Times { battery: Some(600), plugged: None };
    assert_eq!(t.wait(true, 120), "480\n");
    assert_eq!(t.wait(false, 120), "never\n");
    assert_eq!(Times { battery: Some(60), plugged: Some(60) }.wait(true, 120), "1\n");
}

#[test]
fn battery_or_mains() {
    let d = Folder::new("power");
    assert!(!on_battery(&d.0), "a desktop");
    d.write("hidpp/type", "Battery\n");
    d.write("hidpp/scope", "Device\n");
    assert!(!on_battery(&d.0), "a mouse's battery");
    d.write("BAT0/type", "Battery\n");
    assert!(on_battery(&d.0));
    d.write("AC/type", "Mains\n");
    d.write("AC/online", "0\n");
    assert!(on_battery(&d.0));
    d.write("ucsi/type", "USB\n");
    d.write("ucsi/online", "1\n");
    assert!(!on_battery(&d.0));
}

#[test]
fn what_may_be_set() {
    let set = may_be_set(600, 0).unwrap();
    assert_eq!(set, Times { battery: Some(600), plugged: None });
    assert_eq!(set.file(), "battery=600\nplugged=never\n");
    assert_eq!(Times::parse(&set.file()), Some(set));
    assert!(may_be_set(180, 86_400).is_some());
    for (battery, plugged) in [(0, 600), (179, 600), (600, 179), (600, 86_401)] {
        assert_eq!(may_be_set(battery, plugged), None, "{battery} {plugged}");
    }
}
