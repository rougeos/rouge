//! What an app says of one status icon (`org.kde.StatusNotifierItem`), made safe to show.
//!
//! Each property is asked for by itself and read by the type it has, never as a value of any type:
//! such a value keeps every byte of a picture as a value of its own, sixty times its size. What is
//! not of its type, or is longer than it may be, is as if it were not said.
use std::fmt;
use std::time::Duration;

use serde_json::{Value as Json, json};
use tokio::time::timeout;
use zbus::Connection;
use zbus::export::serde::de::{self, Deserializer, SeqAccess, Visitor};
use zbus::message::{Body, Flags, Message};
use zbus::zvariant::as_value::Deserialize;
use zbus::zvariant::{ObjectPath, Signature, Type};

use crate::artwork::base64;
use crate::player::clean;

pub const INTERFACE: &str = "org.kde.StatusNotifierItem";
const PROPERTIES: &str = "org.freedesktop.DBus.Properties";

/// How long an app has to say all of it.
const ANSWER: Duration = Duration::from_secs(2);
/// The longest answer that is opened for a word, and the longest title, in characters.
const WORDS: usize = 4096;
const TITLE: usize = 128;
/// The longest answer that is opened for the pictures: one of the largest that is taken, and every
/// smaller one a person's theme could want beside it.
pub const PICTURES: usize = 4 << 20;
/// The longest side of a picture that is taken, in pixels, and of the one that is passed on: the
/// bar draws 16 points, on a screen of three pixels a point at most.
const TAKEN: usize = 512;
const SIDE: usize = 48;
/// The least of its square that a picture must fill, in parts of 255: less cannot be seen.
const LEAST_INK: u32 = 4;
/// The pictures of an answer that are looked at: more sizes than any app has, and an app may send
/// hundreds of thousands.
const SIZES: usize = 32;

#[derive(Debug, PartialEq)]
pub enum Answer {
    Says(Look),
    /// It did not answer in time, or the call did not reach it: that says nothing of the icon.
    Silent,
    /// The app has no such icon.
    NotThere,
}

/// An icon as the bar is told of it.
#[derive(Debug, PartialEq)]
pub struct Look {
    state: &'static str,
    title: Option<String>,
    picture: Option<Picture>,
}

/// A square of pixels, four bytes each: red, green, blue and alpha, not multiplied by it.
#[derive(Debug, PartialEq)]
struct Picture {
    side: usize,
    /// In base64.
    pixels: String,
}

impl Look {
    /// Of an app that has not said anything: it runs, and that is what an icon is for.
    pub fn unsaid() -> Look {
        Look { state: "active", title: None, picture: None }
    }

    pub fn told(&self) -> Json {
        let picture = self.picture.as_ref().map(|picture| json!({ "side": picture.side, "pixels": picture.pixels }));
        json!({ "state": self.state, "title": self.title, "picture": picture })
    }
}

/// The icon at `path` of the connection `name`, all that is taken of it.
pub async fn read(conn: &Connection, name: &str, path: &str) -> Answer {
    let icon = Icon { conn, name, path };
    match timeout(ANSWER, icon.look()).await {
        Ok(Ok(look)) => Answer::Says(look),
        Ok(Err(answer)) => answer,
        Err(_) => Answer::Silent,
    }
}

/// Where the icon at `path` has its menu, on the same connection. None for one that has none.
pub async fn menu(conn: &Connection, name: &str, path: &str) -> Result<Option<String>, Answer> {
    let said = Icon { conn, name, path }.property("Menu", WORDS).await?;
    Ok(said.and_then(|body| Some(body.deserialize::<Deserialize<'_, ObjectPath<'_>>>().ok()?.0.to_string())))
}

/// Gives the app what lets it bring a window forward for the press that it is told of next. No answer is wanted: one
/// that does not know the call has the press all the same.
pub async fn give_token(conn: &Connection, name: &str, path: &str, token: &str) {
    let message = || -> zbus::Result<Message> {
        let call = Message::method_call(path, "ProvideXdgActivationToken")?.destination(name)?.interface(INTERFACE)?;
        call.with_flags(Flags::NoReplyExpected)?.build(&(token,))
    };
    if let Ok(message) = message() {
        _ = conn.send(&message).await;
    }
}

