//! Starting a decoder in a sandbox of its own, and hearing what it says.
//!
//! Nothing here ends a decoder: the end of this process does, however it comes. bwrap asks the
//! kernel to end the sandbox with it, but only once the sandbox is made; ended from outside while it
//! makes it, it would leave a half of it behind, waiting for the other for ever. A decoder that
//! starts after this process has gone finds nobody to report to, and ends.

use std::io::{ErrorKind, PipeReader, Read};
use std::os::fd::{AsRawFd, OwnedFd, RawFd};
use std::os::unix::process::CommandExt;
use std::process::{Command, Stdio};
use std::time::Instant;

use crate::answer::{Record, Status};
use crate::confine::ONE_HEAP;
use crate::inside::{PIXELS, RECORD};
use crate::processors::ANSWERS;

const BWRAP: &str = "/usr/bin/bwrap";
/// The one name a decoder finds the file under, when it has one: the same for every file, so it
/// says nothing of the file's own name or folder.
pub const NAME: &str = "/document";
/// Where bwrap finds the file to mount at `NAME`. It closes it once it has.
const MOUNTED: RawFd = 5;

/// Why there is no picture: the word, and what a log should say.
pub type Refusal = (Status, String);

/// Whether a decoder may find the file under `NAME`: one that bwrap can mount, so no memory file
/// sealed against writing and no file that has left its folder. `seals` is what F_GET_SEALS says
/// of it, `links` how many names it has.
pub fn may_have_a_name(seals: i32, links: u64) -> bool {
    let sealed = libc::F_SEAL_WRITE | libc::F_SEAL_GROW | libc::F_SEAL_SHRINK;
    links > 0 && (seals < 0 || seals & sealed != sealed)
}

pub struct Sandbox {
    /// The folder of the decoders.
    pub folder: String,
    pub in_flatpak: bool,
    pub deadline: Instant,
}

impl Sandbox {
    /// `named`: the file, open as number `MOUNTED`, is also mounted at `NAME`, read only.
    fn command(&self, decoder: &str, named: bool) -> Command {
        let program = format!("{}/{decoder}", self.folder);
        let environment = [("LANG", "C.UTF-8"), ONE_HEAP, ("LD_PRELOAD", &format!("{}/{ANSWERS}", self.folder))];
        if self.in_flatpak {
            // Flatpak's sandbox is around this process, and the decoder adds Landlock's rules.
            let mut c = Command::new(program);
            c.env_clear().envs(environment).current_dir("/");
            return c;
        }
        let mut c = Command::new(BWRAP);
        c.args(["--unshare-all", "--unshare-user", "--disable-userns", "--die-with-parent", "--new-session"]);
        c.args(["--clearenv", "--chdir", "/"]);
        for (name, value) in environment {
            c.args(["--setenv", name, value]);
        }
        c.args(["--ro-bind", "/usr", "/usr", "--ro-bind-try", "/etc/ld.so.cache", "/etc/ld.so.cache"]);
        for link in ["/bin", "/sbin", "/lib", "/lib64"] {
            if let Some(to) = std::fs::read_link(link).ok().and_then(|to| to.into_os_string().into_string().ok()) {
                c.args(["--symlink", &to, link]);
            }
        }
        if decoder != "jpeg" {
            // The fonts' configuration, and a small room for the library's.
            c.args(["--ro-bind-try", "/etc/fonts", "/etc/fonts", "--size", "1048576", "--tmpfs", "/tmp"]);
        }
        if named {
            // From the open file, never from a path: a file put in its place since is not read.
            c.args(["--ro-bind-fd", &MOUNTED.to_string(), NAME]);
        }
        // bwrap makes `/` and `/dev` as file systems in memory. Left open, they would be a way to
        // use more of it than a decoder may.
        c.args(["--dev", "/dev", "--remount-ro", "/dev", "--remount-ro", "/", "--", &program]);
        c
    }

    /// Runs a decoder on the file. `pixels`: the memory file it may write to. `caller`: the
    /// output, whose other end closes when the caller has gone.
    ///
    /// With `named`, a decoder reads the file at `NAME`; where it cannot be mounted there (some
    /// file systems), it reads it as a stream instead.
    ///
    /// The numbers 3, 4 and 5 must be taken in this process, so that nothing the start itself needs
    /// is there (main.rs, `prepare`).
    pub fn run(&self, decoder: &str, args: &[String], file: &OwnedFd, named: bool, pixels: &OwnedFd, caller: RawFd) -> Result<Record, Refusal> {
        match self.start(decoder, args, file, named && !self.in_flatpak, pixels, caller) {
            Err((Status::CannotConfine, _)) if named => self.start(decoder, args, file, false, pixels, caller),
            other => other,
        }
    }

