//! A call to one of the system's services that takes passwords (D248;
//! docs/proposals/password-field.md, section 3). Their texts are in the backend's fields and nowhere
//! else of ours, so the call is written and sent from there. JavaScript has the connection, and reads
//! the answer from it as of any call (packages/system/src/serviceCall.ts).
//!
//! What may be called is [`CALLS`], and nothing adds to it: no app, no file, no variable. So a password
//! goes to no other socket and into no other parameter.
//!
//! The message is one block of the stack. Each text goes into it straight from its field, and it is
//! wiped before [`PasswordCall::send`] returns.

use std::collections::HashMap;
use std::io::{self, Write};
use std::net::Shutdown;
use std::os::fd::{AsRawFd, FromRawFd, OwnedFd};
use std::os::unix::ffi::OsStrExt;
use std::os::unix::net::UnixStream;
use std::path::Path;

use base64::Engine;
use base64::prelude::BASE64_STANDARD;
use serde_json::{Map, Value};
use zeroize::Zeroizing;

/// The longest call a service of ours takes, without its zero byte (os/docs/service.md).
const MAX_CALL_BYTES: usize = 4096;

struct Listed {
    interface: &'static str,
    /// Where its service listens: the whole path.
    socket: &'static str,
    method: &'static str,
    /// The parameters that are passwords, each a string of its own: base64 of what was typed.
    passwords: &'static [&'static str],
}

