//! `statusIcons.menu`: the app's own menu of one icon, for as long as the person has it open (T2301).
//!
//! - **One at a time,** and nothing is asked of an app before its icon's menu is opened. It is read from the
//!   connection that the icon is on, whatever the app says, by the reader that the windows' menus have (menus.rs).
//! - **On a connection of its own,** with no name: nobody finds it to call it, and what an app sends there does not
//!   go through the icons' loop. This is a task of its own too, so that an app that does not answer holds up
//!   neither the icons nor another's menu.
//! - **A press goes to the app once,** and only for a row that was told last of the opening it was made in.
//! - **It ends** as the person closes it, as the icon goes, or as the app registers the icon anew.
//!
//! The writes, each with the shell's own number for the opening: `{"opening":7,"open":ICON}`,
//! `{"opening":7,"press":ROW}` and `{"opening":7,"close":true}`. The value: that number, a `state` (`ready`; `none`
//! where there is no menu, or none any more; `silent` where the app did not answer in time) and the `items`
//! (menus/menu.rs). Null once it is closed. Nothing that an app says is written to a log.
use std::collections::BTreeMap;
use std::sync::Arc;
use std::time::Duration;

use futures_lite::future;
use serde_json::{Value as Json, json};
use tokio::sync::mpsc::Receiver;
use tokio::sync::{OnceCell, watch};
use tokio::task::JoinHandle;
use tokio::time::{Instant, sleep_until, timeout};
use zbus::Connection;

use crate::menus::{ANSWER, Address, Ask, Begins, Menu, Tell, unfilled};
use crate::status_icon::{self, Answer};
use crate::{bus, lines};

const SOURCE: &str = "statusIcons.menu";
/// The rows told of one menu, and of all in it: more than a person reads, and few enough to be drawn at once.
const ROWS_EACH: usize = 60;
const ROWS: usize = 300;
/// The least time between two lines.
const LINE_GAP: Duration = Duration::from_millis(100);

/// Each icon by its id: where it is, and how many times it was registered.
pub type Places = BTreeMap<u64, (Address, u64)>;

/// The menu, once it is found: the connection and the icon's word for where it is come first.
struct Finding(JoinHandle<Option<Menu>>);

impl Drop for Finding {
    fn drop(&mut self) {
        self.0.abort();
    }
}

struct Opened {
    opening: u64,
    icon: u64,
    place: (Address, u64),
    finding: Option<Finding>,
    /// The app is told that it is closed as this goes.
    menu: Option<Menu>,
    /// What was read last: a line that is not told yet is overtaken by the next.
    read: watch::Receiver<Json>,
    /// The menus in it that came empty were asked for.
    is_filled: bool,
    is_pressed: bool,
}

enum Event {
    Write(Vec<u8>),
    InputEnded,
    /// An icon came, went or was registered anew.
    Places,
    Found(Option<Menu>),
    Read,
}

#[derive(Debug, PartialEq)]
enum What {
    Open(u64),
    Press(i64),
    Close,
}

struct Desk {
    conn: Arc<OnceCell<Connection>>,
    places: watch::Receiver<Places>,
    opened: Option<Opened>,
    /// The value that was told last, and when an app's was.
    told: Json,
    told_at: Option<Instant>,
}

/// Until the input ends.
pub async fn run(mut input: Receiver<Vec<u8>>, places: watch::Receiver<Places>) {
    let mut desk = Desk { conn: Arc::default(), places, opened: None, told: Json::Null, told_at: None };
    loop {
        match desk.next(&mut input).await {
            Event::Write(line) => {
                let (id, result) = match parse(&line) {
                    Ok((id, opening, what)) => (Some(id), desk.write(opening, what).await),
                    Err((id, detail)) => (id, json!({ "result": "invalid", "detail": detail })),
                };
                lines::send(&answer(id, result));
            }
            Event::InputEnded => return,
            Event::Places => desk.moved(),
            Event::Found(menu) => {
                if let Some(opened) = &mut desk.opened {
                    (opened.finding, opened.menu) = (None, menu);
                }
            }
            Event::Read => desk.read(),
        }
    }
}