    fn start(&self, decoder: &str, args: &[String], file: &OwnedFd, named: bool, pixels: &OwnedFd, caller: RawFd) -> Result<Record, Refusal> {
        let broken = |e: std::io::Error| (Status::CannotConfine, format!("starting the decoder: {e}"));
        let (mut record, record_in) = std::io::pipe().map_err(broken)?;
        let (errors, errors_in) = std::io::pipe().map_err(broken)?;
        let mut command = self.command(decoder, named);
        command.args(args).stdout(Stdio::null()).stderr(errors_in);
        let mounted = if named { MOUNTED } else { 0 };
        let passed = [(file.as_raw_fd(), 0), (file.as_raw_fd(), mounted), (pixels.as_raw_fd(), PIXELS), (record_in.as_raw_fd(), RECORD)];
        let (helper, in_flatpak) = (std::process::id() as i32, self.in_flatpak);
        unsafe {
            command.pre_exec(move || {
                // Beside the errors, these alone go on: all others close as the program starts.
                for (from, to) in passed {
                    if libc::dup2(from, to) < 0 {
                        return Err(std::io::Error::last_os_error());
                    }
                }
                libc::signal(libc::SIGPIPE, libc::SIG_DFL);
                // bwrap asks for this itself, when it can. In a Flatpak there is none.
                if in_flatpak {
                    libc::prctl(libc::PR_SET_PDEATHSIG, libc::SIGKILL as usize, 0usize, 0usize, 0usize);
                    if libc::getppid() != helper {
                        libc::_exit(1);
                    }
                }
                Ok(())
            });
        }
        command.spawn().map_err(broken)?;
        // This process's copies of the ends the decoder writes to.
        drop((command, record_in));

        let mut errors = Errors::new(errors);
        let mut said = Vec::new();
        while said.len() < 1 + Record::SIZE {
            let left = self.deadline.saturating_duration_since(Instant::now());
            if left.is_zero() {
                return Err((Status::OutOfTime, "it took too long".into()));
            }
            let mut wait = [(record.as_raw_fd(), libc::POLLIN), (errors.fd(), libc::POLLIN), (caller, 0)]
                .map(|(fd, events)| libc::pollfd { fd, events, revents: 0 });
            unsafe { libc::poll(wait.as_mut_ptr(), 3, left.as_millis() as i32 + 1) };
            if wait[2].revents != 0 {
                return Err((Status::Failed, "the caller has gone".into()));
            }
            if wait[1].revents != 0 {
                errors.read();
            }
            if wait[0].revents != 0 {
                let mut some = [0; 1 + Record::SIZE];
                match record.read(&mut some[said.len()..]) {
                    Ok(n) if n > 0 => said.extend_from_slice(&some[said.len()..][..n]),
                    Err(e) if e.kind() == ErrorKind::Interrupted => {}
                    // It ended early. Before its first byte, it never was confined.
                    _ if said.is_empty() => return Err((Status::CannotConfine, errors.text())),
                    _ => {
                        let text = errors.text();
                        // Rust's own words when there is no memory left.
                        let memory = text.contains("memory allocation of");
                        let status = if memory { Status::TooLarge } else { Status::Failed };
                        return Err((status, format!("the decoder ended early. {text}")));
                    }
                }
            }
        }
        match Record::from_bytes(said[1..].try_into().unwrap()) {
            Some(r) if said[0] == Record::CONFINED => match r.status {
                Status::Ok | Status::TryLibrary | Status::NoSuchPage => Ok(r),
                Status::Damaged | Status::TooLarge | Status::Locked | Status::Failed => Err((r.status, errors.text())),
                // The others are the helper's own words.
                other => Err((Status::Failed, format!("the decoder says {other:?}. {}", errors.text()))),
            },
            _ => Err((Status::Failed, "the decoder's record makes no sense".into())),
        }
    }
}

/// What the decoder writes to standard error: the last of it is kept for `detail`. All of it is
/// read, so that writing it never holds the decoder up.
struct Errors {
    pipe: Option<PipeReader>,
    text: Vec<u8>,
}

impl Errors {
    const KEPT: usize = 400;

    fn new(pipe: PipeReader) -> Errors {
        unsafe { libc::fcntl(pipe.as_raw_fd(), libc::F_SETFL, libc::O_NONBLOCK) };
        Errors { pipe: Some(pipe), text: Vec::new() }
    }

    /// For `poll`, which passes over a number below 0.
    fn fd(&self) -> RawFd {
        self.pipe.as_ref().map_or(-1, |p| p.as_raw_fd())
    }

