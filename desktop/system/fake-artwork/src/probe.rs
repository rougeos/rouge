//! A probe in the web client's place: it closes itself in as the client does, then tries one thing
//! the client must not be able to do. With `both`, the filter ends it; with `landlock`, Landlock
//! alone answers, and it says what the kernel said.
//!
//! `probe both|landlock NEEDED WHAT [ARGUMENT]`, `probe version`, `probe route ADDRESS`.
use std::ffi::CString;
use std::process::ExitCode;

use kit_artwork::web::{confine, route};

pub fn run(arguments: &[String]) -> ExitCode {
    let words: Vec<&str> = arguments.iter().map(String::as_str).collect();
    match words[..] {
        // A second thread beside the one that closes itself in.
        ["threads", needed] => {
            std::thread::spawn(|| std::thread::sleep(std::time::Duration::from_secs(5)));
            let is_closed = needed.parse().ok().and_then(confine::confine).is_some();
            say(if is_closed { "confined" } else { "unconfined" });
            unsafe { libc::_exit(0) };
        }
        ["version"] => println!("{}", confine::landlock_version()),
        ["route", address] => println!("{}", address.parse().is_ok_and(route::is_default)),
        [layers, needed, what, ref rest @ ..] => {
            let Ok(needed) = needed.parse() else { return ExitCode::FAILURE };
            let done = match layers {
                "both" => confine::confine(needed),
                "landlock" => {
                    confine::no_new_privileges().and_then(|()| confine::landlock(needed))
                }
                _ => Some(()),
            };
            if done.is_none() {
                say("unconfined");
                return ExitCode::SUCCESS;
            }
            let result = attempt(what, rest.first().copied().unwrap_or_default());
            say(&if result >= 0 { "done".to_string() } else { format!("refused {}", std::io::Error::last_os_error().raw_os_error().unwrap_or(0)) });
        }
        _ => return ExitCode::FAILURE,
    }
    ExitCode::SUCCESS
}

/// By the call itself: the filter allows writing and nothing that printing might set up.
fn say(text: &str) {
    unsafe { libc::write(1, text.as_ptr().cast(), text.len()) };
}

fn attempt(what: &str, argument: &str) -> i64 {
    let text = CString::new(argument).unwrap_or_default();
    unsafe {
        match what {
            "nothing" => 0,
            "open" => libc::open(text.as_ptr(), libc::O_RDONLY).into(),
            "create" => libc::open(text.as_ptr(), libc::O_WRONLY | libc::O_CREAT, 0o600).into(),
            "socket" => libc::socket(libc::AF_INET, libc::SOCK_STREAM, 0).into(),
            "unix-socket" => libc::socket(libc::AF_UNIX, libc::SOCK_STREAM, 0).into(),
            // A socket made and connected: by path, by abstract name, or to a TCP port.
            "path" | "abstract" => {
                let fd = libc::socket(libc::AF_UNIX, libc::SOCK_STREAM, 0);
                let mut address: libc::sockaddr_un = std::mem::zeroed();
                address.sun_family = libc::AF_UNIX as _;
                let start = usize::from(what == "abstract");
                for (to, from) in address.sun_path[start..].iter_mut().zip(argument.bytes()) {
                    *to = from as _;
                }
                let length = std::mem::offset_of!(libc::sockaddr_un, sun_path) + start + argument.len();
                libc::connect(fd, (&raw const address).cast(), length as _).into()
            }
            "tcp" => {
                let fd = libc::socket(libc::AF_INET, libc::SOCK_STREAM, 0);
                let mut address: libc::sockaddr_in = std::mem::zeroed();
                address.sin_family = libc::AF_INET as _;
                address.sin_port = argument.parse::<u16>().unwrap_or(0).to_be();
                address.sin_addr.s_addr = u32::from_ne_bytes([127, 0, 0, 1]);
                libc::connect(fd, (&raw const address).cast(), size_of::<libc::sockaddr_in>() as _).into()
            }
            "exec" => {
                let arguments = [text.as_ptr(), std::ptr::null()];
                libc::execv(text.as_ptr(), arguments.as_ptr()).into()
            }
            "fork" => match libc::syscall(libc::SYS_clone, libc::SIGCHLD as libc::c_long, 0, 0, 0, 0) {
                0 => libc::_exit(0),
                child => child,
            },
            "signal" => libc::kill(argument.parse().unwrap_or(0), 0).into(),
            "trace" => libc::ptrace(libc::PTRACE_ATTACH, argument.parse::<libc::pid_t>().unwrap_or(0), 0, 0),
            "io-uring" => libc::syscall(libc::SYS_io_uring_setup, 4, std::ptr::null::<u8>()),
            "executable" => {
                let protection = libc::PROT_READ | libc::PROT_WRITE | libc::PROT_EXEC;
                let at = libc::mmap(std::ptr::null_mut(), 4096, protection, libc::MAP_PRIVATE | libc::MAP_ANONYMOUS, -1, 0);
                if at == libc::MAP_FAILED { -1 } else { 0 }
            }
            "duplicate" => libc::fcntl(1, libc::F_DUPFD, 10).into(),
            // On a pipe: allowed, these say it is no socket; refused, that it may not be asked.
            "socket-option" | "read-socket-option" => {
                let (level, name) = argument.split_once(',').unwrap_or_default();
                let (level, name) = (level.parse().unwrap_or(0), name.parse().unwrap_or(0));
                let mut value: libc::c_int = 0;
                let mut size = size_of::<libc::c_int>() as libc::socklen_t;
                if what == "socket-option" {
                    libc::setsockopt(1, level, name, (&raw const value).cast(), size).into()
                } else {
                    libc::getsockopt(1, level, name, (&raw mut value).cast(), &mut size).into()
                }
            }
            "mode" => libc::fchmod(1, 0o600).into(),
            "namespace" => libc::unshare(libc::CLONE_NEWUSER).into(),
            "keys" => libc::syscall(libc::SYS_keyctl, 0, -3, 1),
            "exists" => libc::access(text.as_ptr(), libc::F_OK).into(),
            _ => {
                libc::__errno_location().write(libc::EINVAL);
                -1
            }
        }
    }
}
