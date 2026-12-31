//! `kit-system-fake-computer`: stand-ins for systemd's `locale1`, `timedate1`, `hostname1` and `login1`, for
//! the checks only.
//!
//! On the bus at DBUS_SESSION_BUS_ADDRESS (a private bus the check starts), it takes their names and
//! answers what `kit-system computer` reads and calls. It prints `fake-computer: ready` once it
//! holds them, `read NAME` for each property read and `call METHOD [arguments]` for each call, the
//! last argument of which is whether the caller lets the user be asked for a password.
//!
//! Its standard input takes one line of JSON a command: `{"mode":"yes"|"refuse"|"noReply"|"lost"}` says
//! how the next calls are answered (`lost`: the change is made, with no signal, and the answer is lost); `{"restart":"locale"}` gives the locale service's name to
//! another connection that waits for it; `{"late":N}` makes the next N reads of the locale
//! service's properties answer only after 4 s; `{"signals":N}` sends N signals of a change of it in
//! a row. The end of the input ends it.
//!
//! `{"zones":[…]}` sets what `ListTimezones` answers, `{"zonesMode":"yes"|"refuse"|"hang"}` how;
//! `{"timedate":false}` gives up the time service's name and `true` takes it again; `{"zone":"UTC"}`
//! is the zone in force from then on, with its signal. It prints `call ListTimezones` for each asking.
//!
//! For `kit-system session`: `{"lines":[[what,who,why,mode,user,process],…]}` sets the login
//! service's list; with `"then":[…]` too, the next reading gives `lines` and those after it `then`.
//! It prints `read Inhibitors` for each reading, and `call Suspend` as for the other calls.
use std::collections::HashMap;
use std::io::{BufRead, Write};
use std::sync::{Arc, Mutex};

use serde_json::{Value as Json, json};
use zbus::fdo::RequestNameFlags;
use zbus::interface;
use zbus::message::{Flags, Header};
use zbus::zvariant::Value;

const PROPERTIES: &str = "org.freedesktop.DBus.Properties";
const LOCALE: (&str, &str) = ("org.freedesktop.locale1", "/org/freedesktop/locale1");
const TIME: (&str, &str) = ("org.freedesktop.timedate1", "/org/freedesktop/timedate1");
const HOST: (&str, &str) = ("org.freedesktop.hostname1", "/org/freedesktop/hostname1");

struct State {
    mode: String,
    late: u32,
    locale: Vec<String>,
    layout: String,
    model: String,
    variant: String,
    options: String,
    zone: String,
    zones: Vec<String>,
    zones_mode: String,
    name: String,
    default_name: String,
    lines: Vec<Inhibitor>,
    lines_then: Option<Vec<Inhibitor>>,
}

/// A line of the login service's list: what, who, why, mode, user, process.
type Inhibitor = (String, String, String, String, u32, u32);

type Shared = Arc<Mutex<State>>;

fn say(line: &str) {
    let mut out = std::io::stdout().lock();
    let _ = writeln!(out, "{line}").and_then(|()| out.flush());
}

fn read<T: Clone>(of: &Shared, name: &str, get: impl Fn(&State) -> &T) -> T {
    say(&format!("read {name}"));
    let mut state = of.lock().unwrap();
    // (One property of the locale service's, so once for each time all of them are asked.)
    if name == "Locale" && state.late > 0 {
        state.late -= 1;
        std::thread::sleep(std::time::Duration::from_secs(4));
    }
    get(&state).clone()
}

/// Says the call, and answers as the mode says: `change` is made only for a yes.
fn call(of: &Shared, method: &str, arguments: Json, header: &Header<'_>, change: impl FnOnce(&mut State)) -> zbus::fdo::Result<()> {
    let may_ask = header.primary().flags().contains(Flags::AllowInteractiveAuth);
    let mut arguments = arguments.as_array().cloned().unwrap_or_default();
    arguments.push(may_ask.into());
    say(&format!("call {method} {}", Json::from(arguments)));
    let mut state = of.lock().unwrap();
    match state.mode.as_str() {
        "refuse" => Err(zbus::fdo::Error::AccessDenied("not allowed here".into())),
        "noReply" => Err(zbus::fdo::Error::NoReply("the answer was lost".into())),
        "lost" => {
            change(&mut state);
            Err(zbus::fdo::Error::NoReply("the answer was lost".into()))
        }
        _ => {
            change(&mut state);
            Ok(())
        }
    }
}

