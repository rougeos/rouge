//! The touchpad trace format (D222, T478): what a touchpad's contacts were,
//! frame by frame, and what the stock input library made of them, as JSON
//! lines. It is written down in `docs/trace-format.md`, with its version; this
//! crate is its one reader and writer, and holds the generator of synthetic
//! traces (`synth`).
//!
//! A trace is a header line, then lines of four kinds, each with its time in
//! microseconds on the monotonic clock:
//!
//! - `f`, a frame: the whole state of the pad when the kernel ended a report
//!   (every contact down, the buttons held, the finger count), so that any
//!   line can be read alone;
//! - `drop`, the kernel's queue overflowed: what came between was lost, and
//!   the next frame is the state read back;
//! - `mark`, a line a person typed while recording ("stroke 3: 80 mm up");
//! - `lib`, an event of the stock input library's, from its own reading of
//!   the same contacts (the recorder's `--lib`), or the generator's stand-in.
//!
//! The reader checks what a later stage relies on (one header first, of this
//! version; times that never go back within a stream; contacts in the
//! header's slots, one per slot; only the axes the header has), and refuses
//! the trace at the first line that breaks it, naming the line.

pub mod synth;

use std::{
    fmt,
    io::{self, BufRead, Write},
};

use serde::{Deserialize, Serialize};

/// The format's version: the header's `v`. A reader refuses any other.
pub const VERSION: u32 = 1;

/// One line of a trace.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "k", rename_all = "snake_case")]
pub enum Line {
    /// The header, first and once.
    Trace(Header),
    /// A frame: the pad's state at the end of a report.
    F(Frame),
    /// The kernel dropped events; the next frame is the state read back.
    Drop { t: u64 },
    /// A line typed by the person recording.
    Mark { t: u64, text: String },
    /// An event of the stock input library's (or the generator's stand-in).
    Lib(Lib),
}

impl Line {
    /// The line's time in microseconds; none for the header.
    pub fn time(&self) -> Option<u64> {
        match self {
            Line::Trace(_) => None,
            Line::F(f) => Some(f.t),
            Line::Drop { t } | Line::Mark { t, .. } => Some(*t),
            Line::Lib(l) => Some(l.t),
        }
    }
}

/// What the pad is: read from the device when it is opened. Its name, its
/// maker's and model's numbers, its path and its serial are never in it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Header {
    /// The format's version (`VERSION`).
    pub v: u32,
    /// The clock of every time: the kernel's monotonic clock.
    pub clock: Clock,
    /// Who made the trace.
    pub origin: Origin,
    /// Whether the device's figures below are made up (every synthetic
    /// trace's are, and says so).
    pub invented: bool,
    pub axes: Axes,
    /// How many contacts the pad tracks at once (its multitouch slots).
    pub slots: u32,
    /// The kernel's properties of the device.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub props: Vec<Prop>,
    /// The buttons it has.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub buttons: Vec<Button>,
    /// The most fingers it can count, tracked or not (from one to five).
    pub fingers: u32,
    /// Whether its reports carry the device's own time stamp (`msc`).
    pub msc: bool,
    /// Whether it can give haptic feedback.
    pub haptic: bool,
    /// The stock input library's settings, when the trace has its events.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lib: Option<LibInfo>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Clock {
    Monotonic,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Origin {
    /// The recorder, from a device.
    Recorder,
    /// The generator (`synth`), from a script.
    Generator,
}

/// The device's axes: position always; pressure, contact size and
/// orientation when it reports them.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Axes {
    pub x: Axis,
    pub y: Axis,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pressure: Option<Range>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub touch_major: Option<Axis>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub touch_minor: Option<Axis>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub orientation: Option<Range>,
}

/// An axis's range, and its resolution in units a millimeter (0 when the
/// device does not say).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Axis {
    pub min: i32,
    pub max: i32,
    pub res: i32,
}

/// An axis with no physical unit.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Range {
    pub min: i32,
    pub max: i32,
}

