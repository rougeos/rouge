//! What the program can do once it has closed itself. Each probe runs in a
//! child process of its own, which closes itself as the service does and then
//! tries one thing; it ends with the error it got, 0 if it was let.

use std::os::unix::net::UnixStream;

use rouge_media::{shut, Shares, VIDEO_STREAMS};

const NO: i32 = libc::EPERM;
const NOT_SHUT: i32 = 250;

/// A child has a copy of every open file of this program, those of a test in
/// another thread among them, and a lock stays while one copy is open. So the
/// tests, which all start children, run one at a time.
fn alone() -> std::sync::MutexGuard<'static, ()> {
    static ONE: std::sync::Mutex<()> = std::sync::Mutex::new(());
    ONE.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
}

/// Runs `act` in a child after `close`; gives the child's exit code.
fn child(close: impl FnOnce() -> std::io::Result<()>, act: impl FnOnce() -> i32) -> i32 {
    // SAFETY: the child calls only what is below, and leaves with _exit.
    match unsafe { libc::fork() } {
        0 => {
            let code = if close().is_ok() { act() } else { NOT_SHUT };
            // SAFETY: ends the child without the test harness's own ways out.
            unsafe { libc::_exit(code) }
        }
        pid => {
            assert!(pid > 0);
            let mut status = 0;
            // SAFETY: waits for our own child.
            assert_eq!(unsafe { libc::waitpid(pid, &mut status, 0) }, pid);
            assert!(libc::WIFEXITED(status), "the child died of signal {}", libc::WTERMSIG(status));
            libc::WEXITSTATUS(status)
        }
    }
}

fn errno(result: i64) -> i32 {
    if result < 0 {
        std::io::Error::last_os_error().raw_os_error().unwrap_or(255)
    } else {
        0
    }
}

fn open_a_file() -> i32 {
    // SAFETY: a fixed, zero-terminated name.
    errno(unsafe { libc::open(c"/proc/self/status".as_ptr(), libc::O_RDONLY) }.into())
}
fn new_socket() -> i32 {
    // SAFETY: plain calls.
    errno(unsafe { libc::socket(libc::AF_UNIX, libc::SOCK_STREAM, 0) }.into())
}
fn new_tcp_socket() -> i32 {
    // SAFETY: plain calls.
    errno(unsafe { libc::socket(libc::AF_INET, libc::SOCK_STREAM, 0) }.into())
}
fn exec() -> i32 {
    let arguments = [c"/bin/sh".as_ptr(), c"-c".as_ptr(), c"exit 0".as_ptr(), std::ptr::null()];
    // SAFETY: zero-terminated names and a list that ends in null. When it
    // works, the shell ends the child with 0.
    errno(unsafe { libc::execv(arguments[0], arguments.as_ptr()) }.into())
}
fn ptrace() -> i32 {
    // SAFETY: asks to be traced by the parent; nothing is read or written.
    errno(unsafe { libc::ptrace(libc::PTRACE_TRACEME, 0, 0, 0) })
}
fn another_process() -> i32 {
    // SAFETY: a plain fork; its child leaves at once.
    match unsafe { libc::fork() } {
        0 => unsafe { libc::_exit(0) },
        pid => errno(pid.into()),
    }
}
fn signal_the_parent() -> i32 {
    // SAFETY: signal 0 sends nothing.
    errno(unsafe { libc::kill(libc::getppid(), 0) }.into())
}
fn ring() -> i32 {
    let mut parameters = [0u64; 16];
    // SAFETY: a zeroed io_uring_params of enough size.
    errno(unsafe { libc::syscall(libc::SYS_io_uring_setup, 2u32, parameters.as_mut_ptr()) })
}
fn executable_memory() -> i32 {
    // SAFETY: a new mapping, never used.
    let at = unsafe {
        libc::mmap(std::ptr::null_mut(), 4096, libc::PROT_READ | libc::PROT_EXEC, libc::MAP_PRIVATE | libc::MAP_ANONYMOUS, -1, 0)
    };
    errno(if at == libc::MAP_FAILED { -1 } else { 0 })
}
fn made_executable() -> i32 {
    // SAFETY: a new mapping, never used.
    unsafe {
        let at = libc::mmap(std::ptr::null_mut(), 4096, libc::PROT_READ, libc::MAP_PRIVATE | libc::MAP_ANONYMOUS, -1, 0);
        assert_ne!(at, libc::MAP_FAILED);
        errno(libc::mprotect(at, 4096, libc::PROT_READ | libc::PROT_EXEC).into())
    }
}
fn connect_by_tcp() -> i32 {
    std::net::TcpStream::connect("127.0.0.1:9").err().and_then(|e| e.raw_os_error()).unwrap_or(0)
}
fn abstract_name(of: i32) -> std::os::unix::net::SocketAddr {
    use std::os::linux::net::SocketAddrExt;
    std::os::unix::net::SocketAddr::from_abstract_name(format!("rouge-media-test-{of}")).unwrap()
}
/// To a socket with no file, which the parent listens on.
fn connect_to_an_abstract_socket() -> i32 {
    // SAFETY: a plain call.
    let name = abstract_name(unsafe { libc::getppid() });
    std::os::unix::net::UnixStream::connect_addr(&name).err().and_then(|e| e.raw_os_error()).unwrap_or(0)
}
/// A thread made after the closing, as a decoder's, is closed too.
fn from_a_new_thread() -> i32 {
    std::thread::spawn(|| match (open_a_file(), new_socket()) {
        (NO, NO) => 0,
        _ => 2,
    })
    .join()
    .unwrap_or(3)
}

