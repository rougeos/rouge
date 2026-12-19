//! Shell surfaces: pieces of the screen that an app with no window draws, attached to the display
//! rather than placed by the user (the desktop's background, a bar, a dock, an overlay, the
//! launcher's panel). A `shell_surface` element at the top of such an app's tree is one surface:
//! mounted it is shown, removed it is gone, and its props change it while it is shown
//! (`docs/shell-surfaces.md`). Only the desktop's own processes can open one.
//!
//! Everything here is in our words: what a surface sits between, the edge it is attached to,
//! the space it keeps windows out of, when it has the keyboard. How a backend gets such a surface
//! from the display server is the backend's business.

use serde::Deserialize;

/// The exit status of an app with no window where no shell surface can be had (a display server
/// that offers none to this process, macOS, Windows): `EX_UNAVAILABLE` of `sysexits.h`. Our
/// compositor does not start a shell process again that exits with it.
pub const UNAVAILABLE_EXIT: i32 = 69;

/// What a surface sits between, from the bottom of the screen up.
#[derive(Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum Level {
    /// Under everything: the desktop's background.
    Background,
    /// Above the background, under every window.
    BelowWindows,
    /// Above the windows, under a full-screen window: a bar, a dock.
    AboveWindows,
    /// Above everything, full-screen windows included: an overlay, the launcher.
    AboveAll,
}

/// The edge of the display a surface is attached to.
#[derive(Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum ScreenEdge {
    Top,
    Bottom,
    Left,
    Right,
}

impl ScreenEdge {
    /// Whether the edge runs across the display (top, bottom) rather than down it.
    pub fn is_horizontal(self) -> bool {
        matches!(self, ScreenEdge::Top | ScreenEdge::Bottom)
    }
}

/// Where a surface sits along its edge.
#[derive(Deserialize, Clone, Copy, Debug, Default, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum EdgeAlign {
    /// The whole length of the edge (the display's width for a top or bottom bar).
    #[default]
    Stretch,
    Start,
    Center,
    End,
}

/// When a surface has the keyboard.
#[derive(Deserialize, Clone, Copy, Debug, Default, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum Keyboard {
    /// Never: presses on it leave the keyboard where it was.
    #[default]
    Never,
    /// When pressed, as a window takes it.
    OnPress,
    /// The whole time it is shown; no other app gets keys meanwhile. Removing the surface, or
    /// changing this, gives the keyboard back.
    WhileShown,
}

/// Whether presses stop at a surface.
#[derive(Deserialize, Clone, Copy, Debug, Default, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Pointer {
    /// Presses and hovering stop at it.
    #[default]
    All,
    /// Presses go through it to what is under it, and it hears no hovering.
    None,
}

/// A shell surface's props (the `shell` prop of a `shell_surface` element).
#[derive(Deserialize, Clone, Debug, PartialEq)]
pub struct ShellSurface {
    /// What the surface is ("background", "menu-bar"), unique in the app: for the compositor's
    /// rules, the inspect interface and the tests.
    pub name: String,
    pub level: Level,
    /// The edge it is attached to; none: it fills the display.
    #[serde(default)]
    pub edge: Option<ScreenEdge>,
    #[serde(default)]
    pub align: EdgeAlign,
    /// Points between it and its edge.
    #[serde(default)]
    pub offset: f32,
    /// Windows are kept out of the space it covers along its edge.
    #[serde(default)]
    pub reserves: bool,
    #[serde(default)]
    pub keyboard: Keyboard,
    #[serde(default)]
    pub pointer: Pointer,
    /// The display it is on; none: the main display.
    #[serde(default)]
    pub display: Option<String>,
}

/// Which of a surface's axes the display decides; the others are its content's.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DisplaySized {
    pub width: bool,
    pub height: bool,
}

impl ShellSurface {
    /// The axes the display decides: both without an edge (it fills the display), the edge's
    /// length when it stretches along it, none otherwise.
    pub fn display_sized(&self) -> DisplaySized {
        match (self.edge, self.align) {
            (None, _) => DisplaySized { width: true, height: true },
            (Some(e), EdgeAlign::Stretch) => DisplaySized { width: e.is_horizontal(), height: !e.is_horizontal() },
            (Some(_), _) => DisplaySized { width: false, height: false },
        }
    }