struct Icon<'a> {
    conn: &'a Connection,
    name: &'a str,
    path: &'a str,
}

impl Icon<'_> {
    async fn look(&self) -> Result<Look, Answer> {
        let state = match self.word("Status").await?.as_deref() {
            Some("Passive") => "passive",
            Some("NeedsAttention") => "attention",
            _ => "active",
        };
        let title = self.word("Title").await?.and_then(|title| clean(&title, TITLE));
        let mut picture = None;
        if state == "attention" {
            picture = self.picture("AttentionIconPixmap").await?;
        }
        if picture.is_none() {
            picture = self.picture("IconPixmap").await?;
        }
        Ok(Look { state, title, picture })
    }

    async fn word(&self, property: &str) -> Result<Option<String>, Answer> {
        let said = self.property(property, WORDS).await?;
        Ok(said.and_then(|body| Some(body.deserialize::<Deserialize<'_, &str>>().ok()?.0.to_string())))
    }

    async fn picture(&self, property: &str) -> Result<Option<Picture>, Answer> {
        Ok(self.property(property, PICTURES).await?.and_then(|body| picture(&body)))
    }

    /// The app's answer for one property; `None` for one it does not have, or one longer than `most`.
    async fn property(&self, property: &str, most: usize) -> Result<Option<Body>, Answer> {
        match self.conn.call_method(Some(self.name), self.path, Some(PROPERTIES), "Get", &(INTERFACE, property)).await {
            Ok(reply) => Ok(Some(reply.body()).filter(|body| body.len() <= most)),
            Err(zbus::Error::MethodError(error, ..)) => untold(&error).map(|()| None),
            Err(_) => Err(Answer::Silent),
        }
    }
}

/// What an error in a property's place says: that there is no such icon, that the app was not reached,
/// or only that it has no such property.
fn untold(error: &str) -> Result<(), Answer> {
    match error.strip_prefix("org.freedesktop.DBus.Error.").unwrap_or_default() {
        // (Some libraries say `UnknownMethod` of an object that is not there.)
        "UnknownObject" | "UnknownInterface" | "UnknownMethod" => Err(Answer::NotThere),
        // (An app that has gone is known by the bus's word for that, not by this.)
        "NoReply" | "Timeout" | "TimedOut" | "Disconnected" | "ServiceUnknown" | "NameHasNoOwner" => Err(Answer::Silent),
        _ => Ok(()),
    }
}

/// The first pictures of those an app sends. The others are passed over, and nothing is kept of them.
struct Sent<'a>(Vec<(i32, i32, &'a [u8])>);

impl Type for Sent<'_> {
    const SIGNATURE: &'static Signature = <Vec<(i32, i32, Vec<u8>)>>::SIGNATURE;
}

impl<'de> de::Deserialize<'de> for Sent<'de> {
    fn deserialize<D: Deserializer<'de>>(from: D) -> Result<Self, D::Error> {
        struct First;

        impl<'de> Visitor<'de> for First {
            type Value = Sent<'de>;

            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str("pictures")
            }

            fn visit_seq<A: SeqAccess<'de>>(self, mut of: A) -> Result<Sent<'de>, A::Error> {
                let mut first = Vec::new();
                while let Some(one) = of.next_element()? {
                    if first.len() < SIZES {
                        first.push(one);
                    }
                }
                Ok(Sent(first))
            }
        }
        from.deserialize_seq(First)
    }
}

/// The picture to draw of those an app sends: width, height, and four bytes a pixel, alpha first.
fn picture(body: &Body) -> Option<Picture> {
    let sent = body.deserialize::<Deserialize<'_, Sent<'_>>>().ok()?.0.0;
    let mut sound: Vec<Pixels<'_>> = sent.into_iter().filter_map(|(width, height, pixels)| Pixels::of(width, height, pixels)).collect();
    // The smallest that need not be enlarged, or else the largest there is, of those that can be seen.
    sound.sort_by_key(|picture| {
        let side = picture.width.max(picture.height);
        (side < SIDE, side.abs_diff(SIDE))
    });
    sound.iter().find_map(|picture| {
        let (side, pixels) = picture.square();
        let ink: u32 = pixels.iter().skip(3).step_by(4).map(|alpha| u32::from(*alpha)).sum();
        (ink >= LEAST_INK * (side * side) as u32).then(|| Picture { side, pixels: base64(&pixels) })
    })
}