/// The program's own closing, with no place to keep.
fn closing() -> std::io::Result<()> {
    shut::shut_in(&[])
}

/// Whether this kernel has what the program asks for. Where it has not, the
/// program must not go on.
fn kernel_can() -> bool {
    let can = shut::kernel_can();
    if !can {
        assert_eq!(child(closing, || 0), NOT_SHUT, "closing without the kernel's help is an error");
        eprintln!("this kernel lacks Landlock {}: the closing is not tried", shut::LANDLOCK_ABI);
    }
    can
}

#[test]
fn nothing_can_be_opened_started_traced_or_reached() {
    let _alone = alone();
    if !kernel_can() {
        return;
    }
    let mut wrong = Vec::new();
    for (what, act) in [
        ("open a file", open_a_file as fn() -> i32),
        ("make a socket", new_socket),
        ("make a TCP socket", new_tcp_socket),
        ("start a program", exec),
        ("be traced", ptrace),
        ("start a process", another_process),
        ("signal another process", signal_the_parent),
        ("make an io_uring", ring),
        ("map executable memory", executable_memory),
        ("make memory executable", made_executable),
    ] {
        // Seen to work first, so that the failure after is the closing's.
        // (A kernel may refuse io_uring to anybody.)
        let open = child(|| Ok(()), act);
        assert!(open == 0 || what == "make an io_uring", "{what} fails anyway: {open}");
        let shut = child(closing, act);
        if shut != NO {
            wrong.push(format!("{what}: {shut}"));
        }
    }
    assert!(wrong.is_empty(), "not closed: {wrong:?}");
    assert_eq!(child(closing, from_a_new_thread), 0, "a thread made after is closed too");
}

