//! `kit-system-fake-menu-app`: a stand-in app with a menu on the bus, for the checks only.
//!
//! On the bus at DBUS_SESSION_BUS_ADDRESS (a private bus the check starts) it answers
//! `com.canonical.dbusmenu` at `/menu/1` and `/menu/2`. It prints `is :1.42 PID` as it is ready, a
//! line for each call it gets (`GetLayout 0 1`, `AboutToShow 5`, `Event 5 clicked`), and `set` after each
//! line of JSON on its standard input:
//! - whatever a stand-in menu takes (../lib.rs): `menu`, `slow`, `fails`, `root`, `late`, `isWhole`, `atOpened`, `signals`. It says of `/menu/1`.
//! - `{"take":"a.b"}`: takes that name, from who has it if they allow it, as it does itself; prints `took` or `refused`. `{"release":"a.b"}`.
//!   `{"flaps":300,"name":"a.b"}`: takes and releases it so many times.
//! - `{"register":[1,"/menu/1"]}` and `{"unregister":1}`: to the registrar; prints `done` or `refused`.
//!   `"connections":N` beside it: from N connections more; `"on":3`: from the fourth of those.
//! - `{"drop":3}`: that connection ends.
//! - `{"burst":[[1,"/menu/1"],[1],…]}`: registers and unregisters, all sent before the first answer is read, `"times":N` over;
//!   then prints an answer for each, `lost` for one that did not come in 5 s. `"isNew":true`: on a connection made for it.
//! - `{"comeAndGo":N}`: so many connections, one after the other, each of which registers a window, then a second one
//!   for whose answer it does not wait, and goes.
//! - `{"calls":"a.b"}`: three methods of that name; prints for each `told`, or the error's name.
//! - `{"registers":N}`: registers its window 1 N times, at one path and the other, and waits for no answer; `isPaced` as above.
//! - `{"ask":"GetMenus"}` or `"GetMenuForWindow"`: prints `told` or `refused`.
use std::collections::HashMap;
use std::io::BufRead;

use futures_lite::StreamExt;
use kit_system_fake_menus::Menu;
use serde_json::Value as Json;
use zbus::Connection;
use zbus::fdo::RequestNameFlags;
use zbus::zvariant::ObjectPath;

const REGISTRAR: &str = "com.canonical.AppMenu.Registrar";
const REGISTRAR_PATH: &str = "/com/canonical/AppMenu/Registrar";

/// `[1, "/menu/1"]` is registered, and `[1]` unregistered.
async fn register(conn: &Connection, of: &Json) {
    let window = of[0].as_u64().unwrap() as u32;
    let reply = match of[1].as_str() {
        Some(path) => conn.call_method(Some(REGISTRAR), REGISTRAR_PATH, Some(REGISTRAR), "RegisterWindow", &(window, ObjectPath::try_from(path).unwrap())).await,
        None => conn.call_method(Some(REGISTRAR), REGISTRAR_PATH, Some(REGISTRAR), "UnregisterWindow", &(window,)).await,
    };
    println!("{}", if reply.is_ok() { "done" } else { "refused" });
}

/// Each in one go, on a connection whose answers are read once all are sent.
async fn burst(conn: &Connection, all: &[Json], times: usize) -> zbus::Result<()> {
    let mut answers = zbus::MessageStream::from(conn);
    let mut said = HashMap::new();
    let mut sent = Vec::new();
    for of in all.iter().cycle().take(all.len() * times) {
        let window = of[0].as_u64().unwrap() as u32;
        let call = |method: &'static str| zbus::Message::method_call(REGISTRAR_PATH, method)?.destination(REGISTRAR)?.interface(REGISTRAR);
        let call = match of[1].as_str() {
            Some(path) => call("RegisterWindow")?.build(&(window, ObjectPath::try_from(path).unwrap()))?,
            None => call("UnregisterWindow")?.build(&(window,))?,
        };
        conn.send(&call).await?;
        sent.push(call.primary_header().serial_num());
    }
    while said.len() < sent.len()
        && let Ok(answer) = tokio::time::timeout(std::time::Duration::from_secs(5), answers.next()).await
    {
        let answer = answer.unwrap()?;
        if let Some(to) = answer.header().reply_serial().filter(|to| sent.contains(to)) {
            said.insert(to, if answer.message_type() == zbus::message::Type::MethodReturn { "done" } else { "refused" });
        }
    }
    sent.iter().for_each(|serial| println!("{}", said.get(serial).unwrap_or(&"lost")));
    Ok(())
}

