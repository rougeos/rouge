//! `statusIcons.menu`: the app's own menu of one icon, for as long as the person has it open (T2301).
//!
//! - **One at a time,** and nothing is asked of an app before its icon's menu is opened. It is read from the
//!   connection that the icon is on, whatever the app says, by the reader that the windows' menus have (menus.rs).
//! - **On a connection of its own,** with no name, that ends with the menu: nobody finds it to call it, and what an
//!   app sends there goes neither through the icons' loop nor to another app's menu. This is a task of its own too,
//!   so that an app that does not answer holds up neither the icons nor another's menu.
//! - **A press goes to the app once,** and only for a row that was told last of the opening it was made in.
//! - **It ends** as the person closes it, as the icon goes, or as the app registers the icon anew. The app hears of
//!   the end before its next menu is opened.
//!
//! The writes, each with the shell's own number for the opening: `{"opening":7,"open":ICON}`,
//! `{"opening":7,"press":ROW}` and `{"opening":7,"close":true}`. A press may have a `token`, which lets the app bring
//! a window forward for it: the app is given it before the press, and it is in no log. The value: that number, a
//! `state` (`ready`; `none` where there is no menu, or none any more; `silent` where the app did not answer in time)
//! and the `items` (menus/menu.rs). Null once it is closed, or another is opened. Nothing that an app says is written
//! to a log.
use std::collections::BTreeMap;
use std::sync::Arc;
use std::time::Duration;

use futures_lite::future;
use serde_json::{Value as Json, json};
use tokio::sync::mpsc::Receiver;
use tokio::sync::watch;
use tokio::task::JoinHandle;
use tokio::time::{Instant, sleep_until, timeout};
use zbus::Connection;

use crate::menus::{ANSWER, Address, Ask, Begins, Menu, REPLY, Tell, unfilled};
use crate::player::BUS;
use crate::status_icon::{self, Answer};
use crate::{bus, lines};

const SOURCE: &str = "statusIcons.menu";
/// The rows told of one menu, and of all in it: more than a person reads, and few enough to be drawn at once. And
/// their bytes in all, as they are written.
const ROWS_EACH: usize = 60;
const ROWS: usize = 300;
const BYTES: usize = 64 << 10;
/// The longest token that is passed on.
const TOKEN: usize = 4096;
/// The least time between two lines.
const LINE_GAP: Duration = Duration::from_millis(100);
/// The longest answer is a menu. A menu's signal is heard without its body.
const LIMITS: rouge_bus::Limits = bus::limits(REPLY, 0, 16);

/// Each icon by its id: where it is, and how many times it was registered.
pub type Places = BTreeMap<u64, (Address, u64)>;

/// Where the menu is and the connection to read it on, or the state that is told in its place.
type Found = Result<(Connection, Address), &'static str>;

struct Finding(JoinHandle<Found>);

impl Drop for Finding {
    fn drop(&mut self) {
        self.0.abort();
    }
}

struct Reading {
    conn: Connection,
    menu: Menu,
    /// What was read last: a line that is not told yet is overtaken by the next.
    read: watch::Receiver<Json>,
}

struct Opened {
    opening: u64,
    icon: u64,
    place: (Address, u64),
    finding: Option<Finding>,
    reading: Option<Reading>,
    press: Option<JoinHandle<()>>,
}

enum Event {
    Write(Vec<u8>),
    InputEnded,
    /// An icon came, went or was registered anew.
    Places,
    Found(Found),
    Read,
}

#[derive(Debug, PartialEq)]
enum What {
    Open(u64),
    Press(i64, Option<String>),
    Close,
}

struct Desk {
    places: watch::Receiver<Places>,
    opened: Option<Opened>,
    /// The menus that are being closed, each by its app's connection: until its sender goes.
    closing: Vec<(String, watch::Receiver<()>)>,
    /// The value that was told last, and when an app's was.
    told: Json,
    told_at: Option<Instant>,
}

