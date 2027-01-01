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
//! - **A change is said by `LayoutUpdated` alone, to everyone,** which holds two numbers and no word of any menu: the
//!   desktop reads the menu again. An app in a sandbox may only *see* the desktop's name, and Flatpak's bus filter
//!   then drops a signal that is sent to it (T2981); one to everyone passes, and reaches no other sandbox. So
//!   `ItemsPropertiesUpdated`, which carries titles, is never sent. Only of the bar's own titles and of the menus
//!   that the desktop has open, and only where something is new since it read them: a menu that changes between its
//!   reading and its opening is told as it opens. A menu that the desktop closes counts as not read, and with the
//!   bar's closing, which says that the desktop reads another window, all of the window's do.
//! - **A press runs the item once**, as its key would, by its number (`Event::MenuItem`), in the root that published
//!   it. Whether it can run then is the app's to say.
//!
//! All of it is on a thread of its own, so that a bus that is slow holds up no window. It has the last
//! menus that each window published, and none before them.

use std::collections::{BTreeMap, BTreeSet};

use kit_core::NodeId;
use kit_core::menu_export::{BAR, Item, Said, Says};

use super::*;
use crate::menu_address;

/// The desktop's own name for whoever reads its apps' menus: `rouge-menus` has it (desktop/system/menus).
const DESKTOP: &str = "com.rougeos.Menus";
const INTERFACE: &str = "com.canonical.dbusmenu";
/// The longest call that is read: the names of a few properties.
const CALL_MAX: usize = 4096;

/// A window's menus, and the root that it drew as it published them.
pub(crate) struct Published {
    pub root: Option<NodeId>,
    pub menus: Arc<serde_json::Value>,
}

/// What the drawing thread leaves for the bus's: by the number of a window its menus as it published them last,
/// none once it is gone. Nothing once the bus's thread has ended.
struct Left {
    windows: Mutex<Option<BTreeMap<u32, Option<Published>>>>,
    wakeup: Wakeup,
}

/// `None`: there is no thread, and there will be none.
static LEFT: OnceLock<Option<Arc<Left>>> = OnceLock::new();

/// What a window's menus are now. The first time, `menu_address::is_there` hears where they are.
pub(crate) fn publish(window: u32, published: Published) {
    leave(LEFT.get_or_init(start), window, Some(published));
}

/// The window is gone, and its object with it.
pub(crate) fn gone(window: u32) {
    if let Some(left) = LEFT.get() {
        leave(left, window, None);
    }
}

fn leave(left: &Option<Arc<Left>>, window: u32, published: Option<Published>) {
    if let Some(left) = left
        && let Some(windows) = held(&left.windows).as_mut()
    {
        windows.insert(window, published);
        left.wakeup.wake();
    }
}

fn start() -> Option<Arc<Left>> {
    let left = Arc::new(Left { windows: Mutex::new(Some(BTreeMap::new())), wakeup: Wakeup::new().ok()? });
    let ours = Arc::clone(&left);
    let serve = move || {
        if let Err(e) = serve(&ours) {
            eprintln!("kit: the desktop shows no menus of this app from here on ({})", launch::printable(&e.to_string()));
        }
        *held(&ours.windows) = None;
    };
    std::thread::Builder::new().name("kit-menus".into()).spawn(serve).ok()?;
    Some(left)
}