async fn run() -> zbus::Result<()> {
    let menu = Menu::default();
    let conn = zbus::connection::Builder::session()?.serve_at("/menu/1", menu.clone())?.serve_at("/menu/2", menu.clone())?.build().await?;
    println!("is {} {}", conn.unique_name().unwrap(), std::process::id());
    let (tx, mut lines) = tokio::sync::mpsc::unbounded_channel();
    std::thread::spawn(move || {
        for line in std::io::stdin().lock().lines().map_while(Result::ok) {
            let _ = tx.send(serde_json::from_str::<Json>(&line).expect("a line of JSON"));
        }
    });
    let mut more = Vec::new();
    while let Some(line) = lines.recv().await {
        menu.take(&line, &conn, "/menu/1").await?;
        if let Some(name) = line["take"].as_str() {
            let flags = RequestNameFlags::ReplaceExisting | RequestNameFlags::AllowReplacement | RequestNameFlags::DoNotQueue;
            println!("{}", if conn.request_name_with_flags(name, flags).await.is_ok() { "took" } else { "refused" });
        }
        for _ in 0..line["flaps"].as_u64().unwrap_or(0) {
            let name = line["name"].as_str().unwrap();
            conn.request_name(name).await?;
            conn.release_name(name).await?;
        }
        if let Some(name) = line["release"].as_str() {
            conn.release_name(name).await?;
        }
        if let Some(of) = line.get("register").cloned().or_else(|| Some(serde_json::json!([line.get("unregister")?]))) {
            if let Some(count) = line["connections"].as_u64() {
                for _ in 0..count {
                    let one = Connection::session().await?;
                    register(&one, &of).await;
                    more.push(Some(one));
                }
            } else if let Some(on) = line["on"].as_u64() {
                register(more[on as usize].as_ref().unwrap(), &of).await;
            } else {
                register(&conn, &of).await;
            }
        }
        if let Some(on) = line["drop"].as_u64() {
            more[on as usize].take().unwrap().close().await?;
        }
        if let Some(all) = line["burst"].as_array() {
            let new = if line["isNew"] == true { Some(Connection::session().await?) } else { None };
            burst(new.as_ref().unwrap_or(&conn), all, line["times"].as_u64().unwrap_or(1) as usize).await?;
            more.extend(new.map(Some));
        }
        for _ in 0..line["comeAndGo"].as_u64().unwrap_or(0) {
            let one = Connection::session().await?;
            let path = ObjectPath::try_from("/menu/1")?;
            one.call_method(Some(REGISTRAR), REGISTRAR_PATH, Some(REGISTRAR), "RegisterWindow", &(1u32, &path)).await?;
            let call = zbus::Message::method_call(REGISTRAR_PATH, "RegisterWindow")?.destination(REGISTRAR)?.interface(REGISTRAR)?;
            one.send(&call.with_flags(zbus::message::Flags::NoReplyExpected)?.build(&(2u32, &path))?).await?;
            one.close().await?;
        }
        if let Some(name) = line["calls"].as_str() {
            for (path, interface, method) in
                [("/", "org.freedesktop.DBus.Peer", "Ping"), ("/", "org.freedesktop.DBus.Introspectable", "Introspect"), (REGISTRAR_PATH, REGISTRAR, "GetMenus")]
            {
                let call = conn.call_method(Some(name), path, Some(interface), method, &());
                match tokio::time::timeout(std::time::Duration::from_secs(2), call).await {
                    Ok(Ok(_)) => println!("told"),
                    Ok(Err(zbus::Error::MethodError(error, ..))) => println!("{error}"),
                    _ => println!("no answer"),
                }
            }
        }
        for i in 0..line["registers"].as_u64().unwrap_or(0) {
            let path = ObjectPath::try_from(if i % 2 == 0 { "/menu/1" } else { "/menu/2" }).unwrap();
            let call = zbus::Message::method_call(REGISTRAR_PATH, "RegisterWindow")?.destination(REGISTRAR)?.interface(REGISTRAR)?;
            conn.send(&call.with_flags(zbus::message::Flags::NoReplyExpected)?.build(&(1u32, path))?).await?;
            if line["isPaced"] == true {
                tokio::time::sleep(std::time::Duration::from_millis(1)).await;
            }
        }
        if let Some(method) = line["ask"].as_str() {
            let reply = match method {
                "GetMenus" => conn.call_method(Some(REGISTRAR), REGISTRAR_PATH, Some(REGISTRAR), method, &()).await,
                _ => conn.call_method(Some(REGISTRAR), REGISTRAR_PATH, Some(REGISTRAR), method, &(1u32,)).await,
            };
            println!("{}", if reply.is_ok() { "told" } else { "refused" });
        }
        println!("set");
    }
    Ok(())
}

fn main() {
    tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap().block_on(run()).unwrap();
}
