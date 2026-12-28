//! Another app's Open and Save dialogs, as the desktop's portal service asks Files for them (T935;
//! desktop/portal/docs/file-dialogs.md, sections 3 to 6). Served beside the app's launches, on the same connection
//! and thread. What a request may hold, and what becomes of it, is `kit_core::file_requests`.
//!
//! A call here is no launch: it opens no window, and a start by the bus that gets one goes on without any.

use std::collections::HashSet;

use kit_core::apps::{self, Disks, FILES, Places};
use kit_core::file_requests::{Access, Answer, Choice, Field, Listed, MAX_BODY_BYTES, NotTaken, read, requests};

use super::*;

/// The one caller.
const SERVICE: &str = "org.freedesktop.impl.portal.desktop.rouge";
const INTERFACE: &str = "com.rougeos.FileDialogs1";
/// For the name of the app that asks. Past it, the dialog names none.
const NAME_WITHIN: Duration = Duration::from_secs(2);
/// Of unknown keys, each with its line in the log.
const MAX_TOLD: usize = 32;

/// Who has the service's name, followed on the app's own connection.
pub(super) struct Service {
    changes: SubscriptionId,
    owner: Mutex<Option<String>>,
}

impl Service {
    /// For Files outside a sandbox, and none for any other app. Asked for before the app's name is, so that no
    /// call can come before it.
    pub(super) fn follow(conn: &Connection, id: &str, sandbox: &Sandbox) -> Option<Arc<Service>> {
        if id != FILES || !matches!(sandbox, Sandbox::None) {
            return None;
        }
        let rule = MatchRule::signal().sender(BUS).path(BUS_PATH).interface(BUS).member("NameOwnerChanged").arg(0, SERVICE);
        // The changes first, so that none is missed after the answer.
        let followed = conn.subscribe(rule, SETUP_WITHIN).and_then(|changes| {
            let owner = match conn.call::<_, String>(Some(BUS), BUS_PATH, Some(BUS), "GetNameOwner", &(SERVICE,), SETUP_WITHIN) {
                Ok(owner) => Some(owner),
                Err(e) if e.error_name() == Some(NAME_HAS_NO_OWNER) => None,
                Err(e) => return Err(e),
            };
            Ok(Arc::new(Service { changes, owner: Mutex::new(owner) }))
        });
        followed.map_err(|e| eprintln!("kit: {id} cannot follow the desktop's portal service ({}): it shows no dialogs for other apps", launch::printable(&e.to_string()))).ok()
    }

    /// Reads what changed. The requests of a service that is gone end.
    pub(super) fn read(&self, conn: &Connection) {
        while let Some(change) = conn.try_next_signal(self.changes) {
            // The sender a rule names is checked here too.
            if change.header.sender.as_deref() != Some(BUS) {
                continue;
            }
            let Ok((_, _, owner)) = change.decode_body::<(String, String, String)>() else { continue };
            let owner = Some(owner).filter(|owner| !owner.is_empty());
            // Let go before the requests end: their answers are sent.
            let is_other = std::mem::replace(&mut *held(&self.owner), owner.clone()) != owner;
            if is_other {
                requests().service_gone();
            }
        }
    }

    fn is(&self, unique: &str) -> bool {
        held(&self.owner).as_deref() == Some(unique)
    }
}

/// `com.rougeos.FileDialogs1`.
pub(super) struct Dialogs {
    service: Arc<Service>,
    callers: Arc<Callers>,
    shared: Arc<Shared>,
    /// Read as the app claims its name, before its code can change this process's variables.
    places: Arc<Places>,
    disks: Arc<Disks>,
    /// The keys of requests that were passed over: each is told once.
    passed_over: Mutex<HashSet<String>>,
}

impl Dialogs {
    pub(super) fn new(service: Arc<Service>, callers: Arc<Callers>, shared: Arc<Shared>) -> Dialogs {
        Dialogs { service, callers, shared, places: Arc::new(Places::from_env()), disks: Arc::default(), passed_over: Mutex::default() }
    }