/// Until the connection ends.
fn serve(left: &Left) -> rune_dbus::Result<()> {
    let conn = Connection::session_timeout(SETUP_WITHIN)?;
    // Before any object is there, so that no call can come before it is known who may make it.
    let desktop = Owner::follow(&conn, DESKTOP)?;
    let exported = Arc::new(Exported { desktop, windows: Mutex::default() });
    loop {
        exported.read_owner(&conn);
        // (Let go of before anything is sent: the drawing thread waits for no bus.)
        let published = held(&left.windows).as_mut().map(std::mem::take).unwrap_or_default();
        for (window, published) in published {
            let path = format!("/com/rougeos/Menus/{window}");
            let Some(published) = published else {
                held(&exported.windows).remove(&window);
                conn.remove_interface(&path, INTERFACE);
                continue;
            };
            if exported.publish(&conn, &path, window, &published) {
                conn.serve_at(&path, Menus { exported: Arc::clone(&exported), window });
                menu_address::is_there(window, conn.unique_name().unwrap_or_default().to_string(), path);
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
    root: Option<NodeId>,
    menus: Arc<Item>,
    /// Counts the changes of any menu.
    revision: u32,
    /// The menus that the desktop has open.
    open: BTreeSet<i32>,
    /// Of each menu that the desktop has read, all menus as they were when it did, or was last told of a change.
    read: BTreeMap<i32, Arc<Item>>,
}

impl Window {
    /// Whether a menu that the desktop has read has other items, or says something else.
    fn is_changed(&self, id: i32) -> bool {
        match (self.read.get(&id).and_then(|menus| menus.find(id)), self.menus.find(id)) {
            (Some(old), Some(new)) => old.is_read_otherwise(new),
            _ => false,
        }
    }

    /// Tells the desktop that a menu is another one now. What could not be sent stays new.
    fn tell(&mut self, conn: &Connection, path: &str, id: i32) {
        if self.is_changed(id) && conn.emit_signal(None, path, INTERFACE, "LayoutUpdated", &(self.revision, id)).is_ok() {
            self.read.insert(id, Arc::clone(&self.menus));
        }
    }

    /// The desktop is given the items of a menu, and of those in it to this depth.
    fn is_read(&mut self, menu: &Item, depth: u32) {
        if depth > 0 && !menu.is_command() {
            self.read.insert(menu.id, Arc::clone(&self.menus));
            menu.items.iter().for_each(|item| self.is_read(item, depth - 1));
        }
    }
}

struct Exported {
    desktop: Owner,
    windows: Mutex<BTreeMap<u32, Window>>,
}

impl Exported {
    /// Hears who the desktop is. Another one has read nothing and has no menu open.
    fn read_owner(&self, conn: &Connection) {
        if self.desktop.read(conn) {
            held(&self.windows).values_mut().for_each(|window| {
                window.open.clear();
                window.read.clear();
            });
        }
    }

    /// A window's menus now: tells the desktop what is new of what it looks at. Whether they are its first.
    fn publish(&self, conn: &Connection, path: &str, window: u32, published: &Published) -> bool {
        let menus = Arc::new(Item::read(&published.menus));
        let mut windows = held(&self.windows);
        let Some(window) = windows.get_mut(&window) else {
            windows.insert(window, Window { root: published.root, menus, revision: 1, open: BTreeSet::new(), read: BTreeMap::new() });
            return true;
        };
        window.root = published.root;
        window.revision = window.revision.wrapping_add(u32::from(window.menus != menus));
        window.menus = Arc::clone(&menus);
        window.open.retain(|id| menus.find(*id).is_some());
        window.read.retain(|id, _| menus.find(*id).is_some());
        window.tell(conn, path, BAR);
        for id in window.open.clone() {
            window.tell(conn, path, id);
        }
        false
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
        // (Asked before anything is done: a call that is answered with an error has done nothing.)
        let is_whole = |args: &Decoder<'_>| if args.remaining() == 0 { Ok(()) } else { Err(MethodError::invalid_args("more than it takes")) };
        match member {
            "GetLayout" => {
                let (id, depth, names) = (i32::decode(args)?, i32::decode(args)?, Vec::<String>::decode(args)?);
                is_whole(args)?;
                let menus = Arc::clone(&window.menus);
                let item = menus.find(id).ok_or_else(no_item)?;
                // (Less than none is all of them.)
                let depth = u32::try_from(depth).unwrap_or(u32::MAX);
                let layout = EncodedBody::encode(&(window.revision, (item.id, table(&item.says, &names), items(item, depth, &names))))?;
                window.is_read(item, depth);
                Ok(layout)
            }
            // Whether it is another menu than the one the desktop has read.
            "AboutToShow" => {
                let id = i32::decode(args)?;
                is_whole(args)?;
                window.menus.find(id).ok_or_else(no_item)?;
                // (One that it has closed, or never read, is another than it has.)
                Ok(EncodedBody::encode(&(!window.read.contains_key(&id) || window.is_changed(id),))?)
            }
            "Event" => {
                let (id, event, _, _) = (i32::decode(args)?, String::decode(args)?, Value::decode(args)?, u32::decode(args)?);
                is_whole(args)?;
                let item = window.menus.find(id).ok_or_else(no_item)?;
                match event.as_str() {
                    "opened" => {
                        window.open.insert(id);
                        window.tell(ctx.conn, ctx.path, id);
                    }
                    // The bar is closed as the desktop goes on to another window: nothing of this one is read any
                    // more, and nothing of it is said until it is read again.
                    "closed" if id == BAR => {
                        window.open.clear();
                        window.read.clear();
                    }
                    "closed" => {
                        window.open.remove(&id);
                        window.read.remove(&id);
                    }
                    "clicked" if item.is_command() => menu_address::pressed(self.window, window.root, id.unsigned_abs()),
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