    /// Reads what is there. Whether there may be more.
    fn read(&mut self) -> bool {
        let mut some = [0; 4096];
        match self.pipe.as_mut().map(|p| p.read(&mut some)) {
            Some(Ok(n)) if n > 0 => {
                self.text.extend_from_slice(&some[..n]);
                self.text.drain(..self.text.len().saturating_sub(Self::KEPT));
                true
            }
            Some(Err(e)) if e.kind() == ErrorKind::Interrupted => true,
            Some(Err(e)) if e.kind() == ErrorKind::WouldBlock => false,
            _ => {
                self.pipe = None;
                false
            }
        }
    }

    /// The last of it. A decoder writes its reason before its record, so it is there by now; one
    /// that goes on writing is not listened to for long.
    fn text(mut self) -> String {
        for _ in 0..64 {
            if !self.read() {
                break;
            }
        }
        String::from_utf8_lossy(&self.text).into_owned()
    }
}

/// Whether this process is where `--in-flatpak` says: in a sub-sandbox, which Flatpak itself
/// writes down in a file no app can change, and with no network but the machine's own loop.
pub fn check_flatpak() -> Result<(), String> {
    let read = |path: &str| std::fs::read_to_string(path).map_err(|e| format!("{path}: {e}"));
    if !is_sub_sandbox(&read("/.flatpak-info")?) {
        return Err("this is not a sub-sandbox of Flatpak's: ask for one with the portal's flag 4".into());
    }
    if has_network(&read("/proc/net/dev")?) {
        return Err("this sub-sandbox has a network: ask for none with the portal's flag 8".into());
    }
    Ok(())
}

fn is_sub_sandbox(info: &str) -> bool {
    let instance = info.lines().map(str::trim).skip_while(|l| *l != "[Instance]").skip(1);
    instance.take_while(|l| !l.starts_with('[')).any(|l| l == "sandbox=true")
}

fn has_network(devices: &str) -> bool {
    devices.lines().filter_map(|l| l.split_once(':')).any(|(name, _)| name.trim() != "lo")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn arguments_of(decoder: &str, named: bool) -> Vec<String> {
        let sandbox = Sandbox { folder: "/decoders".into(), in_flatpak: false, deadline: Instant::now() };
        sandbox.command(decoder, named).get_args().map(|a| a.to_string_lossy().into_owned()).collect()
    }

    #[test]
    fn the_file_has_one_name_read_only_and_there_is_no_proc() {
        let named = arguments_of("page", true);
        let at = named.iter().position(|a| a == NAME).unwrap();
        assert_eq!(&named[at - 2..=at], ["--ro-bind-fd", "5", "/document"]);
        // Before `/` is closed to writing, or the mount point cannot be made.
        assert!(at < named.iter().rposition(|a| a == "--remount-ro").unwrap());
        for args in [named, arguments_of("page", false), arguments_of("library", false)] {
            assert!(!args.iter().any(|a| ["--proc", "/proc", "--bind", "--bind-fd", "--bind-try"].contains(&a.as_str())));
        }
        let stream = arguments_of("page", false);
        assert!(!stream.iter().any(|a| a == NAME || a == "--ro-bind-fd"));
    }

    #[test]
    fn a_sealed_memory_file_and_one_with_no_name_are_streamed() {
        let sealed = libc::F_SEAL_WRITE | libc::F_SEAL_GROW | libc::F_SEAL_SHRINK;
        // A file on a disk has no seals to ask for; one on a file system in memory has the one
        // that forbids them.
        assert!(may_have_a_name(-1, 1));
        assert!(may_have_a_name(libc::F_SEAL_SEAL, 2));
        assert!(!may_have_a_name(sealed, 1));
        assert!(!may_have_a_name(sealed | libc::F_SEAL_SEAL, 0));
        assert!(!may_have_a_name(-1, 0));
    }

    #[test]
    fn a_sub_sandbox_is_known_by_flatpaks_own_file() {
        assert!(is_sub_sandbox("[Application]\nname=a\n\n[Instance]\ninstance-id=1\nsandbox=true\n\n[Context]\n"));
        assert!(!is_sub_sandbox("[Instance]\ninstance-id=1\n\n[Environment]\nsandbox=true\n"));
        assert!(!is_sub_sandbox(""));
    }

    #[test]
    fn a_network_is_any_interface_but_the_loop() {
        let head = "Inter-|   Receive  |  Transmit\n face |bytes |bytes\n    lo:       0       0\n";
        assert!(!has_network(head));
        assert!(has_network(&format!("{head}  eth0: 12 0\n")));
    }
}
