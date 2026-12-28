//! The menus of the app's windows on the session bus, for the desktop alone (T741; the design is
//! docs/proposals/app-commands-on-the-desktop.md, "Who may ask an app"). Each window's menus are an object of
//! `com.canonical.dbusmenu`; which one is which window's the compositor is told (menu_address.rs). What an item
//! says, and what has changed, is `kit_core::menu_export`.
//!
//! - **On a connection of its own that has no name**, and never asks for one. An app in a sandbox that may talk
//!   to a name reaches every object of the connection that has it, or once had it: so nothing that is given for
//!   the app's own name leads here.
//! - **Only the desktop is answered:** the present owner of [`DESKTOP`], a name that no app in a sandbox can
//!   have, followed on this same connection. Of a call of anybody else nothing is read. (The bus library answers
//!   `Introspect` and `Ping` itself: they say how many windows have menus, and no word of them.)
//! - **What changes is sent to that owner**, and to nobody else: a signal to everyone would show the
//!   titles to whoever listens. Only of the bar's own titles and of the menus that the desktop has open.
//! - **A press runs the item once**, as its key would, by its number (`Event::MenuItem`). Whether it can run now
//!   is the app's to say, then.
//!
//! All of it is on a thread of its own, so that a bus that is slow holds up no window. It has the last
//! menus that each window published, and none before them.

use std::collections::{BTreeMap, BTreeSet};

use kit_core::NodeId;
use kit_core::menu_export::{BAR, Changed, Item, Said, Says};
use kit_core::protocol::Event;

use super::*;

/// The registrar of menus, which the desktop owns from the session's start.
const DESKTOP: &str = "com.canonical.AppMenu.Registrar";
const INTERFACE: &str = "com.canonical.dbusmenu";
/// The longest call that is read: the names of a few properties.
const CALL_MAX: usize = 4096;

/// A window's menus as it published them last, and its node; none once it is gone.
type Published = Option<(Option<NodeId>, Arc<serde_json::Value>)>;

/// What the drawing thread leaves for the bus's, by the number of the window.
struct Left {
    windows: Mutex<BTreeMap<u32, Published>>,
    wakeup: Wakeup,
}

/// `None`: there is no thread, and there will be none.
static LEFT: OnceLock<Option<Arc<Left>>> = OnceLock::new();

/// What a window's menus are now. The first time, `is_there` hears where the object is, on the bus's thread: the
/// connection's name and the path.
pub(crate) fn publish(window: u32, node: Option<NodeId>, menus: Arc<serde_json::Value>, is_there: fn(u32, String, String)) {
    leave(LEFT.get_or_init(|| start(is_there)), window, Some((node, menus)));
}

/// The window is gone, and its object with it.
pub(crate) fn gone(window: u32) {
    if let Some(left) = LEFT.get() {
        leave(left, window, None);
    }
}

fn leave(left: &Option<Arc<Left>>, window: u32, published: Published) {
    if let Some(left) = left {
        held(&left.windows).insert(window, published);
        left.wakeup.wake();
    }
}

fn start(is_there: fn(u32, String, String)) -> Option<Arc<Left>> {
    let left = Arc::new(Left { windows: Mutex::default(), wakeup: Wakeup::new().ok()? });
    let ours = Arc::clone(&left);
    let serve = move || {
        if let Err(e) = serve(&ours, is_there) {
            eprintln!("kit: the desktop shows no menus of this app from here on ({})", launch::printable(&e.to_string()));
        }
    };
    std::thread::Builder::new().name("kit-menus".into()).spawn(serve).ok()?;
    Some(left)
}

/// Until the connection ends.
fn serve(left: &Left, is_there: fn(u32, String, String)) -> rune_dbus::Result<()> {
    let conn = Connection::session_timeout(SETUP_WITHIN)?;
    // Before any object is there, so that no call can come before it is known who may make it.
    let desktop = Owner::follow(&conn, DESKTOP)?;
    let exported = Arc::new(Exported { desktop, windows: Mutex::default() });
    loop {
        exported.read_owner(&conn);
        for (window, published) in std::mem::take(&mut *held(&left.windows)) {
            let path = format!("/com/rougeos/Menus/{window}");
            let Some((node, menus)) = published else {
                held(&exported.windows).remove(&window);
                conn.remove_interface(&path, INTERFACE);
                continue;
            };
            if exported.publish(&conn, &path, window, node, Item::read(&menus))? {
                conn.serve_at(&path, Menus { exported: Arc::clone(&exported), window });
                is_there(window, conn.unique_name().unwrap_or_default().to_string(), path);
            }
        }
        let mut sources = [PollSource::read(conn.as_fd()), PollSource::read(left.wakeup.as_fd())];
        poll_until(&mut sources, None)?;
        if sources[1].is_readable() {
            // (Before what is left is taken, so that nothing left meanwhile waits for the next.)
            left.wakeup.clear();
        }
        if sources[0].is_readable() {
            conn.pump_incoming()?;
        }
    }
}