/// Until the input ends.
pub async fn run(mut input: Receiver<Vec<u8>>, places: watch::Receiver<Places>) {
    let mut desk = Desk::new(places);
    loop {
        match desk.next(&mut input).await {
            Event::Write(line) => {
                let (id, result) = match parse(&line) {
                    Ok((id, opening, what)) => (Some(id), desk.write(id, opening, what)),
                    Err((id, detail)) => (id, Some(json!({ "result": "invalid", "detail": detail }))),
                };
                if let Some(result) = result {
                    lines::send(&answer(id, result));
                }
            }
            Event::InputEnded => return,
            Event::Places => desk.moved(),
            Event::Found(found) => desk.found(found),
            Event::Read => desk.read(),
        }
    }
}

impl Desk {
    fn new(places: watch::Receiver<Places>) -> Desk {
        Desk { places, opened: None, closing: Vec::new(), told: Json::Null, told_at: None }
    }

    /// (Each part can be given up at any time, and nothing of it is lost.)
    async fn next(&mut self, input: &mut Receiver<Vec<u8>>) -> Event {
        let Desk { places, opened, told_at, .. } = self;
        let write = async { input.recv().await.map_or(Event::InputEnded, Event::Write) };
        let moved = async {
            match places.changed().await {
                Ok(()) => Event::Places,
                Err(_) => future::pending().await,
            }
        };
        let of_menu = async {
            match opened {
                Some(opened) => opened.next(told_at.map(|at| at + LINE_GAP)).await,
                None => future::pending().await,
            }
        };
        // (Where the icons are goes first: nothing is done to one that is another by now.)
        future::or(moved, future::or(write, of_menu)).await
    }

    /// What is answered. None for a press: the answer comes once the app was told.
    fn write(&mut self, id: u64, opening: u64, what: What) -> Option<Json> {
        let done = || Some(json!({ "result": "done" }));
        let refused = |detail: &str| Some(json!({ "result": "refused", "detail": detail }));
        match what {
            What::Open(icon) => {
                self.close();
                let Some(place) = self.places.borrow().get(&icon).cloned() else { return refused("no such icon") };
                let closing = self.closing.iter().filter(|(app, _)| *app == place.0.name).map(|(_, closed)| closed.clone()).collect();
                let finding = Some(Finding(tokio::spawn(find(place.0.clone(), closing))));
                self.opened = Some(Opened { opening, icon, place, finding, reading: None, press: None });
                done()
            }
            What::Press(row, token) => {
                let is_told = self.told["opening"] == opening && has(self.told["items"].as_array(), row);
                if is_told && !self.is_there() {
                    return refused("the icon is another, or has gone");
                }
                let opened = self.opened.as_mut().filter(|opened| opened.opening == opening && is_told && opened.press.is_none());
                let (Some(Opened { place, reading: Some(Reading { conn, menu, .. }), press, .. }), Ok(row)) = (opened, i32::try_from(row)) else {
                    return refused("no such row to press");
                };
                // (Beside the loop: it may take as long as the bus does.)
                let (app, conn, icon) = (menu.app.clone(), conn.clone(), place.0.clone());
                *press = Some(tokio::spawn(async move {
                    if let Some(token) = token {
                        // (On the same connection: the bus keeps the two in their order.)
                        _ = timeout(ANSWER, status_icon::give_token(&conn, &icon.name, &icon.path, &token)).await;
                    }
                    let result = if app.event(row, "clicked").await { "done" } else { "unavailable" };
                    lines::send(&answer(Some(id), json!({ "result": result })));
                }));
                None
            }
            What::Close => {
                if self.opened.as_ref().is_none_or(|opened| opened.opening == opening) {
                    self.close();
                }
                done()
            }
        }
    }

    /// Whether the icon of the open menu is the one that it was opened at.
    fn is_there(&self) -> bool {
        self.opened.as_ref().is_some_and(|opened| self.places.borrow().get(&opened.icon) == Some(&opened.place))
    }

    fn moved(&mut self) {
        if self.is_there() {
            return;
        }
        if let Some(opening) = self.end() {
            self.tell(value(opening, "none", Vec::new()));
        }
    }

    fn close(&mut self) {
        self.end();
        self.tell(Json::Null);
    }

    /// Ends what is open, and says which opening that was. The app is told beside the loop.
    fn end(&mut self) -> Option<u64> {
        let Opened { opening, place, reading, press, .. } = self.opened.take()?;
        if let Some(reading) = reading {
            let (still, closed) = watch::channel(());
            self.closing.retain(|(_, closed)| closed.has_changed().is_ok());
            self.closing.push((place.0.name, closed));
            tokio::spawn(async move {
                reading.end(press).await;
                drop(still);
            });
        }
        Some(opening)
    }