/// The kernel's device properties that a touchpad can have.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Prop {
    Pointer,
    Direct,
    /// The whole pad is a button.
    Buttonpad,
    /// Only the bounding box of the contacts is real.
    SemiMt,
    Topbuttonpad,
    /// A pressure pad (a force sensor rather than a switch).
    Pressurepad,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Button {
    Left,
    Right,
    Middle,
}

/// The pad's state at the end of one report.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Frame {
    /// When the kernel ended the report, in microseconds.
    pub t: u64,
    /// The device's own time stamp, in microseconds, when it has one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub msc: Option<u64>,
    /// Every contact down, by slot.
    pub c: Vec<Contact>,
    /// The buttons held.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub btn: Vec<Button>,
    /// The fingers the device counts (it may count more than it tracks).
    pub n: u32,
}

/// One contact down.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Contact {
    /// Its slot.
    pub s: u32,
    /// Its tracking id: the same from its touch to its lift.
    pub id: i32,
    pub x: i32,
    pub y: i32,
    /// Pressure.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub p: Option<i32>,
    /// The contact's size, its long and short axes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub maj: Option<i32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub min: Option<i32>,
    /// Its orientation.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub o: Option<i32>,
    /// What the device says touches: a finger unless it says otherwise.
    #[serde(default, skip_serializing_if = "Tool::is_finger")]
    pub tool: Tool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Tool {
    #[default]
    Finger,
    Pen,
    Palm,
    Other,
}

impl Tool {
    fn is_finger(&self) -> bool {
        *self == Tool::Finger
    }
}

/// The stock input library's settings for the trace's events.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct LibInfo {
    /// Whose events they are: the library's, or the generator's stand-in.
    pub by: LibBy,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tap_to_click: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tap_and_drag: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub natural_scrolling: Option<bool>,
    /// Its pointer speed, from -1 to 1.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub speed: Option<f64>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LibBy {
    Library,
    Generator,
}

/// An event of the stock input library's, at its own time.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Lib {
    pub t: u64,
    #[serde(flatten)]
    pub ev: LibEvent,
}

/// The library's events that the compositor takes from a touchpad. Its
/// amounts are in its own units (for scroll and motion, as the compositor
/// receives them).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "ev", rename_all = "snake_case")]
pub enum LibEvent {
    /// A scroll; a finger's 0 on an axis is its stop.
    Scroll {
        source: ScrollSource,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        dx: Option<f64>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        dy: Option<f64>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        v120_x: Option<f64>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        v120_y: Option<f64>,
    },
    /// The pointer moved: accelerated, and as the fingers moved (`ux`, `uy`).
    Motion { dx: f64, dy: f64, ux: f64, uy: f64 },
    Button { button: Button, pressed: bool },
    HoldBegin { fingers: u32 },
    HoldEnd { cancelled: bool },
    PinchBegin { fingers: u32 },
    PinchUpdate { dx: f64, dy: f64, scale: f64, angle: f64 },
    PinchEnd { cancelled: bool },
    SwipeBegin { fingers: u32 },
    SwipeUpdate { dx: f64, dy: f64 },
    SwipeEnd { cancelled: bool },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ScrollSource {
    Finger,
    Continuous,
    Wheel,
    WheelTilt,
}

/// A whole trace: its header and its lines, in the order written.
#[derive(Clone, Debug, PartialEq)]
pub struct Trace {
    pub header: Header,
    pub lines: Vec<Line>,
}

/// Why a trace was refused: its line (from 1) and what is wrong.
#[derive(Debug)]
pub struct Error {
    pub line: usize,
    pub what: String,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "line {}: {}", self.line, self.what)
    }
}

impl std::error::Error for Error {}

fn err(line: usize, what: impl Into<String>) -> Error {
    Error { line, what: what.into() }
}

/// The checks of a trace's lines as they come, for the reader and the
/// writers alike.
#[derive(Debug, Default)]
pub struct Checker {
    header: Option<Header>,
    line: usize,
    frame_t: u64,
    lib_t: u64,
}