const fn accounts(method: &'static str, passwords: &'static [&'static str]) -> Listed {
    Listed { interface: "com.rougeos.Accounts", socket: "/run/rouge/accounts-ask", method, passwords }
}

/// Every call that takes a password.
const CALLS: [Listed; 6] = [
    accounts("SetPassword", &["password", "new_password"]),
    accounts("NewRecoveryKey", &["password"]),
    accounts("RemoveOwn", &["password"]),
    accounts("Add", &["password", "first_password"]),
    accounts("Remove", &["password"]),
    accounts("SetAdministrator", &["password"]),
];

/// A call as the interface asks for it, with the keys of its password fields
/// ([`crate::props::Password`]) in the place of what they hold.
pub struct PasswordCall {
    listed: &'static Listed,
    /// By parameter, in the list's order.
    keys: Vec<(&'static str, u64)>,
    /// The other parameters, as they follow a password's in the message: each with a comma before it.
    others: String,
}

/// Why nothing went out.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unsent {
    /// A field is empty or gone, or its time has run out.
    NoPassword,
    /// A field and the one that repeats it do not hold the same.
    NotSame,
    TooLong,
    /// The system's own number for why there is no connection.
    NoConnection(i32),
}

/// Told once of what came of a call, on whatever thread: the connection it went out on, for the answer.
pub type Done = Box<dyn FnOnce(Result<OwnedFd, Unsent>) + Send>;

impl PasswordCall {
    /// `method`: with its interface's name. `others`: the other parameters, a JSON object. `keys`: each
    /// password's parameter and its field. Or what the app did wrong, in which nothing it gave is
    /// repeated but names.
    pub fn new(method: &str, others: &str, keys: &HashMap<String, u64>) -> Result<PasswordCall, String> {
        let is_it = |l: &&Listed| method.strip_prefix(l.interface).and_then(|m| m.strip_prefix('.')) == Some(l.method);
        let listed = CALLS.iter().find(is_it).ok_or("this call takes no password (kit_core::password_calls)")?;
        let names = listed.passwords.join(", ");
        let others: Map<String, Value> = serde_json::from_str(others).map_err(|_| "the parameters are not an object")?;
        if let Some(name) = listed.passwords.iter().find(|name| others.contains_key(**name)) {
            return Err(format!("{method}: `{name}` is a password, which is given as the field's own (usePassword)"));
        }
        let found: Vec<_> = listed.passwords.iter().filter_map(|&name| Some((name, *keys.get(name)?))).collect();
        if found.len() != listed.passwords.len() || found.len() != keys.len() {
            return Err(format!("{method}: its passwords are {names}, each given once"));
        }
        let mut text = Value::Object(others).to_string();
        text.pop();
        // `{` alone, or `{` and what a comma belongs before.
        let others = if text.len() > 1 { text.replacen('{', ",", 1) } else { String::new() };
        Ok(PasswordCall { listed, keys: found, others })
    }

    /// One of its fields, by its key: the others are in the same window.
    pub fn first_key(&self) -> u64 {
        self.keys[0].1
    }

    /// Sends it, with what the field of each key holds (`text_of`: not nothing), and waits for nothing: a
    /// service whose queue is full is `EAGAIN`.
    pub fn send<'a>(&self, text_of: impl Fn(u64) -> Result<&'a str, Unsent>) -> Result<OwnedFd, Unsent> {
        // For the behaviour checks' build only: the socket of a stand-in.
        #[cfg(feature = "test-hooks")]
        if let Some(path) = std::env::var_os("KIT_TEST_PASSWORD_SOCKET") {
            return self.send_to(Path::new(&path), text_of);
        }
        self.send_to(Path::new(self.listed.socket), text_of)
    }

    fn send_to<'a>(&self, socket: &Path, text_of: impl Fn(u64) -> Result<&'a str, Unsent>) -> Result<OwnedFd, Unsent> {
        let mut block = Zeroizing::new([0; MAX_CALL_BYTES + 1]);
        let texts = self.keys.iter().map(|&(name, key)| Ok((name, text_of(key)?))).collect::<Result<Vec<_>, Unsent>>()?;
        let length = self.write(&texts, &mut block[..]).ok_or(Unsent::TooLong)?;
        let connection = connect(socket).map_err(|e| Unsent::NoConnection(e.raw_os_error().unwrap_or(0)))?;
        Ok(hand_over(connection, &block[..length]).into())
    }

    /// Writes the message and its zero byte into `block`. How long it is; none, it does not fit.
    fn write(&self, texts: &[(&str, &str)], block: &mut [u8]) -> Option<usize> {
        let room = block.len();
        let mut left = block;
        write!(left, r#"{{"method":"{}.{}","parameters":{{"#, self.listed.interface, self.listed.method).ok()?;
        for (n, (name, text)) in texts.iter().enumerate() {
            write!(left, r#"{}"{name}":""#, if n == 0 { "" } else { "," }).ok()?;
            let length = BASE64_STANDARD.encode_slice(text, left).ok()?;
            left = &mut left[length..];
            left.write_all(b"\"").ok()?;
        }
        left.write_all(self.others.as_bytes()).and_then(|()| left.write_all(b"}}\0")).ok()?;
        Some(room - left.len())
    }
}

/// A service that has closed already is no error here (nor a signal: Node ignores that one): why it did may lie
/// in the connection. One that did not take the message whole would wait for the rest, and the caller for it:
/// it is told that there is no more.
fn hand_over(mut connection: UnixStream, message: &[u8]) -> UnixStream {
    if !matches!(connection.write(message), Ok(n) if n == message.len()) {
        let _ = connection.shutdown(Shutdown::Write);
    }
    connection
}

/// std's own connect waits while the service's queue is full.
fn connect(path: &Path) -> io::Result<UnixStream> {
    let path = path.as_os_str().as_bytes();
    // SAFETY: a `sockaddr_un` of zeros is one with an empty path.
    let mut to: libc::sockaddr_un = unsafe { std::mem::zeroed() };
    // The path's end is a zero byte.
    if path.len() >= to.sun_path.len() {
        return Err(io::Error::from_raw_os_error(libc::ENAMETOOLONG));
    }
    to.sun_family = libc::AF_UNIX as libc::sa_family_t;
    for (to, from) in to.sun_path.iter_mut().zip(path) {
        *to = *from as libc::c_char;
    }
    #[cfg(target_os = "linux")]
    const KIND: libc::c_int = libc::SOCK_STREAM | libc::SOCK_CLOEXEC;
    #[cfg(not(target_os = "linux"))]
    const KIND: libc::c_int = libc::SOCK_STREAM;
    // SAFETY: the call takes no pointer, and a number it gives is ours alone.
    let socket = unsafe {
        let socket = libc::socket(libc::AF_UNIX, KIND, 0);
        if socket < 0 {
            return Err(io::Error::last_os_error());
        }
        UnixStream::from(OwnedFd::from_raw_fd(socket))
    };
    #[cfg(not(target_os = "linux"))]
    // SAFETY: the descriptor is open, and the call takes no pointer.
    unsafe {
        libc::fcntl(socket.as_raw_fd(), libc::F_SETFD, libc::FD_CLOEXEC);
    }
    socket.set_nonblocking(true)?;
    // SAFETY: `to` is a valid address of the length given.
    let is_there = unsafe { libc::connect(socket.as_raw_fd(), (&raw const to).cast(), size_of::<libc::sockaddr_un>() as libc::socklen_t) } == 0;
    if is_there { Ok(socket) } else { Err(io::Error::last_os_error()) }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Read;
    use std::os::unix::net::UnixListener;
    use std::path::PathBuf;

    const SET: &str = "com.rougeos.Accounts.SetPassword";

    fn keys(keys: &[(&str, u64)]) -> HashMap<String, u64> {
        keys.iter().map(|&(name, key)| (name.to_owned(), key)).collect()
    }

    fn set(others: &str) -> PasswordCall {
        PasswordCall::new(SET, others, &keys(&[("password", 7), ("new_password", 8)])).unwrap()
    }

    fn typed(key: u64) -> Result<&'static str, Unsent> {
        Ok(if key == 7 { "mzkq" } else { "é\"\\j" })
    }

    /// A service's socket, in a folder of the test's own.
    struct Place(PathBuf);

    impl Place {
        fn new(name: &str) -> Place {
            let place = Place(std::env::temp_dir().join(format!("kit-pw-{}-{name}", std::process::id())));
            let _ = std::fs::remove_file(&place.0);
            place
        }
    }

    impl Drop for Place {
        fn drop(&mut self) {
            let _ = std::fs::remove_file(&self.0);
        }
    }

    fn all_of(mut from: UnixStream) -> String {
        let mut said = vec![];
        from.read_to_end(&mut said).unwrap();
        String::from_utf8(said).unwrap()
    }

    #[test]
    fn a_call_is_one_message_with_what_is_in_the_fields() {
        let place = Place::new("whole");
        let service = UnixListener::bind(&place.0).unwrap();
        drop(set(r#"{"revision":9007199254740991,"name":"Zoë"}"#).send_to(&place.0, typed).unwrap());
        let said = all_of(service.accept().unwrap().0);
        let text = said.strip_suffix('\0').unwrap();
        // Nothing is escaped that need not be: a call's length is counted so.
        assert!(text.contains("Zoë"));
        let want = serde_json::json!({"method": SET, "parameters": {"password": "bXprcQ==", "new_password": "w6kiXGo=", "revision": 9007199254740991u64, "name": "Zoë"}});
        assert_eq!(serde_json::from_str::<Value>(text).unwrap(), want);
        // With no other parameter.
        drop(set("{}").send_to(&place.0, typed).unwrap());
        let said = all_of(service.accept().unwrap().0);
        assert_eq!(said, format!("{{\"method\":\"{SET}\",\"parameters\":{{\"password\":\"bXprcQ==\",\"new_password\":\"w6kiXGo=\"}}}}\0"));
    }

    #[test]
    fn a_password_goes_into_no_other_call_and_no_other_parameter() {
        let both = [("password", 7), ("new_password", 8)];
        let refused = |method: &str, others: &str, given: &[(&str, u64)]| PasswordCall::new(method, others, &keys(given)).err().unwrap();
        for method in ["com.rougeos.Accounts.Change", "com.rougeos.AccountsXSetPassword", "SetPassword", "com.rougeos.Other.SetPassword", ""] {
            assert!(refused(method, "{}", &both).contains("takes no password"));
        }
        let given = [&both[..1], &[], &[("password", 7), ("display_name", 8)], &[("password", 7), ("new_password", 8), ("display_name", 9)]];
        for given in given {
            assert!(refused(SET, "{}", given).contains("its passwords are password, new_password"));
        }
        // Given as a text it is not sent, and not repeated.
        let said = refused(SET, r#"{"password":"mzkqvwpx"}"#, &both);
        assert!(said.contains("`password` is a password") && !said.contains("mzkq"));
        for others in ["mzkqvwpx", "[]", "", r#""mzkqvwpx""#] {
            assert_eq!(refused(SET, others, &both), "the parameters are not an object");
        }
    }

    #[test]
    fn nothing_goes_out_without_every_password_or_when_it_is_too_long() {
        let place = Place::new("none");
        let service = UnixListener::bind(&place.0).unwrap();
        service.set_nonblocking(true).unwrap();
        let sent = |others: &str, new: Result<&'static str, Unsent>| set(others).send_to(&place.0, |key| if key == 7 { Ok("m") } else { new });
        assert_eq!(sent("{}", Err(Unsent::NoPassword)).unwrap_err(), Unsent::NoPassword);
        assert_eq!(sent("{}", Err(Unsent::NotSame)).unwrap_err(), Unsent::NotSame);
        // To the byte: 4,096 and the zero go in.
        drop(sent("{}", Ok("m")).unwrap());
        let bare = all_of(service.accept().unwrap().0).len();
        let others = |length: usize| format!(r#"{{"name":"{}"}}"#, "a".repeat(length));
        let room = MAX_CALL_BYTES + 1 - bare - r#","name":"""#.len();
        drop(sent(&others(room), Ok("m")).unwrap());
        assert_eq!(all_of(service.accept().unwrap().0).len(), MAX_CALL_BYTES + 1);
        assert_eq!(sent(&others(room + 1), Ok("m")).unwrap_err(), Unsent::TooLong);
        assert_eq!(service.accept().unwrap_err().kind(), io::ErrorKind::WouldBlock);
    }

    #[test]
    fn why_there_is_no_connection_is_the_systems_word() {
        let place = Place::new("full");
        let refused = || set("{}").send_to(&place.0, typed).unwrap_err();
        assert_eq!(refused(), Unsent::NoConnection(libc::ENOENT));
        let service = UnixListener::bind(&place.0).unwrap();
        // Its queue is full: that is said at once.
        // SAFETY: the descriptor is a listener's, and the call takes no pointer.
        assert_eq!(unsafe { libc::listen(service.as_raw_fd(), 1) }, 0);
        let held: Vec<_> = (0..64).map_while(|_| connect(&place.0).ok()).collect();
        assert!(held.len() < 64);
        assert_eq!(refused(), Unsent::NoConnection(if cfg!(target_os = "linux") { libc::EAGAIN } else { libc::ECONNREFUSED }));
        drop(service);
        assert_eq!(refused(), Unsent::NoConnection(libc::ECONNREFUSED));
        let long = PathBuf::from("/").join("a".repeat(200));
        assert_eq!(set("{}").send_to(&long, typed).unwrap_err(), Unsent::NoConnection(libc::ENAMETOOLONG));
    }

    /// What lies on a thread's stack once `run` has returned and the thread has ended. (libc has no
    /// `pthread_attr_setstack` for macOS.)
    #[cfg(target_os = "linux")]
    fn stack_after<F: FnOnce() + Send>(run: F) -> Vec<u8> {
        extern "C" fn start<F: FnOnce()>(run: *mut libc::c_void) -> *mut libc::c_void {
            // SAFETY: `stack_after`'s own, which waits for this thread.
            unsafe { &mut *run.cast::<Option<F>>() }.take().unwrap()();
            std::ptr::null_mut()
        }
        const SIZE: usize = 1 << 20;
        let mut run = Some(run);
        // SAFETY: the memory is this function's, the thread's alone while it runs, and read once it has ended.
        unsafe {
            let stack = libc::mmap(std::ptr::null_mut(), SIZE, libc::PROT_READ | libc::PROT_WRITE, libc::MAP_PRIVATE | libc::MAP_ANONYMOUS, -1, 0);
            assert_ne!(stack, libc::MAP_FAILED);
            let mut attributes = std::mem::zeroed();
            assert_eq!(libc::pthread_attr_init(&mut attributes), 0);
            assert_eq!(libc::pthread_attr_setstack(&mut attributes, stack, SIZE), 0);
            let mut thread = std::mem::zeroed();
            assert_eq!(libc::pthread_create(&mut thread, &attributes, start::<F>, (&raw mut run).cast()), 0);
            assert_eq!(libc::pthread_join(thread, std::ptr::null_mut()), 0);
            libc::pthread_attr_destroy(&mut attributes);
            let left = std::slice::from_raw_parts(stack.cast::<u8>(), SIZE).to_vec();
            libc::munmap(stack, SIZE);
            left
        }
    }

    /// In the window's program the next frame writes over that stack, so a search of its memory cannot tell.
    #[cfg(target_os = "linux")]
    #[test]
    fn the_message_is_wiped_whether_it_went_out_or_not() {
        const TEXT: &str = "nobody's password, a long one";
        let mut written = [0; 64];
        let length = BASE64_STANDARD.encode_slice(TEXT, &mut written).unwrap();
        let is_in = |stack: &[u8]| stack.windows(length).any(|part| part == &written[..length]);
        // The control: one that is left there is found.
        assert!(is_in(&stack_after(|| {
            std::hint::black_box(written);
        })));
        let place = Place::new("wiped");
        let service = UnixListener::bind(&place.0).unwrap();
        let send = || set("{}").send_to(&place.0, |_| Ok(TEXT));
        assert!(!is_in(&stack_after(|| drop(send().unwrap()))));
        assert!(is_in(all_of(service.accept().unwrap().0).as_bytes()));
        drop(service);
        assert!(!is_in(&stack_after(|| assert_eq!(send().unwrap_err(), Unsent::NoConnection(libc::ECONNREFUSED)))));
    }

    #[test]
    fn what_a_service_said_before_it_closed_is_heard() {
        let (ours, mut theirs) = UnixStream::pair().unwrap();
        theirs.write_all(b"why\0").unwrap();
        drop(theirs);
        assert_eq!(all_of(hand_over(ours, b"m\0")), "why\0");
    }

    #[test]
    fn a_service_that_did_not_take_it_whole_waits_for_no_more() {
        let (ours, mut theirs) = UnixStream::pair().unwrap();
        ours.set_nonblocking(true).unwrap();
        theirs.set_read_timeout(Some(std::time::Duration::from_secs(5))).unwrap();
        let message = vec![b'm'; 1 << 24];
        let _ours = hand_over(ours, &message);
        let mut taken = vec![];
        theirs.read_to_end(&mut taken).unwrap();
        assert!(!taken.is_empty() && taken.len() < message.len());
    }

    const FILE: &str = include_str!("../../../../os/accounts/com.rougeos.Accounts.varlink");
    const EXAMPLES: &str = include_str!("../../../../os/accounts/examples.jsonl");

    /// By the interface's own rule: each parameter named `password`, or with a name that ends in `_password`,
    /// is one, and no other is.
    fn is_password(parameter: &str) -> bool {
        parameter == "password" || parameter.ends_with("_password")
    }

    /// The methods of an interface that take a password, each with its passwords in order.
    fn password_methods(interface: &str) -> Vec<(String, Vec<String>)> {
        let text = interface.lines().map(|line| line.split('#').next().unwrap_or_default()).collect::<Vec<_>>().join(" ");
        let of = |method: &str| {
            let (name, rest) = method.split_once('(').unwrap();
            let parameters = rest.split("->").next().unwrap().split([',', '(', ')']);
            let names = parameters.filter_map(|p| Some(p.split_once(':')?.0.trim().to_owned()));
            (name.trim().to_owned(), names.filter(|name| is_password(name)).collect::<Vec<_>>())
        };
        text.split("method ").skip(1).map(of).filter(|(_, passwords)| !passwords.is_empty()).collect()
    }

    fn sorted(mut methods: Vec<(String, Vec<String>)>) -> Vec<(String, Vec<String>)> {
        methods.sort();
        methods
    }

    #[test]
    fn the_list_is_the_services_own() {
        assert!(FILE.lines().any(|line| line == "interface com.rougeos.Accounts"));
        // Where it listens is said there in words: a line of its own, whole.
        let asking = FILE.lines().find_map(|line| line.trim_start_matches('#').trim().strip_prefix("Asking:")).unwrap();
        let socket = asking.trim_start().split([',', ' ']).next().unwrap();
        assert!(CALLS.iter().all(|l| l.interface == "com.rougeos.Accounts" && l.socket == socket), "{socket}");
        let ours = CALLS.iter().map(|l| (l.method.to_owned(), l.passwords.iter().map(|&name| name.to_owned()).collect()));
        assert_eq!(sorted(ours.collect()), sorted(password_methods(FILE)));
    }

    #[test]
    fn a_new_password_in_the_services_file_is_not_missed() {
        let of = |parameters: &str| {
            password_methods(&format!(
                "interface a.B\n# method Old(password: string) -> ()\nmethod Change(revision: int) -> (password: string)\nmethod New({parameters}) -> ()\n"
            ))
        };
        let new = |passwords: &[&str]| vec![("New".to_owned(), passwords.iter().map(|&name| name.to_owned()).collect::<Vec<_>>())];
        assert_eq!(of("revision: int, password: string"), new(&["password"]));
        assert_eq!(of("password: string,\n  pin_password: ?string"), new(&["password", "pin_password"]));
        assert_eq!(of("secret: (revision: int, own_password: string)"), new(&["own_password"]));
        assert!(of("passwords: int, password_hint: string").is_empty());
    }

    /// Each example of a call that takes a password, made from what was typed, is the example.
    fn decoded(text: &str) -> String {
        let mut bytes = vec![0; text.len()];
        let length = BASE64_STANDARD.decode_slice(text, &mut bytes).unwrap();
        String::from_utf8(bytes[..length].to_vec()).unwrap()
    }

    #[test]
    fn a_call_is_the_services_own_example() {
        let mut made = vec![];
        for line in EXAMPLES.lines() {
            let example: Value = serde_json::from_str(line).unwrap();
            let Some(request) = example.get("request") else { continue };
            let method = request["method"].as_str().unwrap();
            let (passwords, others): (Map<_, _>, Map<_, _>) = request["parameters"].as_object().unwrap().clone().into_iter().partition(|(name, _)| is_password(name));
            let typed: Vec<(String, String)> = passwords.into_iter().map(|(name, value)| (name, decoded(value.as_str().unwrap()))).collect();
            let keys = typed.iter().enumerate().map(|(key, (name, _))| (name.clone(), key as u64)).collect();
            let call = PasswordCall::new(method, &Value::Object(others).to_string(), &keys);
            if typed.is_empty() {
                assert!(call.is_err(), "{method}");
                continue;
            }
            let call = call.unwrap();
            let texts: Vec<_> = call.keys.iter().map(|&(name, key)| (name, typed[key as usize].1.as_str())).collect();
            let mut block = [0; MAX_CALL_BYTES + 1];
            let length = call.write(&texts, &mut block).unwrap();
            assert_eq!(serde_json::from_slice::<Value>(&block[..length - 1]).unwrap(), *request, "{}", example["name"]);
            made.push(call.listed.method);
        }
        made.dedup();
        assert_eq!(made.len(), CALLS.len(), "{made:?}");
    }
}