/// The menus of a window, as the desktop is told them.
struct Window {
    node: Option<NodeId>,
    menus: Item,
    /// The menus that the desktop has open.
    open: BTreeSet<i32>,
    /// Counts the changes of any menu.
    revision: u32,
}

struct Exported {
    desktop: Owner,
    windows: Mutex<BTreeMap<u32, Window>>,
}

impl Exported {
    /// Hears who the desktop is. Another one has no menu open.
    fn read_owner(&self, conn: &Connection) {
        if self.desktop.read(conn) {
            held(&self.windows).values_mut().for_each(|window| window.open.clear());
        }
    }

    /// A window's menus now: tells the desktop what is new of what it looks at. Whether they are its first.
    fn publish(&self, conn: &Connection, path: &str, window: u32, node: Option<NodeId>, menus: Item) -> rune_dbus::Result<bool> {
        let mut windows = held(&self.windows);
        let Some(window) = windows.get_mut(&window) else {
            windows.insert(window, Window { node, menus, open: BTreeSet::new(), revision: 1 });
            return Ok(true);
        };
        let changed = Changed::between(&window.menus, &menus, &|id| id == BAR || window.open.contains(&id));
        window.node = node;
        window.revision = window.revision.wrapping_add(u32::from(window.menus != menus));
        window.menus = menus;
        window.open.retain(|id| window.menus.find(*id).is_some());
        let revision = window.revision;
        drop(windows);
        let desktop = self.desktop.now();
        let Some(desktop) = desktop.as_deref() else { return Ok(false) };
        if !changed.says.is_empty() {
            let gone: Vec<(i32, &Vec<&str>)> = changed.says.iter().filter(|(_, _, gone)| !gone.is_empty()).map(|(id, _, gone)| (*id, gone)).collect();
            let says: Vec<(i32, VarDict)> = changed.says.iter().filter(|(_, says, _)| !says.is_empty()).map(|(id, says, _)| (*id, table(says, &[]))).collect();
            conn.emit_signal(Some(desktop), path, INTERFACE, "ItemsPropertiesUpdated", &(says, gone))?;
        }
        for menu in changed.items {
            conn.emit_signal(Some(desktop), path, INTERFACE, "LayoutUpdated", &(revision, menu))?;
        }
        Ok(false)
    }
}

/// The object of one window.
struct Menus {
    exported: Arc<Exported>,
    window: u32,
}

impl Interface for Menus {
    fn name(&self) -> &'static str {
        INTERFACE
    }

    fn call(&self, ctx: &CallContext<'_>, member: &str, args: &mut Decoder<'_>) -> Result<EncodedBody, MethodError> {
        // The change of owner may have come with this very call.
        self.exported.read_owner(ctx.conn);
        if !ctx.sender().is_some_and(|sender| self.exported.desktop.is(sender)) {
            return Err(MethodError::custom("org.freedesktop.DBus.Error.AccessDenied", "for the desktop alone"));
        }
        if args.remaining() > CALL_MAX {
            return Err(MethodError::invalid_args("the call is too long"));
        }
        let mut windows = held(&self.exported.windows);
        let Some(window) = windows.get_mut(&self.window) else { return Err(MethodError::failed("the window is gone")) };
        let no_item = || MethodError::invalid_args("no such item");
        match member {
            "GetLayout" => {
                let (id, depth, names) = (i32::decode(args)?, i32::decode(args)?, Vec::<String>::decode(args)?);
                let item = window.menus.find(id).ok_or_else(no_item)?;
                // (Less than none is all of them.)
                let items = items(item, u32::try_from(depth).unwrap_or(u32::MAX), &names);
                Ok(EncodedBody::encode(&(window.revision, (item.id, table(&item.says, &names), items)))?)
            }
            // They are always as they would be shown.
            "AboutToShow" => window.menus.find(i32::decode(args)?).ok_or_else(no_item).and_then(|_| Ok(EncodedBody::encode(&(false,))?)),
            "Event" => {
                let (id, event, _, _) = (i32::decode(args)?, String::decode(args)?, Value::decode(args)?, u32::decode(args)?);
                let item = window.menus.find(id).ok_or_else(no_item)?;
                match event.as_str() {
                    "opened" => {
                        window.open.insert(id);
                    }
                    "closed" => {
                        window.open.remove(&id);
                    }
                    "clicked" if item.is_command() => {
                        let node = window.node;
                        // (The app's code may publish at once.)
                        drop(windows);
                        crate::emit(Event::MenuItem { number: id.unsigned_abs(), root: node });
                    }
                    _ => {}
                }
                Ok(EncodedBody::empty())
            }
            _ => Err(MethodError::unknown_method(member)),
        }
    }
}