impl Checker {
    /// One more line; the error names it.
    pub fn check(&mut self, l: &Line) -> Result<(), Error> {
        self.line += 1;
        let n = self.line;
        let Some(h) = &self.header else {
            let Line::Trace(h) = l else { return Err(err(n, "the first line is not the header")) };
            if h.v != VERSION {
                return Err(err(n, format!("version {}, not {VERSION}", h.v)));
            }
            if h.origin == Origin::Generator && !h.invented {
                return Err(err(n, "a generated trace's figures are invented, and it must say so"));
            }
            if h.slots == 0 || h.slots > 64 || h.fingers == 0 || h.fingers > 5 {
                return Err(err(n, "slots from 1 to 64, fingers from 1 to 5"));
            }
            if h.axes.x.min >= h.axes.x.max || h.axes.y.min >= h.axes.y.max {
                return Err(err(n, "an empty position axis"));
            }
            self.header = Some(h.clone());
            return Ok(());
        };
        match l {
            Line::Trace(_) => return Err(err(n, "a second header")),
            Line::F(f) => {
                if f.t < self.frame_t {
                    return Err(err(n, format!("a frame at {} after one at {}", f.t, self.frame_t)));
                }
                self.frame_t = f.t;
                if f.n > h.fingers {
                    return Err(err(n, format!("{} fingers counted on a pad that counts {}", f.n, h.fingers)));
                }
                let mut seen = 0u64;
                for c in &f.c {
                    if c.s >= h.slots {
                        return Err(err(n, format!("slot {} on a pad of {} slots", c.s, h.slots)));
                    }
                    if seen & (1 << c.s) != 0 {
                        return Err(err(n, format!("slot {} twice in one frame", c.s)));
                    }
                    seen |= 1 << c.s;
                    if c.id < 0 {
                        return Err(err(n, "a contact down with no tracking id"));
                    }
                    let axes = &h.axes;
                    if (c.p.is_some() && axes.pressure.is_none())
                        || (c.maj.is_some() && axes.touch_major.is_none())
                        || (c.min.is_some() && axes.touch_minor.is_none())
                        || (c.o.is_some() && axes.orientation.is_none())
                    {
                        return Err(err(n, "a contact with an axis the header does not have"));
                    }
                }
                if let Some(b) = f.btn.iter().find(|b| !h.buttons.contains(b)) {
                    return Err(err(n, format!("button {b:?}, which the header does not have")));
                }
            }
            Line::Drop { t } | Line::Mark { t, .. } => {
                if *t < self.frame_t {
                    return Err(err(n, format!("a line at {t} after a frame at {}", self.frame_t)));
                }
            }
            Line::Lib(e) => {
                if h.lib.is_none() {
                    return Err(err(n, "a library event in a trace whose header has no `lib`"));
                }
                if e.t < self.lib_t {
                    return Err(err(n, format!("a library event at {} after one at {}", e.t, self.lib_t)));
                }
                self.lib_t = e.t;
            }
        }
        Ok(())
    }
}

/// Read and check a whole trace. Blank lines are skipped.
pub fn read(r: impl BufRead) -> Result<Trace, Error> {
    let mut checker = Checker::default();
    let mut header = None;
    let mut lines = Vec::new();
    for (i, text) in r.lines().enumerate() {
        let text = text.map_err(|e| err(i + 1, format!("read: {e}")))?;
        if text.trim().is_empty() {
            continue;
        }
        let l: Line = serde_json::from_str(&text).map_err(|e| err(i + 1, e.to_string()))?;
        checker.check(&l).map_err(|e| err(i + 1, e.what))?;
        match l {
            Line::Trace(h) => header = Some(h),
            l => lines.push(l),
        }
    }
    let header = header.ok_or_else(|| err(0, "no header: an empty trace"))?;
    Ok(Trace { header, lines })
}

/// One line as written: compact JSON, no line break.
pub fn to_text(l: &Line) -> String {
    serde_json::to_string(l).expect("a line is always written")
}

/// A writer of a trace line by line, for the recorder: each line checked as
/// the reader will check it, written and flushed at once, so that a trace cut
/// short by a crash or a lost power is still read up to its last line.
pub struct Writer<W: Write> {
    out: W,
    checker: Checker,
}

