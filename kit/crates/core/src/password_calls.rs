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

use crate::NodeId;

/// The longest call a service of ours takes, without its zero byte (os/docs/service.md).
const MAX_CALL_BYTES: usize = 4096;

/// A parameter that is a password: a string of its own, base64 of what was typed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Typed {
    name: &'static str,
    /// It is a new one, so its person types it twice. It goes out only with a field there that repeats it.
    is_twice: bool,
}

/// One that there is already, which the service or what it speaks to knows.
const OWN: Typed = Typed { name: "password", is_twice: false };

const fn new(name: &'static str) -> Typed {
    Typed { name, is_twice: true }
}

struct Listed {
    interface: &'static str,
    /// Where its service listens: the whole path.
    socket: &'static str,
    method: &'static str,
    passwords: &'static [Typed],
    /// Its answer has a recovery key, which is read here and never given to the app
    /// ([`crate::recovery_keys`]).
    makes_key: bool,
}

const fn accounts(method: &'static str, passwords: &'static [Typed]) -> Listed {
    Listed { interface: "com.rougeos.Accounts", socket: "/run/rouge/accounts-ask", method, passwords, makes_key: false }
}

const fn accounts_key(method: &'static str, passwords: &'static [Typed]) -> Listed {
    Listed { makes_key: true, ..accounts(method, passwords) }
}

/// The password here is the network's: typed once, since the network says whether it is the right one.
const fn network(method: &'static str) -> Listed {
    Listed { interface: "com.rougeos.Network", socket: "/run/rouge-network/socket", method, passwords: &[OWN], makes_key: false }
}

/// Every call that takes a password.
const CALLS: [Listed; 12] = [
    accounts("SetPassword", &[OWN, new("new_password")]),
    accounts_key("NewRecoveryKey", &[OWN]),
    accounts("RemoveOwn", &[OWN]),
    accounts_key("Add", &[OWN, new("first_password")]),
    accounts("Remove", &[OWN]),
    accounts("SetAdministrator", &[OWN]),
    accounts_key("Protect", &[OWN]),
    accounts("Unprotect", &[OWN]),
    accounts("ResetPassword", &[OWN, new("new_password")]),
    // To turn it on. Off takes no password, and does not go this way.
    accounts("SetDevMode", &[OWN]),
    network("Join"),
    network("JoinSaved"),
];

/// A password field as the app's side has it: its node, and the password that this has to be the field of
/// ([`crate::props::Password`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Field {
    pub id: NodeId,
    pub key: u64,
}

impl Field {
    /// From JavaScript's numbers, if they are such: whole, and in range.
    pub fn new(id: f64, key: f64) -> Option<Field> {
        let is_whole = |number: f64, most: f64| number.fract() == 0.0 && (1.0..=most).contains(&number);
        (is_whole(id, NodeId::MAX.into()) && is_whole(key, 9_007_199_254_740_991.0)).then_some(Field { id: id as NodeId, key: key as u64 })
    }
}

/// A call as the interface asks for it, with its password fields in the place of what they hold.
pub struct PasswordCall {
    listed: &'static Listed,
    /// In the list's order. Of each, its field, and after it those that have to hold the same.
    fields: Vec<(Typed, Vec<Field>)>,
    /// The other parameters, as they follow a password's in the message: each with a comma before it.
    others: String,
}

/// Why nothing went out.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unsent {
    /// A field is empty or gone, its time has run out, or the app's side and the tree do not have the same ones.
    NoPassword,
    /// A field and those that repeat it do not hold the same, or a new password has none that does.
    NotSame,
    TooLong,
    /// The system's own number for why there is no connection.
    NoConnection(i32),
}

/// Told once of what came of a call, on whatever thread: the connection it went out on, for the answer.
pub type Done = Box<dyn FnOnce(Result<OwnedFd, Unsent>) + Send>;