async fn changed(conn: &zbus::Connection, service: (&str, &str)) {
    let nothing: (HashMap<&str, Value<'_>>, Vec<&str>) = Default::default();
    let _ = conn.emit_signal(None::<&str>, service.1, PROPERTIES, "PropertiesChanged", &(service.0, nothing.0, nothing.1)).await;
}

struct Locale(Shared);

#[interface(name = "org.freedesktop.locale1")]
impl Locale {
    #[zbus(property)]
    fn locale(&self) -> Vec<String> {
        read(&self.0, "Locale", |s| &s.locale)
    }
    #[zbus(property, name = "X11Layout")]
    fn x11_layout(&self) -> String {
        read(&self.0, "X11Layout", |s| &s.layout)
    }
    #[zbus(property, name = "X11Model")]
    fn x11_model(&self) -> String {
        read(&self.0, "X11Model", |s| &s.model)
    }
    #[zbus(property, name = "X11Variant")]
    fn x11_variant(&self) -> String {
        read(&self.0, "X11Variant", |s| &s.variant)
    }
    #[zbus(property, name = "X11Options")]
    fn x11_options(&self) -> String {
        read(&self.0, "X11Options", |s| &s.options)
    }
    #[zbus(name = "SetX11Keyboard")]
    #[allow(clippy::too_many_arguments)]
    async fn set_x11_keyboard(
        &self, layout: String, model: String, variant: String, options: String, convert: bool, _interactive: bool,
        #[zbus(header)] header: Header<'_>, #[zbus(connection)] conn: &zbus::Connection,
    ) -> zbus::fdo::Result<()> {
        let arguments = json!([layout, model, variant, options, convert]);
        call(&self.0, "SetX11Keyboard", arguments, &header, |s| (s.layout, s.model, s.variant, s.options) = (layout, model, variant, options))?;
        changed(conn, LOCALE).await;
        Ok(())
    }
    async fn set_locale(
        &self, locale: Vec<String>, _interactive: bool, #[zbus(header)] header: Header<'_>, #[zbus(connection)] conn: &zbus::Connection,
    ) -> zbus::fdo::Result<()> {
        call(&self.0, "SetLocale", json!([locale]), &header, |s| s.locale = locale.clone())?;
        changed(conn, LOCALE).await;
        Ok(())
    }
}

struct Time(Shared);

#[interface(name = "org.freedesktop.timedate1")]
impl Time {
    #[zbus(property)]
    fn timezone(&self) -> String {
        read(&self.0, "Timezone", |s| &s.zone)
    }
    async fn list_timezones(&self) -> zbus::fdo::Result<Vec<String>> {
        say("call ListTimezones []");
        let (mode, zones) = {
            let state = self.0.lock().unwrap();
            (state.zones_mode.clone(), state.zones.clone())
        };
        match mode.as_str() {
            "refuse" => Err(zbus::fdo::Error::Failed("cannot read the zones".into())),
            "hang" => std::future::pending().await,
            _ => Ok(zones),
        }
    }
    async fn set_timezone(
        &self, zone: String, _interactive: bool, #[zbus(header)] header: Header<'_>, #[zbus(connection)] conn: &zbus::Connection,
    ) -> zbus::fdo::Result<()> {
        call(&self.0, "SetTimezone", json!([zone]), &header, |s| s.zone = zone.clone())?;
        changed(conn, TIME).await;
        Ok(())
    }
}

struct Host(Shared);

#[interface(name = "org.freedesktop.hostname1")]
impl Host {
    #[zbus(property)]
    fn static_hostname(&self) -> String {
        read(&self.0, "StaticHostname", |s| &s.name)
    }
    #[zbus(property)]
    fn default_hostname(&self) -> String {
        read(&self.0, "DefaultHostname", |s| &s.default_name)
    }
    async fn set_static_hostname(
        &self, name: String, _interactive: bool, #[zbus(header)] header: Header<'_>, #[zbus(connection)] conn: &zbus::Connection,
    ) -> zbus::fdo::Result<()> {
        call(&self.0, "SetStaticHostname", json!([name]), &header, |s| s.name = name.clone())?;
        changed(conn, HOST).await;
        Ok(())
    }
}

struct Login(Shared);

#[interface(name = "org.freedesktop.login1.Manager")]
impl Login {
    fn list_inhibitors(&self) -> Vec<Inhibitor> {
        say("read Inhibitors");
        let mut state = self.0.lock().unwrap();
        let lines = state.lines.clone();
        if let Some(then) = state.lines_then.take() {
            state.lines = then;
        }
        lines
    }
    fn suspend(&self, interactive: bool, #[zbus(header)] header: Header<'_>) -> zbus::fdo::Result<()> {
        call(&self.0, "Suspend", json!([interactive]), &header, |_| {})
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let state: Shared = Arc::new(Mutex::new(State {
        mode: "yes".into(),
        late: 0,
        locale: vec!["LANG=en_US.UTF-8".into(), "LC_TIME=de_CH.UTF-8".into()],
        layout: "ch".into(),
        model: "pc105".into(),
        variant: "fr".into(),
        options: "caps:escape".into(),
        zone: "Europe/Zurich".into(),
        zones: Vec::new(),
        zones_mode: "yes".into(),
        // As on a computer that was never named.
        name: String::new(),
        default_name: "rouge-d60f".into(),
        lines: Vec::new(),
        lines_then: None,
    }));

    // Lines from the input, on a thread that sleeps in its read.
    let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel::<String>();
    std::thread::spawn(move || {
        for line in std::io::stdin().lock().lines() {
            let Ok(line) = line else { break };
            if tx.send(line).is_err() {
                break;
            }
        }
        std::process::exit(0);
    });

    let runtime = tokio::runtime::Builder::new_current_thread().enable_all().build()?;
    runtime.block_on(async move {
        let conn = zbus::connection::Builder::session()?
            .serve_at(LOCALE.1, Locale(state.clone()))?
            .serve_at(TIME.1, Time(state.clone()))?
            .serve_at(HOST.1, Host(state.clone()))?
            .serve_at("/org/freedesktop/login1", Login(state.clone()))?
            .name("org.freedesktop.login1")?
            .name(LOCALE.0)?
            .name(TIME.0)?
            .name(HOST.0)?
            .build()
            .await?;
        // Waits for the locale service's name, and serves the same.
        let next = zbus::connection::Builder::session()?.serve_at(LOCALE.1, Locale(state.clone()))?.build().await?;
        // (No flag at all, so that it waits: the library's own choice would take the name away.)
        next.request_name_with_flags(LOCALE.0, RequestNameFlags::ReplaceExisting & RequestNameFlags::AllowReplacement).await?;
        say("fake-computer: ready");
        // Whether the locale service's name is the second one's, whose signals are then its own.
        let mut is_restarted = false;
        while let Some(line) = rx.recv().await {
            let command: Json = serde_json::from_str(&line)?;
            if let Some(mode) = command["mode"].as_str() {
                state.lock().unwrap().mode = mode.into();
            }
            if command["restart"] == "locale" {
                conn.release_name(LOCALE.0).await?;
                is_restarted = true;
            }
            if command.get("zones").is_some() {
                state.lock().unwrap().zones = serde_json::from_value(command["zones"].clone())?;
            }
            if let Some(mode) = command["zonesMode"].as_str() {
                state.lock().unwrap().zones_mode = mode.into();
            }
            match command["timedate"].as_bool() {
                Some(false) => drop(conn.release_name(TIME.0).await?),
                Some(true) => conn.request_name(TIME.0).await?,
                None => {}
            }
            if let Some(zone) = command["zone"].as_str() {
                state.lock().unwrap().zone = zone.into();
                changed(&conn, TIME).await;
            }
            if let Some(late) = command["late"].as_u64() {
                state.lock().unwrap().late = late as u32;
            }
            if command.get("lines").is_some() {
                let mut state = state.lock().unwrap();
                state.lines = serde_json::from_value(command["lines"].clone())?;
                state.lines_then = command.get("then").map(|then| serde_json::from_value(then.clone())).transpose()?;
            }
            say("fake-computer: set");
            for _ in 0..command["signals"].as_u64().unwrap_or(0) {
                changed(if is_restarted { &next } else { &conn }, LOCALE).await;
            }
        }
        Ok(())
    })
}
