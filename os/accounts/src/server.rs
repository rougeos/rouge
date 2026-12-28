//! The service: one request per connection on a root-only Unix socket, as
//! one line of JSON each way. Requests for the same user are served one at a
//! time; creating, wiping and changing administrators are serialized with
//! each other, so the last-administrator rule (D131) cannot be raced.

use crate::dbus;
use crate::homed::{self, Home};
use crate::mounts;
use crate::procs;
use crate::util::{self, RUN_DIR};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::io::{BufRead, BufReader, Write};
use std::os::unix::fs::PermissionsExt;
use std::os::unix::net::{UnixListener, UnixStream};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Instant;

pub const SOCKET: &str = "/run/rouge/accounts/socket";
/// An empty skeleton: homed copies it into a new folder's root, and the
/// image's /etc/skel holds shell dot-files that D25 does not allow there.
const SKEL: &str = "/usr/lib/rouge/skel";
const DEFAULT_SIZE: &str = "2G";
/// What the root of a folder may hold: the three folders (D25) and homed's
/// two entries (D114).
const ROOT_ALLOWED: [&str; 5] = [".identity", ".identity-blob", "apps", "config", "user"];

type R = Result<Value, String>;

fn user_lock(name: &str) -> Arc<Mutex<()>> {
    static LOCKS: OnceLock<Mutex<HashMap<String, Arc<Mutex<()>>>>> = OnceLock::new();
    let m = LOCKS.get_or_init(|| Mutex::new(HashMap::new()));
    let mut g = m.lock().unwrap_or_else(|e| e.into_inner());
    g.entry(name.to_string()).or_default().clone()
}

fn admin_lock() -> &'static Mutex<()> {
    static L: Mutex<()> = Mutex::new(());
    &L
}

fn s<'a>(req: &'a Value, key: &str) -> Option<&'a str> {
    req.get(key).and_then(Value::as_str)
}

fn need<'a>(req: &'a Value, key: &str) -> Result<&'a str, String> {
    s(req, key).filter(|v| !v.is_empty()).ok_or_else(|| format!("missing \"{key}\""))
}

fn user_of(req: &Value) -> Result<&str, String> {
    let u = need(req, "user")?;
    if !util::valid_name(u) {
        return Err(format!("not a valid user name: {u:?}"));
    }
    Ok(u)
}

fn admins() -> Result<Vec<String>, String> {
    let mut v = Vec::new();
    for (name, _) in homed::list()? {
        if let Ok(h) = homed::inspect(&name) {
            if h.admin() {
                v.push(name);
            }
        }
    }
    Ok(v)
}

/// Lock a signed-in user's root, logging the end of the window.
fn relock(h: &Home, op: &str) -> Result<(), String> {
    // Never while homed is still writing (see settle).
    settle(&h.name)?;
    let r = mounts::lock(&h.dir());
    util::window(&h.name, "close", op);
    r
}

/// Run a record change (password, real name, groups) on a home, lifting the
/// lock around it if the user is signed in.
fn record_change(name: &str, op: &str, args: &[&str], env: &[(&str, &str)]) -> R {
    record_change_with(name, op, |active| {
        // A folder that is closed cannot take the new record without its
        // owner's password; --offline changes the machine's copy, and homed
        // writes it into the folder at the next sign-in.
        let mut a: Vec<&str> = args.to_vec();
        if !active && !env.iter().any(|(k, _)| *k == "PASSWORD") {
            a.push("--offline");
        }
        homed::call(op, &a, env).map(|_| ())
    })
}

fn record_change_with(name: &str, op: &str, f: impl FnOnce(bool) -> Result<(), String>) -> R {
    let h = homed::inspect(name)?;
    let active = h.active();
    if !active {
        clear_stale(&h);
    }
    if active {
        util::window(name, "open", op);
        if let Err(e) = mounts::open_root(&h.dir()) {
            let _ = relock(&h, op);
            return Err(e);
        }
    }
    let t0 = Instant::now();
    let r = f(active);
    let secs = t0.elapsed().as_secs_f64();
    if active {
        let l = relock(&h, op);
        r?;
        l?;
    } else {
        r?;
    }
    Ok(json!({"seconds": secs, "signed_in": active}))
}