/// A picture whose size is what it says.
struct Pixels<'a> {
    width: usize,
    height: usize,
    argb: &'a [u8],
}

impl<'a> Pixels<'a> {
    fn of(width: i32, height: i32, argb: &'a [u8]) -> Option<Pixels<'a>> {
        let side = |n: i32| usize::try_from(n).ok().filter(|n| (1..=TAKEN).contains(n));
        let (width, height) = (side(width)?, side(height)?);
        (argb.len() == width * height * 4).then_some(Pixels { width, height, argb })
    }

    /// It in the middle of a square, made smaller where it is larger than `SIDE`: the side, and the
    /// pixels, red first.
    fn square(&self) -> (usize, Vec<u8>) {
        let longest = self.width.max(self.height);
        let side = longest.min(SIDE);
        let (width, height) = ((self.width * side / longest).max(1), (self.height * side / longest).max(1));
        let (left, top) = ((side - width) / 2, (side - height) / 2);
        let mut square = vec![0; side * side * 4];
        for y in 0..height {
            for x in 0..width {
                let at = ((top + y) * side + left + x) * 4;
                square[at..at + 4].copy_from_slice(&self.mean(span(x, width, self.width), span(y, height, self.height)));
            }
        }
        (side, square)
    }

    /// The mean of a part of it. A color counts as much as it covers, so that what is transparent
    /// does not darken an edge.
    fn mean(&self, columns: std::ops::Range<usize>, rows: std::ops::Range<usize>) -> [u8; 4] {
        let count = (columns.len() * rows.len()) as u32;
        let (mut alphas, mut colors) = (0u32, [0u32; 3]);
        for y in rows {
            for x in columns.clone() {
                let at = (y * self.width + x) * 4;
                let alpha = u32::from(self.argb[at]);
                alphas += alpha;
                for (sum, color) in colors.iter_mut().zip(&self.argb[at + 1..at + 4]) {
                    *sum += u32::from(*color) * alpha;
                }
            }
        }
        let color = |sum: u32| (sum + alphas / 2).checked_div(alphas).unwrap_or(0) as u8;
        [color(colors[0]), color(colors[1]), color(colors[2]), ((alphas + count / 2) / count) as u8]
    }
}

/// The pixels of `from` that the pixel `at` of `to` is made of: one at least.
fn span(at: usize, to: usize, from: usize) -> std::ops::Range<usize> {
    at * from / to..((at + 1) * from).div_ceil(to)
}

#[cfg(test)]
mod tests {
    use zbus::message::Message;
    use zbus::zvariant::Value;

    use super::*;

    type Pictures = Vec<(i32, i32, Vec<u8>)>;

    fn body(value: Value<'_>) -> Body {
        Message::method_call("/a", "B").unwrap().build(&value).unwrap().body()
    }

    fn read(sent: Pictures) -> Option<Picture> {
        picture(&body(Value::from(sent)))
    }

    fn of_one_color(width: i32, height: i32, argb: [u8; 4]) -> (i32, i32, Vec<u8>) {
        (width, height, argb.repeat((width * height) as usize))
    }

    #[test]
    fn the_smallest_that_need_not_be_enlarged_is_drawn() {
        let sides = |sent: &[i32]| read(sent.iter().map(|side| of_one_color(*side, *side, [255, *side as u8, 0, 0])).collect());
        let red = |side: usize, red: u8| Some(Picture { side, pixels: base64(&[red, 0, 0, 255].repeat(side * side)) });
        assert_eq!(sides(&[16, 22, 64, 128]), red(48, 64));
        assert_eq!(sides(&[128, 48, 16]), red(48, 48));
        assert_eq!(sides(&[16, 32, 22]), red(32, 32));
        assert_eq!(sides(&[]), None);
    }