    fn choose(&self, ctx: &CallContext<'_>, args: &mut Decoder<'_>) -> Result<EncodedBody, MethodError> {
        if args.remaining() > MAX_BODY_BYTES {
            return Err(refusal("Failed", "the request is too long"));
        }
        let (id, kind, table) = (String::decode(args)?, String::decode(args)?, VarDict::decode(args)?);
        let fields = table.into_iter().map(|(key, value)| (key, field(value))).collect();
        let request = read(id.clone(), &kind, fields).map_err(|why| match why {
            NotTaken::NotSupported => error(&Answer::NotSupported),
            NotTaken::Broken(rule) => {
                eprintln!("kit: a request for a file dialog is not taken: {rule}");
                refusal("Failed", rule)
            }
        })?;
        self.tell(&request.passed_over);
        let app = request.app_id.clone();
        let Some(reply) = ctx.defer() else { return Err(MethodError::failed("the call's reply was taken already")) };
        let shared = Arc::clone(&self.shared);
        if !requests().begin(request, Box::new(move |answer| send(&shared, reply, answered(answer)))) {
            // Refused, and answered so: another request may have the id.
            return Ok(EncodedBody::empty());
        }
        let Some(app) = app else {
            requests().named(&id, None);
            return Ok(EncodedBody::empty());
        };
        // Off this thread: the installed apps are on a disk.
        let (places, disks, of) = (Arc::clone(&self.places), Arc::clone(&self.disks), id.clone());
        let look = move || requests().named(&of, apps::name_of(&app, NAME_WITHIN, &places, &disks));
        if std::thread::Builder::new().name("kit-dialog-app".into()).spawn(look).is_err() {
            requests().named(&id, None);
        }
        // Not sent: the call is deferred.
        Ok(EncodedBody::empty())
    }
}

impl Dialogs {
    /// The keys are the service's own words, never the asking app's.
    fn tell(&self, passed_over: &[String]) {
        let mut told = held(&self.passed_over);
        for key in passed_over.iter().map(|key| launch::printable(key)) {
            if told.len() < MAX_TOLD && !told.contains(&key) {
                eprintln!("kit: a request for a file dialog has the key {key}, or a value of it, that is not known here: it is passed over");
                told.insert(key);
            }
        }
    }
}

impl Interface for Dialogs {
    fn name(&self) -> &'static str {
        INTERFACE
    }

    fn introspect_methods(&self, out: &mut String) {
        out.push_str(
            "    <method name=\"Choose\"><arg name=\"id\" type=\"s\" direction=\"in\"/><arg name=\"kind\" type=\"s\" direction=\"in\"/><arg name=\"request\" type=\"a{sv}\" direction=\"in\"/><arg name=\"outcome\" type=\"s\" direction=\"out\"/><arg name=\"answer\" type=\"a{sv}\" direction=\"out\"/></method>\n\
             \x20   <method name=\"Close\"><arg name=\"id\" type=\"s\" direction=\"in\"/></method>\n\
             \x20   <method name=\"Alive\"><arg name=\"requests\" type=\"a(su)\" direction=\"out\"/></method>\n",
        );
    }

    fn expected_method_signature(&self, member: &str) -> Option<&'static str> {
        match member {
            "Choose" => Some("ssa{sv}"),
            "Close" => Some("s"),
            "Alive" => Some(""),
            _ => None,
        }
    }

    fn call(&self, ctx: &CallContext<'_>, member: &str, args: &mut Decoder<'_>) -> Result<EncodedBody, MethodError> {
        let unique = ctx.sender().unwrap_or("");
        self.service.read(ctx.conn);
        if !self.service.is(unique) || self.callers.check(unique).is_err() {
            return Err(MethodError::custom("org.freedesktop.DBus.Error.AccessDenied", "only the desktop's portal service may ask"));
        }
        self.shared.goes_on();
        match member {
            "Choose" => self.choose(ctx, args),
            "Close" => {
                requests().close(&String::decode(args)?);
                Ok(EncodedBody::empty())
            }
            "Alive" => {
                let Some(reply) = ctx.defer() else { return Err(MethodError::failed("the call's reply was taken already")) };
                let shared = Arc::clone(&self.shared);
                requests().ask(Box::new(move |list| send(&shared, reply, listed(list))));
                Ok(EncodedBody::empty())
            }
            _ => Err(MethodError::unknown_method(member)),
        }
    }
}

fn listed(list: Result<Listed, Answer>) -> Result<EncodedBody, MethodError> {
    let list: Vec<(String, u32)> = list.map_err(|refused| error(&refused))?.into_iter().map(|(id, dialog)| (id, dialog as u32)).collect();
    Ok(EncodedBody::encode(&(list,))?)
}