impl PasswordCall {
    /// `method`: with its interface's name. `others`: the other parameters, a JSON object. `fields`: each
    /// password's parameter and its field, and after it those that have to hold the same, if all are fields. Or
    /// what the app did wrong, in which nothing it gave is repeated but names.
    pub fn new(method: &str, others: &str, fields: &HashMap<String, Option<Vec<Field>>>) -> Result<PasswordCall, String> {
        let is_it = |l: &&Listed| method.strip_prefix(l.interface).and_then(|m| m.strip_prefix('.')) == Some(l.method);
        let listed = CALLS.iter().find(is_it).ok_or("this call takes no password (kit_core::password_calls)")?;
        let others: Map<String, Value> = serde_json::from_str(others).map_err(|_| "the parameters are not an object")?;
        if let Some(Typed { name, .. }) = listed.passwords.iter().find(|p| others.contains_key(p.name)) {
            return Err(format!("{method}: `{name}` is a password, which is given as the field's own (usePassword)"));
        }
        let given = |p: &Typed| fields.get(p.name)?.clone().filter(|alike| !alike.is_empty());
        let found: Vec<_> = listed.passwords.iter().filter_map(|p| Some((*p, given(p)?))).collect();
        let is_each_its_own = found.iter().enumerate().all(|(n, (_, alike))| found[..n].iter().all(|(_, other)| other[0].id != alike[0].id));
        if found.len() != listed.passwords.len() || found.len() != fields.len() || !is_each_its_own {
            let names: Vec<_> = listed.passwords.iter().map(|p| p.name).collect();
            return Err(format!("{method}: its passwords are {}, each with a field of its own", names.join(", ")));
        }
        let mut text = Value::Object(others).to_string();
        text.pop();
        // `{` alone, or `{` and what a comma belongs before.
        let others = if text.len() > 1 { text.replacen('{', ",", 1) } else { String::new() };
        Ok(PasswordCall { listed, fields: found, others })
    }

    /// Its answer has a recovery key: whoever has the connection reads it with
    /// [`crate::recovery_keys::read_answer`].
    pub fn makes_key(&self) -> bool {
        self.listed.makes_key
    }

    /// One of its fields: the others are in the same window.
    pub fn first_field(&self) -> Field {
        self.fields[0].1[0]
    }