    fn found(&mut self, found: Found) {
        let Some(opened) = &mut self.opened else { return };
        opened.finding = None;
        match found {
            Ok((conn, menu)) => {
                let (last, read) = watch::channel(Json::Null);
                let tell: Tell = Arc::new(move |line: &Json| _ = last.send_replace(line.clone()));
                opened.reading = Some(Reading { menu: Menu::read(conn.clone(), menu, Begins::Open, json!({}), tell), conn, read });
            }
            Err(state) => {
                let opening = opened.opening;
                self.tell(value(opening, state, Vec::new()));
            }
        }
    }

    fn read(&mut self) {
        // (What is read of an icon that is another by now is told no more: that it is comes next.)
        if !self.is_there() {
            return;
        }
        let Some(Opened { opening, reading: Some(Reading { menu, read, .. }), .. }) = &mut self.opened else { return };
        let mut read = read.borrow_and_update().clone();
        let mut rows = match read["items"].take() {
            Json::Array(rows) => rows,
            _ => Vec::new(),
        };
        // (Some apps fill a menu only as it opens.)
        menu.ask(Ask::Fill(unfilled(&rows)));
        cut(&mut rows);
        let told = value(*opening, read["state"].as_str().unwrap_or("none"), rows);
        self.told_at = Some(Instant::now());
        self.tell(told);
    }

    fn tell(&mut self, value: Json) {
        if value != self.told {
            lines::send(&json!({ "source": SOURCE, "state": "value", "value": value }));
            self.told = value;
        }
    }
}

impl Opened {
    /// `from`: when the next line may be told.
    async fn next(&mut self, from: Option<Instant>) -> Event {
        if let Some(finding) = &mut self.finding {
            return Event::Found((&mut finding.0).await.unwrap_or(Err("none")));
        }
        let Some(Reading { read, .. }) = &self.reading else { return future::pending().await };
        // (The clone's to wait for: a change that is waited for and given up would be taken for a told one.)
        let mut read = read.clone();
        if read.changed().await.is_err() {
            return future::pending().await;
        }
        if let Some(from) = from {
            sleep_until(from).await;
        }
        Event::Read
    }
}

impl Reading {
    /// The app is told that its menu is closed, after the press that was made in it. It takes four seconds at most,
    /// and only of a bus that does not take what is sent.
    async fn end(self, press: Option<JoinHandle<()>>) {
        let Reading { conn, menu, .. } = self;
        if let Some(press) = press {
            _ = press.await;
        }
        // (Out of time it is aborted: nothing of this opening comes after the next one's.)
        let mut reader = menu.end();
        let is_heard = async {
            _ = (&mut reader.0).await;
            // The bus takes what a connection sends in its order: as it answers this, it has passed on the rest.
            conn.call_method(Some(BUS), "/org/freedesktop/DBus", Some(BUS), "GetId", &()).await
        };
        _ = timeout(ANSWER, is_heard).await;
    }
}

/// The icon's menu, once the app's menus that were open before are closed.
async fn find(icon: Address, closing: Vec<watch::Receiver<()>>) -> Found {
    for mut closed in closing {
        while closed.changed().await.is_ok() {}
    }
    let conn = bus::session(LIMITS).await.map_err(|_| "none")?;
    match timeout(ANSWER, status_icon::menu(&conn, &icon.name, &icon.path)).await {
        Ok(Ok(Some(path))) => Ok((conn, Address { name: icon.name, path })),
        Ok(Ok(None) | Err(Answer::NotThere)) => Err("none"),
        _ => Err("silent"),
    }
}

fn value(opening: u64, state: &str, items: Vec<Json>) -> Json {
    json!({ "opening": opening, "state": state, "items": items })
}