fn answered(answer: Answer) -> Result<EncodedBody, MethodError> {
    match answer {
        Answer::Chosen(choice, filter, access) => Ok(EncodedBody::encode(&("chosen", chosen(choice, filter, access)))?),
        Answer::Canceled => Ok(EncodedBody::encode(&("canceled", VarDict::new()))?),
        refused => Err(error(&refused)),
    }
}

fn error(answer: &Answer) -> MethodError {
    match answer {
        Answer::NotSupported => refusal("NotSupported", "this app does not show such a dialog"),
        Answer::Ending => refusal("Ending", "the app is quitting, and has not begun with this"),
        _ => refusal("Failed", "there is no answer"),
    }
}

fn refusal(name: &str, message: &str) -> MethodError {
    MethodError::custom(format!("{INTERFACE}.Error.{name}"), message)
}

fn chosen(choice: Choice, filter: Option<u32>, access: Option<Access>) -> VarDict {
    let items = choice.items.into_iter().map(|item| {
        // One folder for all of them: the first.
        Value::Struct(vec![Value::U32(0), Value::Bytes(item.name), Value::U32(item.there as u32), Value::U64(item.device), Value::U64(item.inode)])
    });
    let mut answer = VarDict::from([
        ("folders".to_string(), Value::Array(Signature::from_static("h"), vec![Value::from(choice.folder)])),
        ("items".to_string(), Value::Array(Signature::from_static("(uayutt)"), items.collect())),
    ]);
    if let Some(filter) = filter {
        answer.insert("filter".into(), Value::U32(filter));
    }
    if let Some(access) = access {
        answer.insert("access".into(), Value::Str(access.word().into()));
    }
    answer
}

/// A value of a request's table, for the core.
fn field(value: Value) -> Field {
    match value.into_unwrapped() {
        Value::Str(text) => Field::Text(text),
        Value::Bytes(bytes) => Field::Bytes(bytes),
        Value::Bool(flag) => Field::Flag(flag),
        Value::U32(number) => Field::Number(number),
        Value::Array(of, items) if of.as_str() == "(sa(us))" => items.into_iter().map(filter).collect::<Option<_>>().map_or(Field::Other, Field::Filters),
        Value::Array(of, items) if of.as_str() == "ay" => {
            let bytes = |item| if let Value::Bytes(bytes) = item { Some(bytes) } else { None };
            items.into_iter().map(bytes).collect::<Option<_>>().map_or(Field::Other, Field::Names)
        }
        _ => Field::Other,
    }
}

/// A filter as the portal has it: `(sa(us))`.
fn filter(value: Value) -> Option<(String, Vec<(u32, String)>)> {
    let Value::Struct(filter) = value else { return None };
    let Ok([Value::Str(name), Value::Array(_, entries)]) = <[Value; 2]>::try_from(filter) else { return None };
    let entry = |entry| {
        let Value::Struct(entry) = entry else { return None };
        let Ok([Value::U32(what), Value::Str(text)]) = <[Value; 2]>::try_from(entry) else { return None };
        Some((what, text))
    };
    Some((name, entries.into_iter().map(entry).collect::<Option<_>>()?))
}

#[cfg(test)]
mod sender_tests {
    use std::io::{BufRead, BufReader};
    use std::process::{Command, Stdio};

    use super::*;

    #[test]
    fn the_portal_service_s_owner_is_the_bus_s_word_alone() {
        let mut daemon = Command::new("dbus-daemon").args(["--session", "--nofork", "--print-address"]).stdout(Stdio::piped()).spawn().unwrap();
        let mut address = String::new();
        BufReader::new(daemon.stdout.take().unwrap()).read_line(&mut address).unwrap();
        let connect = || Connection::connect_address(address.trim(), SETUP_WITHIN).unwrap();
        let (app, other) = (connect(), connect());
        let service = Service::follow(&app, FILES, &Sandbox::None).unwrap();
        other.emit_signal(app.unique_name(), BUS_PATH, BUS, "NameOwnerChanged", &(SERVICE, "", ":1.99")).unwrap();
        other.name_has_owner(SERVICE, SETUP_WITHIN).unwrap();
        app.name_has_owner(SERVICE, SETUP_WITHIN).unwrap();
        service.read(&app);
        let taken = service.is(":1.99");
        daemon.kill().ok();
        daemon.wait().ok();
        assert!(!taken);
    }
}