fn op_create(req: &Value) -> R {
    let name = user_of(req)?;
    let pw = need(req, "password")?;
    let _a = admin_lock().lock().unwrap_or_else(|e| e.into_inner());
    let ul = user_lock(name);
    let _u = ul.lock().unwrap_or_else(|e| e.into_inner());
    if homed::exists(name)? {
        return Err(format!("{name} already exists"));
    }
    let t0 = Instant::now();
    let size = format!("--disk-size={}", s(req, "size").unwrap_or(DEFAULT_SIZE));
    let skel = format!("--skel={SKEL}");
    let real = format!("--real-name={}", s(req, "real_name").unwrap_or(name));
    // Folder images are allocated in full and stay so (--luks-discard=no
    // --luks-offline-discard=no). Sparse images (--luks-discard=yes, as in
    // the proof) let a full partition make the folder's file system fail
    // during a password change, after homed had replaced the key slots,
    // and locked the user out (spec 23 section 6.6). Full-size images with
    // homed's default offline discard (space given back at sign-out, taken
    // again at sign-in) lose about 256 MiB of the partition at every
    // sign-in that writes data, which btrfs never gets back (section 6.7).
    let mut args = vec![
        "create", name, "--storage=luks", "--fs-type=btrfs", &size, "--auto-resize-mode=off",
        "--enforce-password-policy=no", "--luks-discard=no", "--luks-offline-discard=no", &skel, &real,
    ];
    if req.get("admin").and_then(Value::as_bool).unwrap_or(false) {
        args.push("--member-of=wheel");
    }
    let want_rk = req.get("recovery_key").and_then(Value::as_bool).unwrap_or(false);
    if want_rk {
        args.push("--recovery-key=yes");
    }
    let o = homed::call("create", &args, &[("NEWPASSWORD", pw)])?;
    let recovery = if want_rk { homed::find_recovery_key(&o.text()) } else { None };
    let created_s = t0.elapsed().as_secs_f64();

    // Lay out the three folders as subvolumes, inside the opened folder.
    util::window(name, "open", "create");
    let r = layout(name, pw);
    util::window(name, "close", "create");
    let (uid, root) = r?;
    Ok(json!({"user": name, "uid": uid, "root": root, "recovery_key": recovery,
              "create_seconds": created_s, "seconds": t0.elapsed().as_secs_f64()}))
}

fn layout(name: &str, pw: &str) -> Result<(u32, Vec<String>), String> {
    let h = homed::inspect(name)?;
    if !h.active() {
        dbus::home1("ActivateHome", &[name, &dbus::secret(&[pw])]).map_err(|e| format!("activate (create): {e}"))?;
    }
    let h = homed::inspect(name)?;
    let dir = h.dir();
    let res = (|| -> Result<Vec<String>, String> {
        for d in mounts::FOLDERS {
            let p = format!("{dir}/{d}");
            if !std::path::Path::new(&p).exists() {
                util::must("btrfs", &["-q", "subvolume", "create", &p])?;
            }
            std::os::unix::fs::chown(&p, Some(h.uid), Some(h.gid)).map_err(|e| format!("chown {p}: {e}"))?;
            std::fs::set_permissions(&p, std::fs::Permissions::from_mode(0o700)).map_err(|e| format!("chmod {p}: {e}"))?;
        }
        // git uses $XDG_CONFIG_HOME/git/config only if it exists (spec 04
        // section 9.3); the XDG folders live in config/xdg.
        for d in ["config/xdg", "config/xdg/config", "config/xdg/config/git", "config/xdg/data", "config/xdg/state"] {
            let p = format!("{dir}/{d}");
            std::fs::create_dir_all(&p).map_err(|e| format!("mkdir {p}: {e}"))?;
            std::os::unix::fs::chown(&p, Some(h.uid), Some(h.gid)).map_err(|e| format!("chown {p}: {e}"))?;
        }
        let git = format!("{dir}/config/xdg/config/git/config");
        std::fs::write(&git, b"").map_err(|e| format!("{git}: {e}"))?;
        std::os::unix::fs::chown(&git, Some(h.uid), Some(h.gid)).map_err(|e| format!("chown {git}: {e}"))?;
        util::must("sync", &["-f", &dir])?;
        let root = mounts::root_entries(&dir);
        if let Some(x) = root.iter().find(|e| !ROOT_ALLOWED.contains(&e.as_str())) {
            return Err(format!("unexpected entry {x:?} in the root of {dir}: {root:?}"));
        }
        Ok(root)
    })();
    let d = homed::call("deactivate (create)", &["deactivate", name], &[]);
    let root = res?;
    d?;
    Ok((h.uid, root))
}