/// Leaves so many rows of each menu, and in all, and so many bytes: those of the outer menus before those in them. Of
/// a menu that is cut the last rows go.
fn cut(rows: &mut Vec<Json>) {
    let (mut left, mut room) = (ROWS, BYTES);
    let mut menus = vec![rows];
    while !menus.is_empty() {
        let mut inner = Vec::new();
        for menu in menus {
            menu.truncate(ROWS_EACH.min(left));
            let over = menu.iter_mut().position(|row| match room.checked_sub(bytes_of(row)) {
                Some(rest) => {
                    room = rest;
                    false
                }
                None => {
                    room = 0;
                    true
                }
            });
            menu.truncate(over.unwrap_or(menu.len()));
            left -= menu.len();
            inner.extend(menu.iter_mut().filter_map(|row| row.get_mut("items")?.as_array_mut()));
        }
        menus = inner;
    }
}

/// How long the row is as it is written, with the comma after it and without the rows in it.
fn bytes_of(row: &mut Json) -> usize {
    let items = row.get_mut("items").map(Json::take);
    let bytes = row.to_string().len() + 1;
    if let Some(items) = items {
        row["items"] = items;
    }
    bytes
}

/// Whether the row is in these and can be chosen: a person can get to it, and it has a word on it, as each menu has
/// that it is in.
fn has(rows: Option<&Vec<Json>>, id: i64) -> bool {
    let is_shown = |row: &&Json| row["isDisabled"] != true && row["title"].as_str().is_some_and(|title| !title.is_empty());
    rows.into_iter().flatten().filter(is_shown).any(|row| match row["isMenu"] == true {
        true => has(row["items"].as_array(), id),
        false => row["id"] == id && row["isSeparator"] != true,
    })
}

fn parse(line: &[u8]) -> Result<(u64, u64, What), (Option<u64>, &'static str)> {
    let o: Json = serde_json::from_slice(line).map_err(|_| (None, "not a line of JSON"))?;
    let id = o["id"].as_u64().ok_or((None, "a write needs a numeric id"))?;
    if o["write"] != SOURCE {
        return Err((Some(id), "no such source in this family"));
    }
    let of = &o["value"];
    // (What is no token is left out, and the press goes without.)
    let token = || of["token"].as_str().filter(|token| (1..=TOKEN).contains(&token.len()) && token.bytes().all(|b| b.is_ascii_graphic()));
    let press = || of["press"].as_i64().map(|row| What::Press(row, token().map(str::to_string)));
    let what = of["open"].as_u64().map(What::Open).or_else(press).or_else(|| (of["close"] == true).then_some(What::Close));
    match (of["opening"].as_u64(), what) {
        (Some(opening), Some(what)) => Ok((id, opening, what)),
        _ => Err((Some(id), "it opens, presses or closes, of an opening")),
    }
}

