//! The engine's program: how it is started, and how it is ended.
//!
//! It gets its end of the line, a process group of its own, the variables that `Engine` writes down, and
//! nothing else of the app's: every other descriptor closes at the start, also those that someone in the app
//! opened without saying so.

use std::ffi::OsString;
use std::io;
use std::path::Path;
use std::sync::mpsc;
use std::thread::Builder;
use std::time::{Duration, Instant};

use crate::engine::GRACE;
use crate::line::Way;

pub struct How<'a> {
    pub program: &'a Path,
    pub variables: &'a [(&'static str, OsString)],
    pub shows_errors: bool,
}

#[cfg(target_os = "linux")]
pub use linux::{Far, Program, way};
#[cfg(target_os = "macos")]
pub use macos::{Far, Program, way};

/// Ends the program and all that it started, and waits for it. Gives back how it ended, as `waitpid` says it:
/// its own way when it was ending already, and our signal when not. `None` when it takes longer than we wait.
pub fn end(pid: libc::pid_t) -> Option<i32> {
    // SAFETY: signals to the group that the program leads, and to itself. The number is still its own, as
    // nobody has waited for it yet; that comes last.
    unsafe {
        libc::kill(-pid, libc::SIGKILL);
        libc::kill(pid, libc::SIGKILL);
    }
    // It runs no more. Its own end may still be held up, by what it had open or by who traces it, and then
    // the next one does not wait for it.
    let (tell, told) = mpsc::channel();
    at_most(GRACE, "kit-web-waits", move || {
        let mut status = 0;
        // SAFETY: waits for a child of this process, and writes into a variable of ours.
        let ended = loop {
            match unsafe { libc::waitpid(pid, &raw mut status, 0) } {
                -1 if io::Error::last_os_error().kind() == io::ErrorKind::Interrupted => {}
                waited => break waited == pid,
            }
        };
        if ended {
            tell.send(status).ok();
        }
    });
    told.try_recv().ok()
}

/// Does what somebody else may hold up, on a thread of its own, and waits so long for it at most.
pub fn at_most(limit: Duration, name: &str, it: impl FnOnce() + Send + 'static) {
    let (tell, told) = mpsc::channel();
    let does = move || {
        it();
        tell.send(()).ok();
    };
    Builder::new().name(name.into()).spawn(does).ok();
    told.recv_timeout(limit).ok();
}

#[cfg(target_os = "linux")]
mod linux {
    use std::os::fd::OwnedFd;
    use std::os::unix::process::CommandExt;
    use std::process::{Command, Stdio};

    use super::*;
    use crate::line::pair;

    /// The program's end of the line, its standard input.
    pub type Far = OwnedFd;
    pub struct Program(libc::pid_t);

    pub fn way() -> io::Result<(Way, Far)> {
        let (ours, theirs) = pair()?;
        Ok((Way::new(ours)?, theirs))
    }

    impl Program {
        pub fn start(how: &How, _: &Way, theirs: &Far, _: Instant) -> io::Result<Program> {
            let mut c = Command::new(how.program);
            c.env_clear().envs(how.variables.iter().map(|(n, v)| (n, v))).current_dir("/").process_group(0);
            c.stdin(Stdio::from(theirs.try_clone()?)).stdout(Stdio::null()).stderr(if how.shows_errors { Stdio::inherit() } else { Stdio::null() });
            // SAFETY: one system call between fork and exec, which touches no memory.
            unsafe {
                c.pre_exec(|| match libc::syscall(libc::SYS_close_range, 3, libc::c_uint::MAX, libc::CLOSE_RANGE_CLOEXEC) {
                    0 => Ok(()),
                    _ => Err(io::Error::last_os_error()),
                });
            }
            Ok(Program(c.spawn()?.id() as libc::pid_t))
        }

        pub fn end(self) -> Option<i32> {
            end(self.0)
        }
    }
}

#[cfg(target_os = "macos")]
mod macos {
    use std::ffi::{CString, c_int};
    use std::os::unix::ffi::OsStrExt;
    use std::ptr::null_mut;

    use super::*;

    /// The program finds its end by itself: at the door (`line::ports`).
    pub struct Far;
    pub struct Program(libc::pid_t);

    pub fn way() -> io::Result<(Way, Far)> {
        Ok((Way::new()?, Far))
    }