fn op_signin(req: &Value) -> R {
    let name = user_of(req)?;
    let pw = need(req, "password")?;
    let ul = user_lock(name);
    let _u = ul.lock().unwrap_or_else(|e| e.into_inner());
    let t0 = Instant::now();
    let h = homed::inspect(name)?;
    if h.active() {
        // Already open (another session of the same user): the password is
        // still checked, against the record. homed's check reads the folder's
        // record but writes nothing into the root, so the lock stays on.
        dbus::home1("AuthenticateHome", &[name, &dbus::secret(&[pw])]).map_err(|e| format!("authenticate: {e}"))?;
        if !mounts::locked(&h.dir()) {
            util::window(name, "open", "signin-relock");
            relock(&h, "signin-relock")?;
        }
        return Ok(json!({"already": true, "seconds": t0.elapsed().as_secs_f64()}));
    }
    let cleared = clear_stale(&h);
    util::window(name, "open", "signin");
    let r = dbus::home1("ActivateHome", &[name, &dbus::secret(&[pw])]).map(|_| ()).map_err(|e| format!("activate: {e}"));
    let activated_s = t0.elapsed().as_secs_f64();
    if let Err(e) = r {
        // A failed activation may still have left the folder mounted.
        if homed::inspect(name).map(|h| h.active()).unwrap_or(false) {
            let _ = relock(&h, "signin");
        } else {
            util::window(name, "close", "signin");
        }
        return Err(e);
    }
    relock(&h, "signin")?;
    Ok(json!({"already": false, "activate_seconds": activated_s, "seconds": t0.elapsed().as_secs_f64(), "cleared": cleared}))
}

/// What a killed homework leaves behind: homed has restarted and calls the
/// folder inactive or dirty, but the folder's encrypted device (and its
/// loop device, and any mount of it) is still there, and homed refuses to
/// open the folder again ("Device mapper device ... already exists"). The
/// user is signed out, so nothing uses them: they are taken down. Only in
/// those two states, never while homed has an operation running.
fn clear_stale(h: &Home) -> Option<String> {
    if !matches!(h.state.as_str(), "inactive" | "dirty") {
        return None;
    }
    let dm = format!("home-{}", h.name);
    let dev = format!("/dev/mapper/{dm}");
    let points = mounts::points_of_source(&dev);
    let has_dm = std::path::Path::new(&dev).exists();
    if !has_dm && points.is_empty() {
        return None;
    }
    let mut done = Vec::new();
    for p in &points {
        let r = util::run("umount", &[p], &[], std::time::Duration::from_secs(30))
            .and_then(|o| if o.code == 0 { Ok(()) } else { Err(o.text()) });
        if r.is_err() {
            let _ = util::run("umount", &["-l", p], &[], std::time::Duration::from_secs(30));
        }
        done.push(format!("unmounted {p}"));
    }
    if has_dm {
        let r = util::run("cryptsetup", &["close", &dm], &[], std::time::Duration::from_secs(60));
        done.push(format!("closed {dm}: {}", r.map(|o| if o.code == 0 { "ok".to_string() } else { o.text() }).unwrap_or_else(|e| e)));
    }
    if !h.image.is_empty() {
        if let Ok(o) = util::run("losetup", &["-j", &h.image], &[], std::time::Duration::from_secs(10)) {
            for line in o.stdout.lines() {
                if let Some(loopdev) = line.split(':').next() {
                    let _ = util::run("losetup", &["-d", loopdev], &[], std::time::Duration::from_secs(10));
                    done.push(format!("detached {loopdev}"));
                }
            }
        }
    }
    let msg = format!("{}: cleared what a stopped homed operation left ({})", h.name, done.join(", "));
    rouge_peer::log!("{msg}");
    Some(msg)
}