/// Each of the two closes files and programs by itself, and Landlock the
/// network and what is outside its domain.
#[test]
fn landlock_and_the_filter_each_close_on_their_own() {
    let _alone = alone();
    if !kernel_can() {
        return;
    }
    let _listener = std::os::unix::net::UnixListener::bind_addr(&abstract_name(std::process::id() as i32)).unwrap();
    let mut wrong = Vec::new();
    for (what, close, act, want) in [
        ("Landlock, open", shut::landlock as fn() -> std::io::Result<()>, open_a_file as fn() -> i32, libc::EACCES),
        ("Landlock, exec", shut::landlock, exec, libc::EACCES),
        ("Landlock, TCP", shut::landlock, connect_by_tcp, libc::EACCES),
        ("Landlock, abstract socket", shut::landlock, connect_to_an_abstract_socket, NO),
        ("Landlock, signal", shut::landlock, signal_the_parent, NO),
        ("filter, open", shut::filter, open_a_file, NO),
        ("filter, exec", shut::filter, exec, NO),
    ] {
        let open = child(|| Ok(()), act);
        assert!(open == 0 || open == libc::ECONNREFUSED, "{what} fails anyway: {open}");
        let shut = child(close, act);
        if shut != want {
            wrong.push(format!("{what}: {shut}"));
        }
    }
    assert!(wrong.is_empty(), "not closed: {wrong:?}");
}

/// Calls that are listed, with what they may not be asked for.
#[test]
fn a_listed_call_is_held_to_its_arguments() {
    let _alone = alone();
    if !kernel_can() {
        return;
    }
    fn affinity(of: i32) -> i32 {
        let mut set = [0u64; 16];
        // SAFETY: a buffer of the size named.
        errno(unsafe { libc::syscall(libc::SYS_sched_getaffinity, of, 128usize, set.as_mut_ptr()) })
    }
    fn clock(id: i32) -> i32 {
        let mut time = [0i64; 2];
        // SAFETY: a buffer of a timespec's size.
        errno(unsafe { libc::syscall(libc::SYS_clock_gettime, id, time.as_mut_ptr()) })
    }
    fn memory(flags: u32) -> i32 {
        // SAFETY: a fixed name.
        errno(unsafe { libc::syscall(libc::SYS_memfd_create, c"x".as_ptr(), flags) })
    }
    let mut wrong = Vec::new();
    let mut expect = |what: &str, act: &dyn Fn() -> i32, want: i32| {
        let got = child(shut::filter, act);
        if got != want {
            wrong.push(format!("{what}: {got}"));
        }
    };
    // SAFETY: plain calls.
    let parent = unsafe { libc::getpid() };
    // The kernel's number for another process's time of running.
    let its_clock = (!parent << 3) | 2;
    expect("another process's processors", &|| affinity(parent), NO);
    expect("our own processors", &|| affinity(0), 0);
    expect("another process's clock", &|| clock(its_clock), NO);
    expect("the plain clock", &|| clock(libc::CLOCK_MONOTONIC), 0);
    expect("memory of huge pages", &|| memory(libc::MFD_HUGETLB), NO);
    expect("plain memory", &|| memory(libc::MFD_CLOEXEC), 0);
    // Where the clock is not read without the kernel, these are what is asked.
    let mut time = [0i64; 2];
    let at = time.as_mut_ptr();
    // SAFETY: buffers of the calls' own sizes.
    expect("the time of day", &|| errno(unsafe { libc::syscall(libc::SYS_gettimeofday, at, 0usize) }), 0);
    // SAFETY: as above.
    expect("the clock's step", &|| errno(unsafe { libc::syscall(libc::SYS_clock_getres, libc::CLOCK_MONOTONIC, at) }), 0);
    // SAFETY: as above.
    expect("the processor's number", &|| errno(unsafe { libc::syscall(libc::SYS_getcpu, 0usize, 0usize, 0usize) }), 0);
    assert!(wrong.is_empty(), "{wrong:?}");
}