impl Desk {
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
        future::or(write, future::or(moved, of_menu)).await
    }

    async fn write(&mut self, opening: u64, what: What) -> Json {
        let refused = |detail: &str| json!({ "result": "refused", "detail": detail });
        match what {
            What::Open(icon) => {
                // (The one before is closed first, whether or not this one is there.)
                self.opened = None;
                let Some(place) = self.places.borrow().get(&icon).cloned() else { return refused("no such icon") };
                self.opened = Some(Opened::new(opening, icon, place, self.conn.clone()));
            }
            What::Press(row) => {
                let is_told = self.told["opening"] == opening && has(self.told["items"].as_array(), row);
                let Some(opened) = self.opened.as_mut().filter(|opened| opened.opening == opening && is_told && !opened.is_pressed) else {
                    return refused("no such row to press");
                };
                let (Some(menu), Ok(row)) = (&opened.menu, i32::try_from(row)) else { return refused("no such row to press") };
                opened.is_pressed = true;
                if !menu.app.event(row, "clicked").await {
                    return json!({ "result": "unavailable" });
                }
            }
            What::Close => {
                if self.opened.as_ref().is_none_or(|opened| opened.opening == opening) {
                    self.opened = None;
                    self.tell(Json::Null);
                }
            }
        }
        json!({ "result": "done" })
    }

    fn moved(&mut self) {
        let places = self.places.borrow_and_update();
        if let Some(over) = self.opened.take_if(|opened| places.get(&opened.icon) != Some(&opened.place)) {
            drop(places);
            self.tell(value(over.opening, "none", Vec::new()));
        }
    }

    fn read(&mut self) {
        let Some(opened) = &mut self.opened else { return };
        let mut read = opened.read.borrow_and_update().clone();
        let mut rows = match read["items"].take() {
            Json::Array(rows) => rows,
            _ => Vec::new(),
        };
        // (Some apps fill a menu only as it opens. Once an opening: it may say of each time that it changed.)
        if let Some(menu) = &mut opened.menu
            && !opened.is_filled
            && !unfilled(&rows).is_empty()
        {
            opened.is_filled = true;
            menu.ask(Ask::All(opened.opening));
        }
        cut(&mut rows);
        let told = value(opened.opening, read["state"].as_str().unwrap_or("none"), rows);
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
    fn new(opening: u64, icon: u64, place: (Address, u64), conn: Arc<OnceCell<Connection>>) -> Opened {
        let (last, read) = watch::channel(Json::Null);
        let tell: Tell = Arc::new(move |line: &Json| {
            // (What the rows are stands, where filling the menus in them came to nothing.)
            if line["all"].is_null() || line["state"] == "ready" {
                last.send_replace(line.clone());
            }
        });
        let finding = Some(Finding(tokio::spawn(find(conn, place.0.clone(), tell))));
        Opened { opening, icon, place, finding, menu: None, read, is_filled: false, is_pressed: false }
    }

    /// `from`: when the next line may be told.
    async fn next(&mut self, from: Option<Instant>) -> Event {
        let Opened { finding, read, .. } = self;
        let found = async {
            match finding {
                Some(finding) => Event::Found((&mut finding.0).await.ok().flatten()),
                None => future::pending().await,
            }
        };
        // (The clone's to wait for: a change that is waited for and given up would be taken for a told one.)
        let mut read = read.clone();
        let told = async {
            if read.changed().await.is_err() {
                return future::pending().await;
            }
            if let Some(from) = from {
                sleep_until(from).await;
            }
            Event::Read
        };
        future::or(found, told).await
    }
}