/// Sign out: end the user's programs, remove the lock, close the folder.
/// The caller holds the user's lock.
fn signout_locked(name: &str) -> R {
    let t0 = Instant::now();
    let h = homed::inspect(name)?;
    if !h.active() && !mounts::is_mounted(&h.dir()) {
        let cleared = clear_stale(&h);
        return Ok(json!({"already": true, "state": h.state, "cleared": cleared}));
    }
    let signalled = procs::end_programs(procs::Ids { uid: h.uid, sub: None })?;
    let ended_s = t0.elapsed().as_secs_f64();
    let t1 = Instant::now();
    util::window(name, "open", "signout");
    if let Err(e) = mounts::release(&h.dir()) {
        let _ = relock(&h, "signout");
        return Err(e);
    }
    let r = homed::call("deactivate", &["deactivate", name], &[]);
    let after = homed::inspect(name);
    let still = after.as_ref().map(|h| h.active()).unwrap_or(false) || mounts::is_mounted(&h.dir());
    if still {
        let _ = relock(&h, "signout");
        r?;
        return Err(format!("{name} is still open after deactivate"));
    }
    util::window(name, "close", "signout");
    r?;
    let dm = std::path::Path::new(&format!("/dev/mapper/home-{name}")).exists();
    if dm {
        return Err(format!("{name}: the encrypted device is still open after sign-out"));
    }
    Ok(json!({"already": false, "end_programs_seconds": ended_s, "processes_signalled": signalled,
              "deactivate_seconds": t1.elapsed().as_secs_f64(), "seconds": t0.elapsed().as_secs_f64(),
              "state": after.map(|h| h.state).unwrap_or_default()}))
}

fn op_signout(req: &Value) -> R {
    let name = user_of(req)?;
    let ul = user_lock(name);
    let _u = ul.lock().unwrap_or_else(|e| e.into_inner());
    signout_locked(name)
}

/// Sign every signed-in user out (the service's stop, at shutdown).
fn op_signout_all(_req: &Value) -> R {
    let mut out = Vec::new();
    let mut failed = Vec::new();
    for (name, _) in homed::list()? {
        let ul = user_lock(&name);
        let _u = ul.lock().unwrap_or_else(|e| e.into_inner());
        match signout_locked(&name) {
            Ok(v) if v["already"] == json!(true) => {}
            Ok(_) => out.push(name),
            Err(e) => failed.push(format!("{name}: {e}")),
        }
    }
    if !failed.is_empty() {
        return Err(format!("could not sign out: {failed:?} (signed out: {out:?})"));
    }
    Ok(json!({"signed_out": out}))
}

