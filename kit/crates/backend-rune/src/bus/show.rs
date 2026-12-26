//! "Show in Files" (T1041; docs/proposals/show-in-files.md), both ways. Files serves
//! `com.rougeos.ShowItem1` beside its launches, for any program of the person's that is in no
//! sandbox; an app that asks starts Files and calls it ([`ask`]). What a request may hold, its one
//! place at a time and its times are `kit_core::show_requests`.
//!
//! A call here is no launch: it opens no window, and a start by the bus that gets one goes on
//! without any. The window comes forward only when the app's code says so.

use kit_core::apps::{FILES, Handing};
use kit_core::opens::Within;
use kit_core::show_requests::{self, Answer, MAX_BODY_BYTES, ShowRequest, requests};

use super::*;

const INTERFACE: &str = "com.rougeos.ShowItem1";
/// The app is quitting and its code never had the request: sent again, to the next process.
const ENDING: &str = "com.rougeos.ShowItem1.Error.Ending";
/// The caller has asked too often.
const BUSY: &str = "com.rougeos.ShowItem1.Error.Busy";
const DENIED: &str = "org.freedesktop.DBus.Error.AccessDenied";
const SIGNATURE: &str = "ayayayaya{sv}";

/// `com.rougeos.ShowItem1`.
pub(super) struct Show {
    callers: Arc<Callers>,
    shared: Arc<Shared>,
    /// Read as the app claims its name, before its code can change this process's variables.
    home: Within,
    stuck: Stuck,
    rate: Mutex<Rate>,
    said: Mutex<Said>,
}

impl Show {
    /// For Files outside a sandbox, and none for any other app.
    pub(super) fn serves(id: &str, sandbox: &Sandbox) -> bool {
        id == FILES && matches!(sandbox, Sandbox::None)
    }

    pub(super) fn new(callers: Arc<Callers>, shared: Arc<Shared>) -> Show {
        let home = std::env::var_os("HOME").map(PathBuf::from);
        let home = Within::parse("home", home.as_deref()).expect("a place there is");
        // Its own count of looks stuck in the kernel: ones that hang keep nothing else from being read.
        Show { callers, shared, home, stuck: Stuck::default(), rate: Mutex::default(), said: Mutex::default() }
    }

    /// Whether the caller may be heard at all, by the rules of a launch: asked before anything of
    /// its call is read. A call that is not read can only be answered with an error (the bus library
    /// refuses a reply that leaves arguments behind), so these two refusals are errors on the bus.
    /// Who it is, as the rate knows it.
    fn may_ask(&self, unique: &str) -> Result<String, MethodError> {
        let checked = self.callers.check(unique).and_then(|(cgroup, now)| {
            let key = launch::rate_key(&cgroup, unique).to_string();
            self.rate.lock().unwrap().allow(&key, now).map_err(|why| NotTaken(why, cgroup.clone())).map(|()| key)
        });
        checked.map_err(|NotTaken(why, cgroup)| {
            let (name, message) = if why == Refusal::TooFast { (BUSY, "too many requests") } else { (DENIED, "this caller may not ask") };
            // Its line in the log; the error it makes is not the answer here.
            let _ = refuse(&self.said, "Show", why, unique, &cgroup);
            MethodError::custom(name, message)
        })
    }

    fn show(&self, ctx: &CallContext<'_>, args: &mut Decoder<'_>) -> Result<EncodedBody, MethodError> {
        // Not an `Ending`, which would start it again.
        if requests().is_quit_by_person() {
            return Err(refusal("Closed", "the app was closed"));
        }
        // As a launch is refused: before anything of the call is read.
        let closed = self.shared.closed(&held(&self.shared.gate), ctx);
        if let Some(closed) = closed {
            return Err(match closed {
                super::Answer::Ending => MethodError::custom(ENDING, "the app is ending, and has not begun with this"),
                _ => refusal("DidNotStart", "the app did not start"),
            });
        }
        let unique = ctx.sender().unwrap_or("").to_string();
        let caller = self.may_ask(&unique)?;
        if args.remaining() > MAX_BODY_BYTES {
            return Err(refusal("Failed", "the request is too long"));
        }
        let [folder, name, folder_identity, item_identity] =
            [Vec::<u8>::decode(args)?, Vec::<u8>::decode(args)?, Vec::<u8>::decode(args)?, Vec::<u8>::decode(args)?];
        launch::check_platform_data(args.remaining()).map_err(|_| refusal("Failed", "the platform data is too long"))?;
        // The press and the asker's deadline, and nothing else of it.
        let platform_data = VarDict::decode(args)?;
        let (token, by) = (token(&platform_data), deadline(&platform_data));
        let request = show_requests::read(folder, name, folder_identity, item_identity).map_err(|rule| {
            // Once a second at most, however often it is sent.
            if self.said.lock().unwrap().allow(&Refusal::BadInput, Instant::now()).is_some() {
                eprintln!("kit: a request to show an item is not taken: {rule}");
            }
            refusal("Failed", rule)
        })?;
        // Only a request that is well formed keeps a start with no window running.
        self.shared.goes_on();
        let Some(reply) = ctx.defer() else { return Err(MethodError::failed("the call's reply was taken already")) };
        let promised = Promised::new(&self.shared);
        let answered = Box::new(move |answer: Option<Answer>| {
            let body = match answer {
                Some(answer) => EncodedBody::encode(&answer.words()).map_err(MethodError::from),
                None => Err(MethodError::custom(ENDING, "the app is quitting, and has not begun with this")),
            };
            send(&promised.0, reply, body);
        });
        let Some(id) = requests().begin(request.clone(), token, caller, by, answered) else { return Ok(EncodedBody::empty()) };
        // Off this thread: the folder is on a disk, and the request's times are waited for.
        let (home, stuck, callers) = (self.home.clone(), self.stuck.clone(), Arc::clone(&self.callers));
        let look = move || {
            requests().checked(id, show_requests::check_home(&home, &request, &stuck));
            requests().wait(id, || callers.is_there(&unique));
        };
        if std::thread::Builder::new().name("kit-show".into()).spawn(look).is_err() {
            requests().checked(id, Err(Answer::NoAnswer));
            // Returns at once, or ends one whose time went by.
            requests().wait(id, || true);
        }
        // Not sent: the call is deferred.
        Ok(EncodedBody::empty())
    }
}