impl<W: Write> Writer<W> {
    /// Start a trace with its header.
    pub fn new(out: W, header: Header) -> io::Result<Self> {
        let mut w = Writer { out, checker: Checker::default() };
        w.line(&Line::Trace(header))?;
        Ok(w)
    }

    pub fn line(&mut self, l: &Line) -> io::Result<()> {
        self.checker.check(l).map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e.to_string()))?;
        writeln!(self.out, "{}", to_text(l))?;
        self.out.flush()
    }
}

impl Trace {
    /// The whole trace as text, one line each.
    pub fn to_text(&self) -> String {
        let mut s = to_text(&Line::Trace(self.header.clone()));
        s.push('\n');
        for l in &self.lines {
            s.push_str(&to_text(l));
            s.push('\n');
        }
        s
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn header() -> Header {
        Header {
            v: VERSION,
            clock: Clock::Monotonic,
            origin: Origin::Generator,
            invented: true,
            axes: Axes {
                x: Axis { min: 0, max: 4000, res: 40 },
                y: Axis { min: 0, max: 2400, res: 40 },
                pressure: Some(Range { min: 0, max: 255 }),
                touch_major: None,
                touch_minor: None,
                orientation: None,
            },
            slots: 5,
            props: vec![Prop::Pointer, Prop::Buttonpad],
            buttons: vec![Button::Left],
            fingers: 5,
            msc: true,
            haptic: false,
            lib: Some(LibInfo { by: LibBy::Generator, tap_to_click: Some(true), tap_and_drag: None, natural_scrolling: None, speed: Some(0.0) }),
        }
    }

    fn contact(s: u32, id: i32, x: i32, y: i32) -> Contact {
        Contact { s, id, x, y, p: Some(40), maj: None, min: None, o: None, tool: Tool::Finger }
    }

    fn text(lines: &[&str]) -> String {
        let mut s = to_text(&Line::Trace(header()));
        for l in lines {
            s.push('\n');
            s.push_str(l);
        }
        s
    }

    #[test]
    fn every_kind_of_line_round_trips() {
        let t = Trace {
            header: header(),
            lines: vec![
                Line::F(Frame { t: 10, msc: Some(3), c: vec![contact(0, 7, 100, 200), contact(1, 8, 300, 200)], btn: vec![Button::Left], n: 2 }),
                Line::Lib(Lib { t: 10, ev: LibEvent::Scroll { source: ScrollSource::Finger, dx: None, dy: Some(-1.25), v120_x: None, v120_y: None } }),
                Line::Lib(Lib { t: 11, ev: LibEvent::Motion { dx: 0.1, dy: -0.30000000000000004, ux: 1e-9, uy: 0.0 } }),
                Line::Lib(Lib { t: 12, ev: LibEvent::PinchUpdate { dx: 0.0, dy: 0.0, scale: 1.0625, angle: -3.5 } }),
                Line::Drop { t: 20 },
                Line::Mark { t: 20, text: "stroke 1: 40 mm up, \"slow\"".into() },
                Line::F(Frame { t: 20, msc: None, c: vec![], btn: vec![], n: 0 }),
            ],
        };
        let back = read(t.to_text().as_bytes()).unwrap();
        assert_eq!(back, t);
        // Written twice, the same bytes.
        assert_eq!(back.to_text(), t.to_text());
    }

    #[test]
    fn the_wire_form_is_as_documented() {
        let l = Line::F(Frame { t: 5, msc: None, c: vec![contact(0, 1, 2, 3)], btn: vec![], n: 1 });
        assert_eq!(to_text(&l), r#"{"k":"f","t":5,"c":[{"s":0,"id":1,"x":2,"y":3,"p":40}],"n":1}"#);
        let l = Line::Lib(Lib { t: 6, ev: LibEvent::HoldEnd { cancelled: true } });
        assert_eq!(to_text(&l), r#"{"k":"lib","t":6,"ev":"hold_end","cancelled":true}"#);
        let palm = Contact { tool: Tool::Palm, p: None, ..contact(1, 2, 0, 0) };
        assert_eq!(serde_json::to_string(&palm).unwrap(), r#"{"s":1,"id":2,"x":0,"y":0,"tool":"palm"}"#);
    }

    #[test]
    fn another_version_is_refused() {
        let mut h = header();
        h.v = 2;
        let e = read(to_text(&Line::Trace(h)).as_bytes()).unwrap_err();
        assert_eq!(e.line, 1);
        assert!(e.what.contains("version 2"), "{e}");
    }

    #[test]
    fn a_generated_trace_says_it_is_invented() {
        let mut h = header();
        h.invented = false;
        assert!(read(to_text(&Line::Trace(h)).as_bytes()).is_err());
    }

    #[test]
    fn what_is_refused_names_its_line() {
        let cases: &[(&[&str], usize, &str)] = &[
            (&[r#"{"k":"f","t":5,"c":[],"n":0}"#, r#"{"k":"f","t":4,"c":[],"n":0}"#], 3, "after one at 5"),
            (&[r#"{"k":"f","t":5,"c":[{"s":5,"id":1,"x":0,"y":0}],"n":1}"#], 2, "slot 5"),
            (&[r#"{"k":"f","t":5,"c":[{"s":1,"id":1,"x":0,"y":0},{"s":1,"id":2,"x":0,"y":0}],"n":2}"#], 2, "twice"),
            (&[r#"{"k":"f","t":5,"c":[{"s":1,"id":-1,"x":0,"y":0}],"n":1}"#], 2, "tracking id"),
            (&[r#"{"k":"f","t":5,"c":[{"s":1,"id":1,"x":0,"y":0,"maj":3}],"n":1}"#], 2, "axis"),
            (&[r#"{"k":"f","t":5,"c":[],"btn":["right"],"n":0}"#], 2, "Right"),
            (&[r#"{"k":"f","t":5,"c":[],"n":6}"#], 2, "6 fingers"),
            (&[r#"{"k":"lib","t":5,"ev":"hold_begin","fingers":2}"#, r#"{"k":"lib","t":4,"ev":"hold_end","cancelled":false}"#], 3, "after one at 5"),
            (&[r#"{"k":"f","t":9,"c":[],"n":0}"#, r#"{"k":"mark","t":8,"text":"x"}"#], 3, "after a frame"),
            (&[r#"{"k":"nope","t":1}"#], 2, "nope"),
            (&[r#"{"k":"lib","t":5,"ev":"tap"}"#], 2, "tap"),
        ];
        for (lines, at, says) in cases {
            let e = read(text(lines).as_bytes()).unwrap_err();
            assert_eq!(e.line, *at, "{lines:?}: {e}");
            assert!(e.what.contains(says), "{lines:?}: {e}");
        }
        // A second header, and library events with no `lib` in the header.
        let e = read(text(&[&to_text(&Line::Trace(header()))]).as_bytes()).unwrap_err();
        assert!(e.what.contains("second header"), "{e}");
        let mut h = header();
        h.lib = None;
        let s = format!("{}\n{}", to_text(&Line::Trace(h)), r#"{"k":"lib","t":5,"ev":"hold_begin","fingers":2}"#);
        assert!(read(s.as_bytes()).unwrap_err().what.contains("no `lib`"));
        // Nothing at all, and a frame before the header.
        assert!(read("".as_bytes()).is_err());
        assert_eq!(read(r#"{"k":"f","t":5,"c":[],"n":0}"#.as_bytes()).unwrap_err().line, 1);
    }

    #[test]
    fn the_writer_refuses_what_the_reader_would() {
        let mut out = Vec::new();
        {
            let mut w = Writer::new(&mut out, header()).unwrap();
            w.line(&Line::F(Frame { t: 5, msc: None, c: vec![], btn: vec![], n: 0 })).unwrap();
            assert!(w.line(&Line::F(Frame { t: 4, msc: None, c: vec![], btn: vec![], n: 0 })).is_err());
        }
        let back = read(out.as_slice()).unwrap();
        assert_eq!(back.lines.len(), 1);
    }
}