fn op_passwd(req: &Value) -> R {
    let name = user_of(req)?;
    let old = need(req, "password")?;
    let new = need(req, "new_password")?;
    let ul = user_lock(name);
    let _u = ul.lock().unwrap_or_else(|e| e.into_inner());
    // homed rebuilds every LUKS keyslot from plaintext secrets, so it needs
    // the current password and, if the account has one, the recovery key.
    let rk = s(req, "recovery_key").unwrap_or("");
    let old_secret = if rk.is_empty() { dbus::secret(&[old]) } else { dbus::secret(&[old, rk]) };
    let new_secret = dbus::secret(&[new]);
    record_change_with(name, "passwd", |_| {
        dbus::home1("ChangePasswordHome", &[name, &new_secret, &old_secret]).map(|_| ()).map_err(|e| format!("passwd: {e}"))
    })
}

fn op_update(req: &Value) -> R {
    let name = user_of(req)?;
    let real = format!("--real-name={}", need(req, "real_name")?);
    let ul = user_lock(name);
    let _u = ul.lock().unwrap_or_else(|e| e.into_inner());
    let pw = s(req, "password").unwrap_or("");
    let env: Vec<(&str, &str)> = if pw.is_empty() { vec![] } else { vec![("PASSWORD", pw)] };
    record_change(name, "update", &["update", name, &real], &env)
}

fn op_admin(req: &Value) -> R {
    let name = user_of(req)?;
    let on = req.get("admin").and_then(Value::as_bool).ok_or("missing \"admin\" (true or false)")?;
    let _a = admin_lock().lock().unwrap_or_else(|e| e.into_inner());
    let ul = user_lock(name);
    let _u = ul.lock().unwrap_or_else(|e| e.into_inner());
    let h = homed::inspect(name)?;
    if h.admin() == on {
        return Ok(json!({"changed": false, "admin": on}));
    }
    if !on && admins()?.len() <= 1 {
        return Err(format!("{name} is the last administrator; make another account an administrator first (D131)"));
    }
    let mut groups: Vec<String> = h.member_of.iter().filter(|g| *g != "wheel").cloned().collect();
    if on {
        groups.push("wheel".to_string());
    }
    let list = format!("--member-of={}", groups.join(","));
    let pw = s(req, "password").unwrap_or("");
    let env: Vec<(&str, &str)> = if pw.is_empty() { vec![] } else { vec![("PASSWORD", pw)] };
    // An empty --member-of= resets the list; the second sets the new one.
    let mut args = vec!["update", name, "--member-of="];
    if !groups.is_empty() {
        args.push(&list);
    }
    let mut v = record_change(name, "admin", &args, &env)?;
    v["changed"] = json!(true);
    v["admin"] = json!(on);
    Ok(v)
}

fn op_wipe(req: &Value) -> R {
    let name = user_of(req)?;
    let _a = admin_lock().lock().unwrap_or_else(|e| e.into_inner());
    let ul = user_lock(name);
    let _u = ul.lock().unwrap_or_else(|e| e.into_inner());
    let h = homed::inspect(name)?;
    if h.admin() && admins()?.len() <= 1 {
        return Err(format!("{name} is the last administrator and cannot be wiped until another account is an administrator (D131)"));
    }
    let t0 = Instant::now();
    if h.active() || mounts::is_mounted(&h.dir()) {
        signout_locked(name)?;
    }
    // Erase every keyslot of the folder before homed removes it, so the
    // data cannot be opened again even if the file's blocks survive
    // (spec 04 section 10).
    let erased = erase_keyslots(&h.image)?;
    homed::call("remove", &["remove", name], &[])?;
    let left: Vec<String> = [
        h.image.clone(),
        format!("/var/lib/systemd/home/{name}.identity"),
        format!("/var/cache/systemd/home/{name}"),
        format!("/dev/mapper/home-{name}"),
    ]
    .into_iter()
    .filter(|p| std::path::Path::new(p).exists())
    .collect();
    if !left.is_empty() || homed::exists(name)? {
        return Err(format!("{name}: still present after removal: {left:?}"));
    }
    Ok(json!({"erased_keyslots": erased, "seconds": t0.elapsed().as_secs_f64()}))
}