    /// Sends it, with what each password's field holds, and waits for nothing: a service whose queue is full
    /// is `EAGAIN`. `text_of`: what a field and those after it all hold, and not nothing. It is told whether
    /// there has to be one after it.
    pub fn send<'a>(&self, text_of: impl Fn(&[Field], bool) -> Result<&'a str, Unsent>) -> Result<OwnedFd, Unsent> {
        // For the behaviour checks' build only: the socket of a stand-in.
        #[cfg(feature = "test-hooks")]
        if let Some(path) = std::env::var_os("KIT_TEST_PASSWORD_SOCKET") {
            return self.send_to(Path::new(&path), text_of);
        }
        self.send_to(Path::new(self.listed.socket), text_of)
    }

    fn send_to<'a>(&self, socket: &Path, text_of: impl Fn(&[Field], bool) -> Result<&'a str, Unsent>) -> Result<OwnedFd, Unsent> {
        let mut block = Zeroizing::new([0; MAX_CALL_BYTES + 1]);
        let texts = self.fields.iter().map(|(p, alike)| Ok((p.name, text_of(alike, p.is_twice)?))).collect::<Result<Vec<_>, Unsent>>()?;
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
    // A program started between the two calls has it too: macOS cannot do both in one.
    #[cfg(not(target_os = "linux"))]
    // SAFETY: the descriptor is open, and the call takes no pointer.
    if unsafe { libc::fcntl(socket.as_raw_fd(), libc::F_SETFD, libc::FD_CLOEXEC) } < 0 {
        return Err(io::Error::last_os_error());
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

    /// Each with the key 7 above its node's number, and none that has to hold the same.
    fn fields(fields: &[(&str, f64)]) -> HashMap<String, Option<Vec<Field>>> {
        fields.iter().map(|&(name, id)| (name.to_owned(), Field::new(id, id + 7.0).map(|field| vec![field]))).collect()
    }

    fn set(others: &str) -> PasswordCall {
        PasswordCall::new(SET, others, &fields(&[("password", 7.0), ("new_password", 8.0)])).unwrap()
    }

    /// Only the new password is one that needs its repetition.
    fn typed(alike: &[Field], is_twice: bool) -> Result<&'static str, Unsent> {
        assert_eq!(alike, [if is_twice { Field { id: 8, key: 15 } } else { Field { id: 7, key: 14 } }]);
        Ok(if is_twice { "é\"\\j" } else { "mzkq" })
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
        let both = [("password", 7.0), ("new_password", 8.0)];
        let refused = |method: &str, others: &str, given: &[(&str, f64)]| PasswordCall::new(method, others, &fields(given)).err().unwrap();
        for method in ["com.rougeos.Accounts.Change", "com.rougeos.AccountsXSetPassword", "SetPassword", "com.rougeos.Other.SetPassword", ""] {
            assert!(refused(method, "{}", &both).contains("takes no password"));
        }
        let given = [&both[..1], &[], &[both[0], ("display_name", 8.0)], &[both[0], both[1], ("display_name", 9.0)], &[both[0], ("new_password", 7.0)]];
        for given in given {
            assert!(refused(SET, "{}", given).contains("its passwords are password, new_password, each with a field"));
        }
        // A number that is none of a field's is not taken for the one beside it.
        for number in [8.5, 0.0, -8.0, f64::NAN, f64::INFINITY, 4294967304.0] {
            assert!(refused(SET, "{}", &[both[0], ("new_password", number)]).contains("each with a field"), "{number}");
        }
        assert_eq!([Field::new(8.0, 8.5), Field::new(8.0, 0.0), Field::new(8.0, 9007199254740992.0)], [None; 3]);
        let mut none = fields(&both);
        none.insert("new_password".to_owned(), Some(vec![]));
        assert!(PasswordCall::new(SET, "{}", &none).err().unwrap().contains("each with a field"));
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
        let sent = |others: &str, new: Result<&'static str, Unsent>| set(others).send_to(&place.0, |alike, _| if alike[0].id == 7 { Ok("m") } else { new });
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
        assert!((1..64).contains(&held.len()));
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
        // The control: a block like the message's that is left there is found. The compiler keeps it, in an
        // optimized build too, since it does not know who reads it.
        assert!(is_in(&stack_after(|| {
            let mut block = [0; MAX_CALL_BYTES + 1];
            block[..length].copy_from_slice(&written[..length]);
            std::hint::black_box(&mut block);
        })));
        let place = Place::new("wiped");
        let service = UnixListener::bind(&place.0).unwrap();
        let send = || set("{}").send_to(&place.0, |_, _| Ok(TEXT));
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

    /// Each service of the list: its interface's name, its file and its examples.
    const SERVICES: [(&str, &str, &str); 2] = [
        ("com.rougeos.Accounts", include_str!("../../../../os/accounts/com.rougeos.Accounts.varlink"), include_str!("../../../../os/accounts/examples.jsonl")),
        ("com.rougeos.Network", include_str!("../../../../os/services/network/com.rougeos.Network.varlink"), include_str!("../../../../os/services/network/examples.jsonl")),
    ];

    /// By the interface's own rule: each parameter named `password`, or with a name that ends in `_password`,
    /// is one, and no other is.
    fn is_password(parameter: &str) -> bool {
        parameter == "password" || parameter.ends_with("_password")
    }

    /// The methods of an interface, each with the names of its parameters in order.
    fn methods(interface: &str) -> Vec<(String, Vec<String>)> {
        let text = interface.lines().map(|line| line.split('#').next().unwrap_or_default()).collect::<Vec<_>>().join(" ");
        let of = |method: &str| {
            let (name, rest) = method.split_once('(').unwrap();
            let parameters = rest.split("->").next().unwrap().split([',', '(', ')']);
            let names = parameters.filter_map(|p| Some(p.split_once(':')?.0.trim().to_owned()));
            (name.trim().to_owned(), names.collect::<Vec<_>>())
        };
        text.split("method ").skip(1).map(of).collect()
    }

    /// Those that take a password, each with its passwords. A password under another name, or inside a
    /// named type, is what each file's own rule forbids.
    fn password_methods(interface: &str) -> Vec<(String, Vec<String>)> {
        let passwords = |(method, names): (String, Vec<String>)| (method, names.into_iter().filter(|name| is_password(name)).collect::<Vec<_>>());
        methods(interface).into_iter().map(passwords).filter(|(_, passwords)| !passwords.is_empty()).collect()
    }

    /// Calls of the list that are ahead of the accounts' file on main, until the base's branch is there
    /// (base/account-reset, T2341; base/dev-mode, T2352). Their examples are the base's, in the package that makes the calls. Once
    /// the file has a call, it is held to it like any other.
    const AHEAD: [&str; 4] = ["Protect", "Unprotect", "ResetPassword", "SetDevMode"];
    const AHEAD_EXAMPLES: &str = include_str!("../../../packages/system/test/accounts-next-examples.jsonl");

    fn is_ahead(file: &str, method: &str) -> bool {
        AHEAD.contains(&method) && methods(file).iter().all(|(name, _)| name != method)
    }

    fn sorted(mut methods: Vec<(String, Vec<String>)>) -> Vec<(String, Vec<String>)> {
        methods.sort();
        methods
    }

    #[test]
    fn the_list_is_the_services_own() {
        for (interface, file, _) in SERVICES {
            assert!(file.lines().any(|line| line == format!("interface {interface}")));
            // Where it listens is said there in words: a line of its own, whole.
            let asking = file.lines().find_map(|line| line.trim_start_matches('#').trim().strip_prefix("Asking:")).unwrap();
            let socket = asking.trim_start().split([',', ' ']).next().unwrap();
            let listed = || CALLS.iter().filter(|l| l.interface == interface);
            assert!(listed().all(|l| l.socket == socket), "{socket}");
            let ours = listed().filter(|l| !is_ahead(file, l.method)).map(|l| (l.method.to_owned(), l.passwords.iter().map(|p| p.name.to_owned()).collect()));
            assert_eq!(sorted(ours.collect()), sorted(password_methods(file)), "{interface}");
        }
        assert!(CALLS.iter().all(|l| SERVICES.iter().any(|(interface, ..)| l.interface == *interface)));
        // The accounts' file calls the one that the service knows `password`. Any other there is new.
        let accounts = CALLS.iter().filter(|l| l.interface == "com.rougeos.Accounts");
        assert!(accounts.flat_map(|l| l.passwords).all(|p| p.is_twice == (p.name != "password")));
    }

    /// What a method of the file says it answers with.
    fn answers(interface: &str, method: &str) -> String {
        let text = interface.lines().map(|line| line.split('#').next().unwrap_or_default()).collect::<Vec<_>>().join(" ");
        let of = text.split("method ").skip(1).find(|m| m.split('(').next().is_some_and(|name| name.trim() == method));
        of.and_then(|m| m.split_once("->")).map_or_else(String::new, |(_, answer)| answer.split(')').next().unwrap_or_default().to_owned())
    }

    #[test]
    fn a_call_that_the_services_file_answers_with_a_key_keeps_it_from_the_app() {
        for l in &CALLS {
            let file = SERVICES.iter().find(|(interface, ..)| *interface == l.interface).unwrap().1;
            // One that the file does not have yet, or not with a key, is held to the list all the same.
            assert!(l.makes_key || !answers(file, l.method).contains("recovery_key"), "{}", l.method);
        }
        let keyed: Vec<_> = CALLS.iter().filter(|l| l.makes_key).map(|l| l.method).collect();
        assert_eq!(keyed, ["NewRecoveryKey", "Add", "Protect"]);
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

    fn decoded(text: &str) -> String {
        let mut bytes = vec![0; text.len()];
        let length = BASE64_STANDARD.decode_slice(text, &mut bytes).unwrap();
        String::from_utf8(bytes[..length].to_vec()).unwrap()
    }

    /// Each example of a call that takes a password, made from what was typed, is the example.
    #[test]
    fn a_call_is_the_services_own_example() {
        let mut made = std::collections::BTreeSet::new();
        let ahead = ("com.rougeos.Accounts", SERVICES[0].1, AHEAD_EXAMPLES);
        for (interface, file, line) in SERVICES.iter().chain([&ahead]).flat_map(|&(interface, file, examples)| examples.lines().map(move |line| (interface, file, line))) {
            let example: Value = serde_json::from_str(line).unwrap();
            let Some(request) = example.get("request") else { continue };
            let method = request["method"].as_str().unwrap();
            let short = method.strip_prefix(interface).and_then(|m| m.strip_prefix('.')).unwrap_or_else(|| panic!("{method} among {interface}'s examples"));
            let (passwords, others): (Map<_, _>, Map<_, _>) = request["parameters"].as_object().unwrap().clone().into_iter().partition(|(name, _)| is_password(name));
            let typed: Vec<(String, String)> = passwords.into_iter().map(|(name, value)| (name, decoded(value.as_str().unwrap()))).collect();
            let fields = typed.iter().zip(1..).map(|((name, _), id)| (name.clone(), Some(vec![Field { id, key: 9 }]))).collect();
            let call = PasswordCall::new(method, &Value::Object(others.clone()).to_string(), &fields);
            if typed.is_empty() {
                assert!(call.is_err(), "{method}");
                continue;
            }
            let call = call.unwrap();
            // The other parameters are the file's too: the example alone would keep an old name.
            if !is_ahead(file, short) {
                let (_, known) = methods(file).into_iter().find(|(name, _)| name == short).unwrap();
                assert!(others.keys().all(|name| known.contains(name)), "{method}: {known:?}");
            }
            let texts: Vec<_> = call.fields.iter().map(|(p, alike)| (p.name, typed[alike[0].id as usize - 1].1.as_str())).collect();
            let mut block = [0; MAX_CALL_BYTES + 1];
            let length = call.write(&texts, &mut block).unwrap();
            assert_eq!(serde_json::from_slice::<Value>(&block[..length - 1]).unwrap(), *request, "{}", example["name"]);
            made.insert((call.listed.interface, call.listed.method));
        }
        assert!(CALLS.iter().all(|l| made.contains(&(l.interface, l.method))), "{made:?}");
    }
}