fn answer(id: Option<u64>, mut result: Json) -> Json {
    result["source"] = json!(SOURCE);
    result["write"] = json!(id);
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(id: i64) -> Json {
        json!({ "id": id, "title": "x" })
    }

    fn menu(id: i64, items: Vec<Json>) -> Json {
        json!({ "id": id, "title": "m", "isMenu": true, "items": items })
    }

    fn rows_from(id: i64) -> Vec<Json> {
        (id..id + 100).map(row).collect()
    }

    fn count(rows: &[Json]) -> usize {
        rows.iter().map(|row| 1 + row["items"].as_array().map_or(0, |rows| count(rows))).sum()
    }

    #[test]
    fn the_outer_rows_are_told_first() {
        // The first menu has a deep one in it; six more follow, so that not all of them have room.
        let mut rows = vec![menu(1, vec![menu(2, rows_from(1000))])];
        rows.extend((3..9).map(|id| menu(id, rows_from(id * 1000))));
        cut(&mut rows);
        assert_eq!(count(&rows), ROWS);
        let of = |i: usize| rows[i]["items"].as_array().unwrap().len();
        // 7 outer, 1 and four times 60 in them, and what is left goes to the next: none to the deep one.
        assert_eq!([of(0), of(1), of(2), of(3), of(4), of(5), of(6)], [1, 60, 60, 60, 60, 52, 0]);
        assert_eq!(rows[0]["items"][0]["items"], json!([]));

        let mut long = rows_from(0);
        cut(&mut long);
        assert_eq!((long.len(), &long[59]), (ROWS_EACH, &row(59)));
    }

    #[test]
    fn long_rows_go_before_the_line_is_too_long() {
        let long = |id: i64| json!({ "id": id, "title": "\"".repeat(1000) });
        // 2,000 bytes and some for each: the outer menu has them all, and the first in it what is left.
        let mut rows = vec![menu(1, (100..150).map(long).collect()), menu(2, vec![row(3)])];
        rows.extend((4..24).map(long));
        cut(&mut rows);
        let inner = rows[0]["items"].as_array().unwrap().len();
        assert_eq!((rows.len(), inner, &rows[1]["items"]), (22, 12, &json!([])));
        let bytes = Json::from(rows).to_string().len();
        assert!(bytes > BYTES - 4000 && bytes <= BYTES, "{bytes}");
    }

    #[test]
    fn a_press_is_for_the_icon_that_the_menu_was_opened_at() {
        let at = |nth| (Address { name: ":1.2".into(), path: "/a".into() }, nth);
        let (places, seen) = watch::channel(Places::from([(5, at(1))]));
        let (writes, mut input) = tokio::sync::mpsc::channel(1);
        let mut desk = Desk::new(seen);
        desk.opened = Some(Opened { opening: 7, icon: 5, place: at(1), finding: None, reading: None, press: None });
        desk.told = value(7, "ready", vec![row(1)]);
        // (It has no menu here to be pressed in.)
        assert_eq!(desk.write(1, 7, What::Press(1, None)).unwrap()["detail"], "no such row to press");
        places.send_replace(Places::from([(5, at(2))]));
        assert_eq!(desk.write(2, 7, What::Press(1, None)).unwrap()["detail"], "the icon is another, or has gone");
        // And that is seen before a write that has come by then.
        writes.try_send(Vec::new()).unwrap();
        let runtime = tokio::runtime::Builder::new_current_thread().build().unwrap();
        assert!(matches!(runtime.block_on(desk.next(&mut input)), Event::Places));
        desk.moved();
        assert!(desk.opened.is_none());
    }

    #[test]
    fn only_a_row_that_can_be_chosen_is_pressed() {
        let rows = vec![
            row(1),
            json!({ "id": 2, "title": "x", "isDisabled": true }),
            json!({ "id": 3, "isSeparator": true }),
            menu(4, vec![row(5)]),
            json!({ "id": 6, "title": "m", "isMenu": true, "isDisabled": true, "items": [row(7)] }),
            json!({ "id": 8, "title": "" }),
            json!({ "id": 9 }),
            json!({ "id": 10, "title": "", "isMenu": true, "items": [row(11)] }),
        ];
        let pressed: Vec<i64> = (0..12).filter(|id| has(Some(&rows), *id)).collect();
        assert_eq!(pressed, [1, 5]);
        assert!(!has(None, 1));
    }

    #[test]
    fn a_write_says_one_thing_of_one_opening() {
        let of = |value: Json| parse(json!({ "write": SOURCE, "id": 3, "value": value }).to_string().as_bytes());
        assert_eq!(of(json!({ "opening": 7, "open": 2 })), Ok((3, 7, What::Open(2))));
        assert_eq!(of(json!({ "opening": 7, "press": -4 })), Ok((3, 7, What::Press(-4, None))));
        let given = |token: &str| of(json!({ "opening": 7, "press": 5, "token": token })).map(|(.., what)| what);
        assert_eq!(given("tok-1"), Ok(What::Press(5, Some("tok-1".into()))));
        for wrong in ["", "a b", "a\n", "\u{e9}", &"x".repeat(TOKEN + 1)] {
            assert_eq!(given(wrong), Ok(What::Press(5, None)));
        }
        assert_eq!(of(json!({ "opening": 7, "close": true })), Ok((3, 7, What::Close)));
        for wrong in [json!({ "open": 2 }), json!({ "opening": 7 }), json!({ "opening": 7, "close": false }), json!({ "opening": 7, "press": 1.5 }), json!(null)] {
            assert_eq!(of(wrong).unwrap_err().0, Some(3));
        }
        assert_eq!(parse(b"{").unwrap_err().0, None);
        assert_eq!(parse(br#"{"write":"statusIcons.items","id":3,"value":{"opening":7,"open":2}}"#).unwrap_err().0, Some(3));
    }
}