fn erase_keyslots(image: &str) -> Result<bool, String> {
    if !std::path::Path::new(image).exists() {
        return Ok(false);
    }
    let dev = util::must("losetup", &["--find", "--show", "--partscan", image])?.trim().to_string();
    let r = (|| -> Result<bool, String> {
        let _ = util::run("udevadm", &["settle"], &[], std::time::Duration::from_secs(10));
        let part = format!("{dev}p1");
        let target = if std::path::Path::new(&part).exists() { part } else { dev.clone() };
        util::must("cryptsetup", &["luksErase", "-q", &target])?;
        Ok(true)
    })();
    let _ = util::must("losetup", &["-d", &dev]);
    r
}

fn op_status(req: &Value) -> R {
    let name = user_of(req)?;
    let h = homed::inspect(name)?;
    let dir = h.dir();
    Ok(json!({"user": name, "state": h.state, "uid": h.uid, "admin": h.admin(), "real_name": h.real_name,
              "mounted": mounts::is_mounted(&dir), "locked": mounts::locked(&dir),
              "dm_open": std::path::Path::new(&format!("/dev/mapper/home-{name}")).exists(),
              "image": h.image, "root": if mounts::is_mounted(&dir) { json!(mounts::root_entries(&dir)) } else { json!(null) }}))
}

fn op_list(_req: &Value) -> R {
    let mut v = Vec::new();
    for (name, state) in homed::list()? {
        let (admin, real) = homed::inspect(&name).map(|h| (h.admin(), h.real_name)).unwrap_or((false, String::new()));
        v.push(json!({"user": name, "state": state, "admin": admin, "real_name": real}));
    }
    Ok(json!({"users": v}))
}

/// homed's states in which no operation of its own is running.
fn settled(state: &str) -> bool {
    matches!(state, "inactive" | "dirty" | "active" | "lingering" | "locked" | "absent" | "unfixated")
}

/// Wait until homed has finished whatever it is doing on this folder. A
/// service that restarts while homed changes a record (a password, say)
/// must not lock the root before homed has written the record into it: the
/// write would fail and leave the key slots and the record disagreeing.
fn settle(name: &str) -> Result<Home, String> {
    let t0 = Instant::now();
    loop {
        let h = homed::inspect(name)?;
        if settled(&h.state) {
            return Ok(h);
        }
        if t0.elapsed() > std::time::Duration::from_secs(900) {
            return Err(format!("{name}: homed still in state {} after 15 minutes", h.state));
        }
        std::thread::sleep(std::time::Duration::from_millis(200));
    }
}

/// Bring the machine to a known state after the service (re)starts: every
/// signed-in folder locked, once homed has finished any operation on it;
/// every folder image on disk known to homed.
fn reconcile() -> R {
    let mut done = Vec::new();
    let listed = homed::list()?;
    for (name, state) in &listed {
        let ul = user_lock(name);
        let _u = ul.lock().unwrap_or_else(|e| e.into_inner());
        if let Ok(h) = settle(name) {
            if let Some(m) = clear_stale(&h) {
                done.push(m);
            }
            if (h.active() || mounts::is_mounted(&h.dir())) && !mounts::locked(&h.dir()) {
                util::window(name, "open", "reconcile");
                match relock(&h, "reconcile") {
                    Ok(()) => done.push(format!("{name}: locked ({state})")),
                    Err(e) => done.push(format!("{name}: could not lock: {e}")),
                }
            }
        }
    }
    // Folders whose machine-side record is gone (account cards emptied, or
    // a folder moved in): homed is asked to take each one back in from the
    // folder alone.
    // homed itself lists every image it finds in /home, as "unfixated" when
    // it has no record for it; it fixes the record from the folder at the
    // first sign-in. Only images it does not list at all are adopted.
    let known: Vec<&str> = listed.iter().map(|(n, _)| n.as_str()).collect();
    if let Ok(rd) = std::fs::read_dir("/home") {
        let mut images: Vec<String> = rd
            .filter_map(|e| e.ok())
            .filter_map(|e| e.file_name().to_str().map(String::from))
            .filter(|n| n.ends_with(".home"))
            .collect();
        images.sort();
        for img in images {
            let name = img.trim_end_matches(".home").to_string();
            if !util::valid_name(&name) || known.contains(&name.as_str()) {
                continue;
            }
            let path = format!("/home/{img}");
            match homed::call("adopt", &["adopt", &path], &[]) {
                Ok(_) => done.push(format!("{name}: adopted from {path}")),
                Err(e) => done.push(format!("{name}: adopt failed: {e}")),
            }
        }
    }
    Ok(json!({"actions": done}))
}

