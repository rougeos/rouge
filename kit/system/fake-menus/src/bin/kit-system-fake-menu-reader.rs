//! `kit-system-fake-menu-reader NAME PATH`: reads that one menu as an icon's is read, as itself the menu that the person
//! opened (`kit_system::menus`, `Begins::Open`), for the checks only. It prints the lines, each in `{"value":…}`,
//! takes `{"open":5}`, `{"close":5}`, `{"all":true}` and `{"press":5}`, and closes the menu at `{"ends":true}`.
use std::io::BufRead;

use kit_system::lines;
use kit_system::menus::{Address, Ask, Begins, Menu};
use serde_json::{Value as Json, json};

async fn run() -> zbus::Result<()> {
    let mut args = std::env::args().skip(1);
    let address = Address { name: args.next().expect("a name"), path: args.next().expect("a path") };
    let conn = zbus::Connection::session().await?;
    let mut menu = Some(Menu::read(conn, address, Begins::Open, json!({ "nth": 1 }), |line| lines::send(&json!({ "value": line }))));
    let (tx, mut lines) = tokio::sync::mpsc::unbounded_channel();
    std::thread::spawn(move || {
        for line in std::io::stdin().lock().lines().map_while(Result::ok) {
            let _ = tx.send(serde_json::from_str::<Json>(&line).expect("a line of JSON"));
        }
    });
    while let Some(line) = lines.recv().await {
        let id = |name: &str| line[name].as_i64().map(|id| id as i32);
        let Some(open) = &mut menu else { continue };
        if let Some(id) = id("open") {
            open.ask(Ask::Open(id));
        } else if let Some(id) = id("close") {
            open.ask(Ask::Close(id));
        } else if let Some(id) = id("press") {
            open.app.event(id, "clicked").await;
        } else if line["all"] == true {
            open.ask(Ask::All);
        } else if line["ends"] == true {
            menu = None;
        }
    }
    Ok(())
}

fn main() {
    tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap().block_on(run()).unwrap();
}
