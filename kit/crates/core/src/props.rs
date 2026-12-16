//! A node's props, decoded from the JSON object an interface sends. Each is defined by what it
//! means; `docs/protocol.md` lists them.

use serde::Deserialize;

use crate::role::Role;
use crate::style::Style;

/// A property a binding drives.
#[derive(Deserialize, Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[serde(rename_all = "lowercase")]
pub enum BindTarget {
    Opacity,
    /// Horizontal offset in points.
    X,
    /// Vertical offset in points.
    Y,
    Scale,
    /// Rotation in degrees.
    Rotate,
    /// Blur radius in points.
    Blur,
    #[serde(other)]
    Unknown,
}

/// A binding from a named shared value (a scroll offset or a drag) to one property, evaluated
/// on the drawing thread every frame the source moves: no rebuild and no event to the interface.
#[derive(Deserialize, Clone, Debug, PartialEq)]
pub struct Bind {
    #[serde(rename = "p")]
    pub target: BindTarget,
    /// The shared value's name.
    pub src: String,
    /// Input range of the source.
    pub i: [f32; 2],
    /// Output range of the property.
    pub o: [f32; 2],
    /// Extrapolate beyond the ranges instead of clamping.
    #[serde(default)]
    pub extend: bool,
}

/// The axes a drag follows.
#[derive(Deserialize, Clone, Copy, Debug, PartialEq, Eq, Default)]
#[serde(rename_all = "lowercase")]
pub enum Axis {
    X,
    Y,
    #[default]
    #[serde(other)]
    Both,
}

/// The element follows the pointer while pressed and springs back on release.
#[derive(Deserialize, Clone, Debug, PartialEq)]
pub struct Drag {
    #[serde(default)]
    pub axis: Axis,
    /// The shared value the drag publishes (its travel along the axis, x for both).
    #[serde(default)]
    pub value: Option<String>,
    /// The spring back to rest: duration, bounce.
    #[serde(default)]
    pub spring: Option<[f32; 2]>,
}

#[derive(Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
pub struct Props {
    /// Compiled classes.
    pub tw: Option<Style>,
    /// Inline style, the same shape; merged after `tw`.
    pub style: Option<Style>,
    /// The stable id for agents, tests and accessibility (React's `testID`).
    pub id: Option<String>,
    pub role: Option<Role>,
    /// The accessible name.
    pub label: Option<String>,
    pub checked: Option<bool>,
    pub disabled: bool,
    /// A popup or a region this element controls is open (ARIA's `expanded`).
    pub expanded: bool,
    pub selected: bool,
    /// The item keyboard or pointer tracking is on, in a menu or a list.
    pub highlighted: bool,
    /// The element's value is not valid.
    pub invalid: bool,
    pub focusable: Option<bool>,
    /// Event listeners present, as [`crate::protocol::listen`] bits.
    pub ev: u32,
    /// A text node's text.
    pub text: Option<String>,
    pub value: Option<String>,
    pub placeholder: Option<String>,
    /// A password field.
    pub secure: bool,
    pub multiline: bool,
    pub autofocus: bool,
    // Motion that is not a style
    /// The spring for this node's layout and paint changes: duration, bounce.
    pub spring: Option<[f32; 2]>,
    /// Shared-element transition id: an element leaving and one arriving with the same id
    /// morph into each other.
    pub matched: Option<String>,
    /// Animate changes of position and size.
    pub layout: bool,
    // Virtual list
    /// Number of rows.
    pub count: Option<usize>,
    /// Row height in points.
    pub estimate: Option<f32>,
    /// A row's index, on a child of a virtual list.
    pub index: Option<usize>,
    // UI-thread bindings
    /// Publish this scroll area's vertical offset as a shared value of this name.
    pub scroll_value: Option<String>,
    pub bind: Option<Vec<Bind>>,
    pub drag: Option<Drag>,
    /// A scroll area that scrolls horizontally.
    pub horizontal: bool,
    /// Publish the drawn rectangle for [`crate::protocol::Request::Rect`].
    pub measure: bool,
    /// A surface's source: the name its producer presents frames under ([`crate::surface`]).
    pub source: Option<String>,
}

impl Props {
    /// Decodes props; props that cannot be decoded become the defaults, with a message.
    pub fn decode(raw: &serde_json::Map<String, serde_json::Value>) -> Result<Props, String> {
        serde_json::from_value::<Props>(serde_json::Value::Object(raw.clone())).map_err(|e| format!("bad props {e}: {}", serde_json::Value::Object(raw.clone())))
    }

    pub fn listens(&self, bit: u32) -> bool {
        self.ev & bit != 0
    }

    /// The component states that select a style's state parts.
    pub fn states(&self) -> crate::style::States {
        crate::style::States {
            open: self.expanded,
            checked: self.checked == Some(true),
            selected: self.selected,
            highlighted: self.highlighted,
            invalid: self.invalid,
            disabled: self.disabled,
        }
    }

    /// Whether a style here has lengths relative to the window.
    pub fn uses_window(&self) -> bool {
        self.tw.as_ref().is_some_and(|s| s.uses_window()) || self.style.as_ref().is_some_and(|s| s.uses_window())
    }
}