fn dispatch(req: &Value) -> R {
    match s(req, "op").unwrap_or("") {
        "create" => op_create(req),
        "signin" => op_signin(req),
        "signout" => op_signout(req),
        "signout-all" => op_signout_all(req),
        "passwd" => op_passwd(req),
        "update" => op_update(req),
        "admin" => op_admin(req),
        "wipe" => op_wipe(req),
        "status" => op_status(req),
        "list" => op_list(req),
        "reconcile" => reconcile(),
        "ping" => Ok(json!({"pid": std::process::id()})),
        other => Err(format!("unknown op {other:?}")),
    }
}

fn serve_one(stream: UnixStream) {
    let mut line = String::new();
    let mut reader = BufReader::new(match stream.try_clone() {
        Ok(s) => s,
        Err(_) => return,
    });
    if reader.read_line(&mut line).is_err() {
        return;
    }
    let t0 = Instant::now();
    let started = util::now_ns();
    let (resp, op, user) = match serde_json::from_str::<Value>(line.trim()) {
        Ok(req) => {
            let op = s(&req, "op").unwrap_or("").to_string();
            let user = s(&req, "user").unwrap_or("").to_string();
            util::log_line("ops.log", &json!({"t": started.to_string(), "event": "start", "op": op, "user": user}).to_string());
            let r = match dispatch(&req) {
                Ok(mut v) => {
                    v["ok"] = json!(true);
                    v
                }
                Err(e) => json!({"ok": false, "error": e}),
            };
            (r, op, user)
        }
        Err(e) => (json!({"ok": false, "error": format!("bad request: {e}")}), String::new(), String::new()),
    };
    let mut log = json!({"t": util::now_ns().to_string(), "started": started.to_string(), "event": "end", "op": op,
                         "user": user, "ok": resp["ok"], "seconds": t0.elapsed().as_secs_f64()});
    if let Some(e) = resp.get("error") {
        log["error"] = e.clone();
        rouge_peer::log!("{op} {user}: {e}");
    }
    util::log_line("ops.log", &log.to_string());
    let mut w = stream;
    let _ = writeln!(w, "{resp}");
}

pub fn run() {
    std::fs::create_dir_all(RUN_DIR).expect("run directory");
    let _ = std::fs::set_permissions("/run/rouge", std::fs::Permissions::from_mode(0o755));
    let _ = std::fs::set_permissions(RUN_DIR, std::fs::Permissions::from_mode(0o700));
    let _ = std::fs::remove_file(SOCKET);
    // Reconcile before accepting requests, so no request sees a half state.
    match reconcile() {
        Ok(v) => {
            util::log_line("ops.log", &json!({"t": util::now_ns().to_string(), "event": "reconcile", "result": v}).to_string());
            rouge_peer::log!("reconciled: {v}");
        }
        Err(e) => rouge_peer::log!("reconcile failed: {e}"),
    }
    let listener = UnixListener::bind(SOCKET).expect("bind socket");
    std::fs::set_permissions(SOCKET, std::fs::Permissions::from_mode(0o600)).expect("socket mode");
    rouge_peer::log!("listening on {SOCKET}");
    for stream in listener.incoming().flatten() {
        std::thread::spawn(move || serve_one(stream));
    }
}
