//! Running programs with a time limit, timestamps and append-only logs.

use std::fs::OpenOptions;
use std::io::{Read, Write};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

pub const RUN_DIR: &str = "/run/rouge/accounts";
/// The service's socket, root-only.
pub const SOCKET: &str = "/run/rouge/accounts/socket";

pub struct Out {
    pub code: i32,
    pub stdout: String,
    pub stderr: String,
}

impl Out {
    pub fn text(&self) -> String {
        format!("{}{}", self.stdout, self.stderr).trim().to_string()
    }
}

/// Run `prog args`, with `env` added (PASSWORD and NEWPASSWORD are never
/// inherited), and kill it after `timeout`. Its time counts under its name
/// (`slow::timed`), so that is one written in the code.
pub fn run(prog: &'static str, args: &[&str], env: &[(&str, &str)], timeout: Duration) -> Result<Out, String> {
    crate::slow::timed(prog, || run_now(prog, args, env, timeout))
}

fn run_now(prog: &str, args: &[&str], env: &[(&str, &str)], timeout: Duration) -> Result<Out, String> {
    let mut cmd = Command::new(program(prog)?);
    cmd.args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .env_remove("PASSWORD")
        .env_remove("NEWPASSWORD")
        .env("SYSTEMD_COLORS", "0")
        .env("SYSTEMD_PAGER", "");
    for (k, v) in env {
        cmd.env(k, v);
    }
    let mut child = cmd.spawn().map_err(|e| format!("{prog}: {e}"))?;
    let mut so = child.stdout.take().expect("stdout");
    let mut se = child.stderr.take().expect("stderr");
    let t1 = std::thread::spawn(move || {
        let mut s = String::new();
        let _ = so.read_to_string(&mut s);
        s
    });
    let t2 = std::thread::spawn(move || {
        let mut s = String::new();
        let _ = se.read_to_string(&mut s);
        s
    });
    let start = Instant::now();
    let status = loop {
        match child.try_wait() {
            Ok(Some(st)) => break st,
            Ok(None) => {
                if start.elapsed() > timeout {
                    let _ = child.kill();
                    let _ = child.wait();
                    return Err(format!("{prog} {}: no answer after {} s, killed", args.join(" "), timeout.as_secs()));
                }
                std::thread::sleep(Duration::from_millis(20));
            }
            Err(e) => return Err(format!("{prog}: {e}")),
        }
    };
    Ok(Out {
        code: status.code().unwrap_or(-1),
        stdout: t1.join().unwrap_or_default(),
        stderr: t2.join().unwrap_or_default(),
    })
}

/// Run a program that must succeed; its output is the error otherwise.
pub fn must(prog: &'static str, args: &[&str]) -> Result<String, String> {
    let o = run(prog, args, &[], Duration::from_secs(120))?;
    if o.code != 0 {
        return Err(format!("{prog} {}: exit {}: {}", args.join(" "), o.code, o.text()));
    }
    Ok(o.stdout)
}

pub fn now_ns() -> u128 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0)
}

/// The most a log takes before it begins anew. It is in memory, and a person's
/// programs can make the service write to it (ask.rs).
const LOG_MAX: u64 = 16 << 20;

/// Append one line to a log under RUN_DIR and flush it.
pub fn log_line(file: &str, line: &str) {
    let path = format!("{RUN_DIR}/{file}");
    crate::slow::timed("writing the log", || {
        if let Ok(mut f) = OpenOptions::new().create(true).append(true).open(&path) {
            write_line(&mut f, line);
            let _ = f.sync_data();
        }
        begin_anew(&path, LOG_MAX);
    })
}

/// A log of `most` bytes or more is set aside as `<path>.old`, in the place of
/// the one set aside before it.
fn begin_anew(path: &str, most: u64) {
    static ONE: std::sync::Mutex<()> = std::sync::Mutex::new(());
    let _one = ONE.lock().unwrap_or_else(|e| e.into_inner());
    if std::fs::metadata(path).is_ok_and(|m| m.len() >= most) {
        let _ = std::fs::rename(path, format!("{path}.old"));
    }
}

/// `line` and its end in one write, so that two written at once by different
/// threads never share a line. What cannot be written is lost, and no more.
pub fn write_line(to: &mut impl Write, line: &str) {
    let _ = to.write_all(format!("{line}\n").as_bytes());
}

pub fn valid_name(name: &str) -> bool {
    let b = name.as_bytes();
    !b.is_empty()
        && b.len() <= 31
        && (b[0].is_ascii_lowercase() || b[0] == b'_')
        && b.iter().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || *c == b'_' || *c == b'-')
}