    /// The points windows are kept out of along its edge, for a surface of `size` (width,
    /// height): its size across its edge plus its offset, whole points rounded up so that a
    /// window never overlaps a fraction of it. None when it reserves nothing.
    pub fn reserved(&self, size: (f32, f32)) -> Option<u32> {
        let edge = self.edge.filter(|_| self.reserves)?;
        let across = if edge.is_horizontal() { size.1 } else { size.0 };
        let total = across.max(0.0) + self.offset.max(0.0);
        total.is_finite().then(|| total.ceil() as u32)
    }

    /// The name the surface is known by to the display server: the app's id and the surface's
    /// name (`io.rouge.Dock.dock`), or the name alone for an app with no id.
    pub fn namespace(&self, app_id: Option<&str>) -> String {
        match app_id.filter(|s| !s.is_empty()) {
            Some(id) => format!("{id}.{}", self.name),
            None => self.name.clone(),
        }
    }
}

impl Level {
    pub fn name(self) -> &'static str {
        match self {
            Level::Background => "background",
            Level::BelowWindows => "belowWindows",
            Level::AboveWindows => "aboveWindows",
            Level::AboveAll => "aboveAll",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(v: serde_json::Value) -> ShellSurface {
        serde_json::from_value(v).unwrap()
    }

    #[test]
    fn defaults_and_names_on_the_wire() {
        let s = parse(serde_json::json!({"name": "background", "level": "background"}));
        assert_eq!(s.edge, None);
        assert_eq!(s.align, EdgeAlign::Stretch);
        assert_eq!(s.keyboard, Keyboard::Never);
        assert_eq!(s.pointer, Pointer::All);
        assert!(!s.reserves);
        let s = parse(serde_json::json!({"name": "launcher", "level": "aboveAll", "keyboard": "whileShown", "pointer": "none", "edge": "top", "align": "center", "offset": 48}));
        assert_eq!((s.level, s.keyboard, s.pointer, s.edge, s.align, s.offset), (Level::AboveAll, Keyboard::WhileShown, Pointer::None, Some(ScreenEdge::Top), EdgeAlign::Center, 48.0));
        assert!(serde_json::from_value::<ShellSurface>(serde_json::json!({"name": "x", "level": "top"})).is_err());
    }

    #[test]
    fn the_display_sizes_what_a_surface_stretches_along() {
        let fill = parse(serde_json::json!({"name": "b", "level": "background"}));
        assert_eq!(fill.display_sized(), DisplaySized { width: true, height: true });
        let bar = parse(serde_json::json!({"name": "b", "level": "aboveWindows", "edge": "top"}));
        assert_eq!(bar.display_sized(), DisplaySized { width: true, height: false });
        let side = parse(serde_json::json!({"name": "b", "level": "aboveWindows", "edge": "left"}));
        assert_eq!(side.display_sized(), DisplaySized { width: false, height: true });
        let dock = parse(serde_json::json!({"name": "d", "level": "aboveWindows", "edge": "bottom", "align": "center"}));
        assert_eq!(dock.display_sized(), DisplaySized { width: false, height: false });
    }

    #[test]
    fn reserved_space_follows_the_size_across_the_edge() {
        let bar = parse(serde_json::json!({"name": "b", "level": "aboveWindows", "edge": "top", "reserves": true}));
        assert_eq!(bar.reserved((1280.0, 28.0)), Some(28));
        assert_eq!(bar.reserved((1280.0, 36.5)), Some(37));
        let dock = parse(serde_json::json!({"name": "d", "level": "aboveWindows", "edge": "bottom", "align": "center", "offset": 8, "reserves": true}));
        assert_eq!(dock.reserved((400.0, 60.0)), Some(68));
        let side = parse(serde_json::json!({"name": "s", "level": "aboveWindows", "edge": "right", "reserves": true}));
        assert_eq!(side.reserved((48.0, 800.0)), Some(48));
        let free = parse(serde_json::json!({"name": "d", "level": "aboveWindows", "edge": "bottom"}));
        assert_eq!(free.reserved((400.0, 60.0)), None);
        let fill = parse(serde_json::json!({"name": "b", "level": "background", "reserves": true}));
        assert_eq!(fill.reserved((1280.0, 800.0)), None);
    }

    #[test]
    fn namespace_is_the_app_id_and_the_name() {
        let s = parse(serde_json::json!({"name": "dock", "level": "aboveWindows"}));
        assert_eq!(s.namespace(Some("io.rouge.Dock")), "io.rouge.Dock.dock");
        assert_eq!(s.namespace(None), "dock");
        assert_eq!(s.namespace(Some("")), "dock");
    }
}