impl Interface for Show {
    fn name(&self) -> &'static str {
        INTERFACE
    }

    fn introspect_methods(&self, out: &mut String) {
        out.push_str(
            "    <method name=\"Show\"><arg name=\"folder\" type=\"ay\" direction=\"in\"/><arg name=\"name\" type=\"ay\" direction=\"in\"/><arg name=\"folder_identity\" type=\"ay\" direction=\"in\"/><arg name=\"item_identity\" type=\"ay\" direction=\"in\"/><arg name=\"platform_data\" type=\"a{sv}\" direction=\"in\"/><arg name=\"kind\" type=\"s\" direction=\"out\"/><arg name=\"reason\" type=\"s\" direction=\"out\"/></method>\n",
        );
    }

    fn expected_method_signature(&self, member: &str) -> Option<&'static str> {
        (member == "Show").then_some(SIGNATURE)
    }

    fn call(&self, ctx: &CallContext<'_>, member: &str, args: &mut Decoder<'_>) -> Result<EncodedBody, MethodError> {
        match member {
            "Show" => self.show(ctx, args),
            _ => Err(MethodError::unknown_method(member)),
        }
    }
}

/// What `did_not_start` serves in Files' place: a start that failed, not a Files without the request.
pub(super) struct DidNotShow;

impl Interface for DidNotShow {
    fn name(&self) -> &'static str {
        INTERFACE
    }

    fn call(&self, _ctx: &CallContext<'_>, _member: &str, _args: &mut Decoder<'_>) -> Result<EncodedBody, MethodError> {
        Err(refusal("DidNotStart", "the app did not start"))
    }
}

/// The asker's deadline, on the clock that both processes read (CLOCK_MONOTONIC): it can only
/// shorten what there is here.
const DEADLINE: &str = "kit-deadline-us";

fn deadline(platform_data: &VarDict) -> Option<Instant> {
    let Some(Value::U64(at)) = platform_data.get(DEADLINE).cloned().map(Value::into_unwrapped) else { return None };
    let left = Duration::from_micros(at.saturating_sub(monotonic_us()));
    Some(Instant::now() + left.min(show_requests::ASK_WITHIN))
}

fn refusal(name: &str, message: &str) -> MethodError {
    MethodError::custom(format!("{INTERFACE}.Error.{name}"), message)
}

/// Sends `item` to `owner`, Files, and reads its answer, waited for until `until`. None when it is
/// known not to have reached the app, which was ending: another process may take its name.
pub(super) fn ask(conn: &Connection, owner: &str, path: &str, item: &ShowRequest, platform_data: &VarDict, until: Instant, handing: &Handing) -> Option<Answer> {
    if !handing.may_go() {
        return Some(Answer::NoAnswer);
    }
    // Read once all else is done: the call waits for what is left and no longer.
    let left = until.saturating_duration_since(Instant::now());
    // Files may take as long as this: with less left it is not asked.
    if left < show_requests::START_WITHIN + show_requests::ANSWER_WITHIN {
        return Some(Answer::NoAnswer);
    }
    let mut platform_data = platform_data.clone();
    platform_data.insert(DEADLINE.into(), Value::U64(monotonic_us() + left.as_micros() as u64));
    let body = (item.folder.clone(), item.name.clone(), item.folder_identity.clone(), item.item_identity.clone(), platform_data);
    let answer: Result<(String, String), _> = conn.call(Some(owner), path, Some(INTERFACE), "Show", &body, left);
    let e = match answer {
        Ok((kind, reason)) => return Some(Answer::from_words(&kind, &reason)),
        Err(e) => e,
    };
    let name = call_error(&e);
    match name.as_deref() {
        // A Files built before this.
        Some("org.freedesktop.DBus.Error.UnknownMethod" | "org.freedesktop.DBus.Error.UnknownInterface" | "org.freedesktop.DBus.Error.UnknownObject") => Some(Answer::NotSupported),
        Some(DENIED) => Some(Answer::NotAllowed),
        Some(BUSY) => Some(Answer::Busy),
        _ if name.as_deref() == Some(ENDING) || matches!(launch::after_call(name.as_deref()), AfterCall::Retry) => {
            handing.did_not_arrive();
            None
        }
        _ => Some(Answer::NoAnswer),
    }
}