    #[test]
    fn a_size_that_is_not_the_pixels_is_no_picture() {
        let of = |width: i32, height: i32, bytes: usize| read(vec![(width, height, vec![255; bytes])]);
        assert!(of(2, 2, 16).is_some() && of(512, 1, 2048).is_some());
        for (width, height, bytes) in [(2, 2, 15), (2, 2, 17), (2, 2, 0), (0, 0, 0), (0, 4, 0), (-2, -2, 16), (513, 1, 2052), (1, 513, 2052), (i32::MIN, 1, 4), (i32::MAX, i32::MAX, 4), (65536, 65536, 0)] {
            assert_eq!(of(width, height, bytes), None, "{width} by {height} in {bytes} bytes");
        }
        // One that is wrong does not take the others with it.
        assert_eq!(read(vec![(9, 9, vec![1]), of_one_color(1, 1, [255, 1, 2, 3])]), Some(Picture { side: 1, pixels: base64(&[1, 2, 3, 255]) }));
    }

    #[test]
    fn nothing_but_pictures_is_read_as_pictures() {
        let words = Value::from("a word");
        let bytes = Value::from(vec![0u8; 64]);
        assert_eq!((picture(&body(words)), picture(&body(bytes))), (None, None));
    }

    #[test]
    fn one_that_cannot_be_seen_is_none() {
        assert_eq!(read(vec![of_one_color(32, 32, [0, 255, 255, 255])]), None);
        assert_eq!(read(vec![of_one_color(32, 32, [3, 255, 255, 255])]), None);
        let mut dot = of_one_color(32, 32, [0, 0, 0, 0]);
        dot.2[..4].copy_from_slice(&[255; 4]);
        assert_eq!(read(vec![dot]), None);
        assert!(read(vec![of_one_color(32, 32, [40, 255, 255, 255])]).is_some());
        // It does not hide another that can.
        let unseen = || of_one_color(48, 48, [0, 1, 2, 3]);
        let seen = || of_one_color(64, 64, [255, 7, 8, 9]);
        assert_eq!(read(vec![unseen(), seen()]).map(|picture| picture.side), Some(48));
        assert!(read((1..SIZES).map(|_| unseen()).chain([seen()]).collect()).is_some());
        assert_eq!(read((0..SIZES).map(|_| unseen()).chain([seen()]).collect()), None);
    }

    #[test]
    fn an_error_is_no_icon_no_answer_or_no_property() {
        let of = |error: &str| untold(&format!("org.freedesktop.DBus.Error.{error}"));
        assert_eq!((of("UnknownObject"), of("UnknownMethod")), (Err(Answer::NotThere), Err(Answer::NotThere)));
        assert_eq!((of("NoReply"), of("ServiceUnknown")), (Err(Answer::Silent), Err(Answer::Silent)));
        assert_eq!((of("UnknownProperty"), of("InvalidArgs"), untold("org.example.UnknownObject")), (Ok(()), Ok(()), Ok(())));
    }

    #[test]
    fn an_edge_keeps_its_color_and_an_oblong_its_shape() {
        // Each pixel of the smaller is half a red one and half a transparent one, whose blue does not count.
        let pixels = Pixels { width: 96, height: 48, argb: &[[255, 200, 0, 0], [0, 0, 0, 255]].concat().repeat(48 * 48) };
        let (side, square) = pixels.square();
        assert_eq!((side, square.len()), (48, 48 * 48 * 4));
        let row = |y: usize| &square[y * 48 * 4..(y + 1) * 48 * 4];
        assert!(row(11).iter().all(|byte| *byte == 0) && row(36).iter().all(|byte| *byte == 0));
        assert_eq!(row(12), [200, 0, 0, 128].repeat(48));
        assert_eq!(row(35), [200, 0, 0, 128].repeat(48));
        // The thinnest there is has a pixel still.
        assert_eq!(Pixels { width: 512, height: 1, argb: &[255; 2048] }.square().1.iter().filter(|byte| **byte == 255).count(), 48 * 4);
    }
}