/// Overwrite a string's bytes with zeros (a secret, once used). The
/// optimizer may not drop these writes: they go through volatile stores.
/// Zero a buffer that held a secret.
pub fn zero_bytes(b: &mut [u8]) {
    for x in b.iter_mut() {
        // SAFETY: a valid, aligned byte of the buffer.
        unsafe { std::ptr::write_volatile(x, 0) };
    }
}

/// Programs the service runs, found only in the image's own directories,
/// never through PATH (security re-review finding 12).
pub fn program(prog: &str) -> Result<String, String> {
    if prog.starts_with('/') {
        return Ok(prog.to_string());
    }
    ["/usr/bin", "/usr/sbin"]
        .iter()
        .map(|d| format!("{d}/{prog}"))
        .find(|p| std::path::Path::new(p).is_file())
        .ok_or_else(|| format!("{prog}: not found in /usr/bin or /usr/sbin"))
}

pub fn zero(s: &mut String) {
    // SAFETY: zero bytes are valid UTF-8.
    for b in unsafe { s.as_bytes_mut() } {
        // SAFETY: a valid, aligned byte of the string.
        unsafe { std::ptr::write_volatile(b, 0) };
    }
}

/// Zero every secret a request or an answer carries.
pub fn scrub(v: &mut serde_json::Value) {
    for k in ["password", "new_password", "recovery_key"] {
        if let Some(serde_json::Value::String(s)) = v.get_mut(k) {
            zero(s);
        }
    }
}

/// Whether standard output goes to the journal (systemd sets JOURNAL_STREAM
/// to its device and inode), so that a secret is not printed there.
pub fn stdout_is_journal() -> bool {
    let Ok(js) = std::env::var("JOURNAL_STREAM") else { return false };
    let Some((dev, ino)) = js.split_once(':') else { return false };
    // SAFETY: fstat fills the struct.
    let mut st: libc::stat = unsafe { std::mem::zeroed() };
    if unsafe { libc::fstat(1, &mut st) } != 0 {
        return false;
    }
    dev.parse::<u64>().ok() == Some(st.st_dev) && ino.parse::<u64>().ok() == Some(st.st_ino)
}

/// `f` with `uid` as the effective user of one thread of its own: the kernel
/// keeps credentials by thread, so the other tests stay root. For root tests.
#[cfg(test)]
pub(crate) fn as_user<T: Send>(uid: u32, f: impl FnOnce() -> T + Send) -> T {
    std::thread::scope(|s| {
        s.spawn(move || {
            // The system call itself: libc's setresuid changes every thread.
            let keep = -1 as libc::c_long;
            // SAFETY: integer arguments; the change ends with the thread.
            let r = unsafe { libc::syscall(libc::SYS_setresuid, keep, uid as libc::c_long, keep) };
            assert_eq!(r, 0, "setresuid {uid}: {}", std::io::Error::last_os_error());
            f()
        })
        .join()
        .unwrap()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn entries_written_at_once_never_share_a_line() {
        let path = std::env::temp_dir().join(format!("rouge-accounts-log-{}", std::process::id()));
        let entry = "x".repeat(300);
        std::thread::scope(|s| {
            for _ in 0..8 {
                // A descriptor each, as `log_line` has.
                let mut f = OpenOptions::new().create(true).append(true).open(&path).unwrap();
                let entry = &entry;
                s.spawn(move || (0..200).for_each(|_| write_line(&mut f, entry)));
            }
        });
        let text = std::fs::read_to_string(&path).unwrap();
        let _ = std::fs::remove_file(path);
        assert_eq!(text.lines().count(), 1600);
        assert!(text.lines().all(|l| l == entry));
    }

    #[test]
    fn a_log_that_is_full_begins_anew_beside_the_one_before() {
        let path = std::env::temp_dir().join(format!("rouge-accounts-full-{}", std::process::id())).to_str().unwrap().to_string();
        let old = format!("{path}.old");
        for text in ["12345678", "abcdefgh"] {
            std::fs::write(&path, &text[1..]).unwrap();
            begin_anew(&path, 8);
            assert!(std::fs::exists(&path).unwrap(), "not full");
            std::fs::write(&path, text).unwrap();
            begin_anew(&path, 8);
            assert_eq!((std::fs::exists(&path).unwrap(), std::fs::read_to_string(&old).unwrap().as_str()), (false, text));
        }
        std::fs::remove_file(old).unwrap();
    }
}