/// The icon's menu, being read from here on. It tells itself why there is none.
async fn find(conn: Arc<OnceCell<Connection>>, icon: Address, tell: Tell) -> Option<Menu> {
    let none = |state: &str| tell(&json!({ "state": state }));
    let Ok(conn) = conn.get_or_try_init(|| bus::connection("session bus", Connection::session())).await else {
        none("none");
        return None;
    };
    match timeout(ANSWER, status_icon::menu(conn, &icon.name, &icon.path)).await {
        Ok(Ok(Some(path))) => Some(Menu::read(conn.clone(), Address { name: icon.name, path }, Begins::Open, json!({}), tell)),
        Ok(Ok(None) | Err(Answer::NotThere)) => {
            none("none");
            None
        }
        _ => {
            none("silent");
            None
        }
    }
}

fn value(opening: u64, state: &str, items: Vec<Json>) -> Json {
    json!({ "opening": opening, "state": state, "items": items })
}

/// Leaves so many rows of each menu, and in all: those of the outer menus before those in them.
fn cut(rows: &mut Vec<Json>) {
    let mut left = ROWS;
    let mut menus = vec![rows];
    while !menus.is_empty() {
        let mut inner = Vec::new();
        for menu in menus {
            menu.truncate(ROWS_EACH.min(left));
            left -= menu.len();
            inner.extend(menu.iter_mut().filter_map(|row| row.get_mut("items")?.as_array_mut()));
        }
        menus = inner;
    }
}

/// Whether the row is in these and can be chosen: a person can get to it, and it has a word on it.
fn has(rows: Option<&Vec<Json>>, id: i64) -> bool {
    rows.into_iter().flatten().filter(|row| row["isDisabled"] != true).any(|row| match row["isMenu"] == true {
        true => has(row["items"].as_array(), id),
        false => row["id"] == id && row["isSeparator"] != true && row["title"].as_str().is_some_and(|title| !title.is_empty()),
    })
}

fn parse(line: &[u8]) -> Result<(u64, u64, What), (Option<u64>, &'static str)> {
    let o: Json = serde_json::from_slice(line).map_err(|_| (None, "not a line of JSON"))?;
    let id = o["id"].as_u64().ok_or((None, "a write needs a numeric id"))?;
    if o["write"] != SOURCE {
        return Err((Some(id), "no such source in this family"));
    }
    let of = &o["value"];
    let what = of["open"].as_u64().map(What::Open).or_else(|| of["press"].as_i64().map(What::Press)).or_else(|| (of["close"] == true).then_some(What::Close));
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
    fn only_a_row_that_can_be_chosen_is_pressed() {
        let rows = vec![
            row(1),
            json!({ "id": 2, "title": "x", "isDisabled": true }),
            json!({ "id": 3, "isSeparator": true }),
            menu(4, vec![row(5)]),
            json!({ "id": 6, "title": "m", "isMenu": true, "isDisabled": true, "items": [row(7)] }),
            json!({ "id": 8, "title": "" }),
            json!({ "id": 9 }),
        ];
        let pressed: Vec<i64> = (0..12).filter(|id| has(Some(&rows), *id)).collect();
        assert_eq!(pressed, [1, 5]);
        assert!(!has(None, 1));
    }

    #[test]
    fn a_write_says_one_thing_of_one_opening() {
        let of = |value: Json| parse(json!({ "write": SOURCE, "id": 3, "value": value }).to_string().as_bytes());
        assert_eq!(of(json!({ "opening": 7, "open": 2 })), Ok((3, 7, What::Open(2))));
        assert_eq!(of(json!({ "opening": 7, "press": -4 })), Ok((3, 7, What::Press(-4))));
        assert_eq!(of(json!({ "opening": 7, "close": true })), Ok((3, 7, What::Close)));
        for wrong in [json!({ "open": 2 }), json!({ "opening": 7 }), json!({ "opening": 7, "close": false }), json!({ "opening": 7, "press": 1.5 }), json!(null)] {
            assert_eq!(of(wrong).unwrap_err().0, Some(3));
        }
        assert_eq!(parse(b"{").unwrap_err().0, None);
        assert_eq!(parse(br#"{"write":"statusIcons.items","id":3,"value":{"opening":7,"open":2}}"#).unwrap_err().0, Some(3));
    }
}