/// The items in a menu, and what is in them to this depth.
fn items(menu: &Item, depth: u32, names: &[String]) -> Vec<Value> {
    if depth == 0 {
        return Vec::new();
    }
    let item = |item: &Item| {
        let says = table(&item.says, names).into_iter().map(|(name, said)| (Value::Str(name), said)).collect();
        let says = Value::Dict(Signature::from_static("s"), Signature::from_static("v"), says);
        Value::Struct(vec![Value::I32(item.id), says, Value::Array(Signature::from_static("v"), items(item, depth - 1, names))])
    };
    menu.items.iter().map(item).collect()
}

/// What an item says, in the bus's types. Of nothing but `names`, if there are any.
fn table(says: &Says, names: &[String]) -> VarDict {
    let is_asked = |name: &str| names.is_empty() || names.iter().any(|asked| asked == name);
    says.iter().filter(|(name, _)| is_asked(name)).map(|(name, said)| (name.to_string(), value(said))).collect()
}

fn value(said: &Said) -> Value {
    let text = |text: &String| Value::Str(text.clone());
    match said {
        Said::Text(of) => text(of),
        Said::Is(is) => Value::Bool(*is),
        Said::Number(number) => Value::I32(*number),
        Said::Strokes(strokes) => {
            let keys = |keys: &Vec<String>| Value::Array(Signature::from_static("s"), keys.iter().map(text).collect());
            Value::Array(Signature::from_static("as"), strokes.iter().map(keys).collect())
        }
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn a_layout_goes_as_deep_as_it_is_asked() {
        let menus = Item::read(&json!({ "platform": "mac", "menus": [{ "number": 1, "title": "File", "items": [
            { "number": 2, "kind": "command", "title": "New", "shortcut": "Mod+N", "isEnabled": false },
            { "number": 3, "kind": "submenu", "title": "Recent", "items": [{ "number": 4, "kind": "command", "title": "One", "isEnabled": true }] },
        ] }] }));
        let ids = |of: &[Value]| -> Vec<(Value, usize)> {
            let of = of.iter().map(|item| {
                let Value::Struct(parts) = item else { panic!() };
                let [id, _, Value::Array(_, items)] = parts.as_slice() else { panic!() };
                (id.clone(), items.len())
            });
            of.collect()
        };
        assert_eq!(items(&menus, 0, &[]), []);
        assert_eq!(ids(&items(&menus, 1, &[])), [(Value::I32(1), 0)]);
        assert_eq!(ids(&items(&menus, 2, &[])), [(Value::I32(1), 2)]);
        assert_eq!(ids(&items(menus.find(1).unwrap(), u32::MAX, &[])), [(Value::I32(2), 0), (Value::I32(3), 1)]);
        let new = &menus.find(2).unwrap().says;
        assert_eq!(table(new, &["enabled".into(), "icon-name".into()]), VarDict::from([("enabled".into(), Value::Bool(false))]));
        let body = EncodedBody::encode(&(1_u32, (BAR, table(&menus.says, &[]), items(&menus, u32::MAX, &[])))).unwrap();
        assert_eq!(body.signature.as_str(), "u(ia{sv}av)");
        assert_eq!(EncodedBody::encode(&(value(&new["shortcut"]),)).unwrap().signature.as_str(), "v");
    }
}