/// A stream's place goes back when its process ends and no sooner.
#[test]
fn a_place_taken_cannot_be_given_back_from_inside() {
    let _alone = alone();
    if !kernel_can() {
        return;
    }
    let folder = Places(std::env::temp_dir().join(format!("rouge-media-kept-{}", std::process::id())));
    let mut wrong = Vec::new();
    for (what, how) in [("closed", None), ("unlocked", Some(libc::LOCK_UN)), ("shared", Some(libc::LOCK_SH | libc::LOCK_NB))] {
        let mut shares = Shares::open(&folder.0, "org.rouge.One").unwrap();
        assert!(shares.take_opening());
        let places = shares.places();
        let shares = std::cell::RefCell::new(shares);
        let got = child(
            || shut::shut_in(&places),
            || {
                let mut shares = shares.borrow_mut();
                assert!(shares.take(true));
                let held = shares.held().unwrap();
                // SAFETY: a descriptor of ours.
                errno(match how {
                    None => unsafe { libc::close(held) }.into(),
                    Some(operation) => unsafe { libc::flock(held, operation) }.into(),
                })
            },
        );
        if got != NO {
            wrong.push(format!("{what}: {got}"));
        }
    }
    assert!(wrong.is_empty(), "the place can be {wrong:?}");
}

/// The person's manager hands every unit its environment.
#[test]
fn nothing_of_the_environment_stays() {
    let _alone = alone();
    const SECRET: &str = "ROUGE_MEDIA_TEST_SECRET";
    if std::env::var_os(SECRET).is_some() {
        shut::forget_environment();
        // What the process was started with, as the kernel shows it.
        let all = std::fs::read("/proc/self/environ").unwrap();
        assert!(all.iter().all(|&b| b == 0), "{} bytes left", all.iter().filter(|&&b| b != 0).count());
        assert!(std::env::vars_os().next().is_none());
        return;
    }
    let status = std::process::Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "nothing_of_the_environment_stays", "--test-threads=1"])
        .env(SECRET, "s3cret")
        .status()
        .unwrap();
    assert!(status.success());
}

/// Threads that are there already would stay open, so there may be none.
#[test]
fn a_program_with_two_threads_is_not_closed() {
    let _alone = alone();
    fn second_thread() -> std::io::Result<()> {
        let (go, wait) = std::sync::mpsc::channel::<()>();
        std::thread::spawn(move || wait.recv());
        let closed = shut::shut_in(&[]);
        drop(go);
        match closed {
            Err(_) => Ok(()),
            Ok(()) => Err(std::io::ErrorKind::Other.into()),
        }
    }
    assert_eq!(child(second_thread, || 0), 0);
}

struct Places(std::path::PathBuf);

impl Drop for Places {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// A process that is killed gives nothing back by itself: the kernel does.
#[test]
fn a_killed_process_gives_its_place_back() {
    let _alone = alone();
    let places = Places(std::env::temp_dir().join(format!("rouge-media-killed-{}", std::process::id())));
    let mut shares: Vec<_> = (0..VIDEO_STREAMS + 1).map(|_| Shares::open(&places.0, "org.rouge.One").unwrap()).collect();
    let (mut told, mut tell) = UnixStream::pair().unwrap();
    let mut mine = shares.pop().unwrap();
    // SAFETY: the child takes a lock, says so and waits to be killed.
    let pid = unsafe { libc::fork() };
    if pid == 0 {
        let taken = mine.take(true);
        let _ = std::io::Write::write_all(&mut tell, &[u8::from(taken)]);
        loop {
            std::thread::sleep(std::time::Duration::from_secs(60));
        }
    }
    // The child holds the files too: only its own may keep its lock.
    drop(mine);
    let mut byte = [0];
    std::io::Read::read_exact(&mut told, &mut byte).unwrap();
    assert_eq!(byte, [1]);
    let mut rest = shares.split_off(VIDEO_STREAMS - 1);
    assert!(shares.iter_mut().all(|s| s.take(true)));
    let mut last = Shares::open(&places.0, "org.rouge.One").unwrap();
    assert!(!last.take(true), "the child's place was free");
    // SAFETY: our own child.
    unsafe {
        libc::kill(pid, libc::SIGKILL);
        libc::waitpid(pid, std::ptr::null_mut(), 0);
    }
    assert!(rest.pop().unwrap().take(true));
}