    impl Program {
        /// Starts it and waits until it is let in, or then at most. Strangers may fill the door and
        /// leave it no room: then it is started once more.
        pub fn start(how: &How, way: &Way, _: &Far, until: Instant) -> io::Result<Program> {
            for _ in 0..2 {
                let mut program = None;
                let started = way.start(|| Ok(program.insert(Program(spawn(how)?)).0));
                match program {
                    Some(program) if started.is_ok() && !way.was_crowded_out(until) => return Ok(program),
                    Some(program) => _ = program.end(),
                    None => {}
                }
                started?;
            }
            Err(io::Error::other("no room at the door"))
        }

        pub fn end(self) -> Option<i32> {
            end(self.0)
        }
    }

    unsafe extern "C" {
        fn posix_spawn_file_actions_addinherit_np(actions: *mut libc::posix_spawn_file_actions_t, file: c_int) -> c_int;
        fn posix_spawnattr_setexceptionports_np(attributes: *mut libc::posix_spawnattr_t, kinds: u32, port: u32, how: c_int, state: c_int) -> c_int;
    }

    /// Every fault that a process can be told of in a program's place, by <mach/exception_types.h>. What is called
    /// "all" there leaves out two: a crash (10), and the end after it (13). By the last the system tells the reporter
    /// of the person, so its report of this program comes among the machine's instead.
    const FAULTS: u32 = (1 << 14) - 2;

    const HOW: c_int = libc::POSIX_SPAWN_CLOEXEC_DEFAULT | libc::POSIX_SPAWN_SETPGROUP | libc::POSIX_SPAWN_SETSIGDEF | libc::POSIX_SPAWN_SETSIGMASK;

    fn spawn(how: &How) -> io::Result<libc::pid_t> {
        let program = CString::new(how.program.as_os_str().as_bytes())?;
        let variables = how.variables.iter().map(|(n, v)| CString::new([n.as_bytes(), b"=", v.as_bytes()].concat())).collect::<Result<Vec<_>, _>>()?;
        let args = [program.as_ptr().cast_mut(), null_mut()];
        let variables: Vec<_> = variables.iter().map(|v| v.as_ptr().cast_mut()).chain([null_mut()]).collect();
        let (mut attributes, mut actions, mut pid) = (null_mut(), null_mut(), 0);
        // SAFETY: both are made before they are used and given back after; every text lives until the end, and
        // both lists end with a null.
        unsafe {
            check(libc::posix_spawnattr_init(&raw mut attributes))?;
            check(libc::posix_spawn_file_actions_init(&raw mut actions))?;
            let started = (|| {
                let (mut all, mut none) = (0, 0);
                libc::sigfillset(&raw mut all);
                libc::sigemptyset(&raw mut none);
                check(libc::posix_spawnattr_setflags(&raw mut attributes, HOW as _))?;
                check(libc::posix_spawnattr_setsigdefault(&raw mut attributes, &raw const all))?;
                check(libc::posix_spawnattr_setsigmask(&raw mut attributes, &raw const none))?;
                check(libc::posix_spawnattr_setpgroup(&raw mut attributes, 0))?;
                // Whoever looks after the app's own faults is not told of the program's, and the program has no way there.
                check(posix_spawnattr_setexceptionports_np(&raw mut attributes, FAULTS, 0, 0, 0))?;
                check(libc::posix_spawn_file_actions_addopen(&raw mut actions, 0, c"/dev/null".as_ptr(), libc::O_RDONLY, 0))?;
                check(libc::posix_spawn_file_actions_addopen(&raw mut actions, 1, c"/dev/null".as_ptr(), libc::O_WRONLY, 0))?;
                check(if how.shows_errors {
                    posix_spawn_file_actions_addinherit_np(&raw mut actions, 2)
                } else {
                    libc::posix_spawn_file_actions_addopen(&raw mut actions, 2, c"/dev/null".as_ptr(), libc::O_WRONLY, 0)
                })?;
                check(libc::posix_spawn_file_actions_addchdir_np(&raw mut actions, c"/".as_ptr()))?;
                check(libc::posix_spawn(&raw mut pid, args[0], &raw const actions, &raw const attributes, args.as_ptr(), variables.as_ptr()))
            })();
            libc::posix_spawn_file_actions_destroy(&raw mut actions);
            libc::posix_spawnattr_destroy(&raw mut attributes);
            started?;
        }
        Ok(pid)
    }

    /// These calls give back the error itself.
    fn check(answer: c_int) -> io::Result<()> {
        if answer == 0 { Ok(()) } else { Err(io::Error::from_raw_os_error(answer)) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_never_ends_is_waited_for_so_long_at_most() {
        let start = Instant::now();
        at_most(Duration::from_millis(50), "never", || {
            loop {
                std::thread::park();
            }
        });
        assert!(start.elapsed() < GRACE);
        at_most(Duration::MAX, "ends", || {});
    }
}
