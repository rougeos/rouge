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

/// The largest thickness a surface may declare, in points: more than any display is across.
pub const MAX_THICKNESS: f32 = 10_000.0;

/// The most drawn areas a surface declares; more is the whole surface (our compositor's
/// `rouge_shell_piece_v1` takes at most 4).
pub const DRAWN_AREAS_MAX: usize = 4;

/// The largest coordinate told to the compositor, in points: a width or height past the
/// surface's edge means to that edge, and the compositor takes nothing beyond this.
const DRAWN_SANE: f32 = 65_536.0;

/// A part of a shell surface it draws into, in points from its top-left corner.
#[derive(Deserialize, Clone, Copy, Debug, PartialEq)]
pub struct DrawnArea {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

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
    /// Presses and hovering stop at the elements marked as taking the pointer
    /// (`Props::takes_pointer`), each its box; elsewhere they go through to what is under it
    /// (T555: a bar whose surface is taller than the bar, for what grows out of it).
    Regions,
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
    /// Windows are kept out of the space it covers along its edge: its thickness plus its offset.
    #[serde(default)]
    pub reserves: bool,
    /// Its size across its edge, in points (a bar's height, a side panel's width), fixed: content
    /// that needs more is clipped. Required with `reserves`, so that the space is reserved at
    /// the surface's first commit, before anything is drawn (T390). None: its content's size.
    #[serde(default)]
    pub thickness: Option<f32>,
    /// With `reserves`: the part of the thickness windows are kept out of, from the edge, when
    /// it is less than the whole (a bar 28 points tall in a surface taller than it, T555). None:
    /// the whole thickness. More than the thickness, or not more than 0, is a problem.
    #[serde(default, rename = "reservedThickness")]
    pub reserved_thickness: Option<f32>,
    #[serde(default)]
    pub keyboard: Keyboard,
    #[serde(default)]
    pub pointer: Pointer,
    /// The display it is on; none: the main display.
    #[serde(default)]
    pub display: Option<String>,
    /// The parts of the surface it draws into (T573): on our compositor nothing outside them is
    /// drawn. None: the whole surface.
    #[serde(default, rename = "drawnAreas")]
    pub drawn_areas: Option<Vec<DrawnArea>>,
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

    /// Its declared size across its edge, when it has an edge and a usable thickness.
    pub fn across(&self) -> Option<f32> {
        self.edge?;
        self.thickness.filter(|t| t.is_finite() && *t > 0.0 && *t <= MAX_THICKNESS)
    }

    /// The points windows are kept out of along its edge: its thickness plus its offset, whole
    /// points rounded up so that a window never overlaps a fraction of it. Known from its props
    /// alone, so it is sent with the surface's first commit. None when it reserves nothing (or
    /// has no usable thickness, which [`Self::problem`] says).
    pub fn reserved(&self) -> Option<u32> {
        self.edge.filter(|_| self.reserves)?;
        let across = self.across()?;
        let kept = match self.reserved_thickness {
            None => across,
            Some(r) if r.is_finite() && r > 0.0 && r <= across => r,
            Some(_) => return None,
        };
        let total = kept + self.offset.max(0.0);
        total.is_finite().then(|| total.ceil() as u32)
    }

    /// Why the surface cannot be shown as declared, in one sentence, or None. A surface that
    /// reserves space along an edge declares its thickness: without it the space would be known
    /// only once its content is laid out and drawn, and the session's first windows would be
    /// placed before it (T390).
    pub fn problem(&self) -> Option<String> {
        let name = &self.name;
        match self.thickness {
            Some(t) if self.edge.is_some() && self.across().is_none() => {
                Some(format!("shell surface `{name}`: thickness {t} is not a size of more than 0 and at most {MAX_THICKNESS} points; it is not shown"))
            }
            None if self.reserves && self.edge.is_some() => Some(format!(
                "shell surface `{name}` reserves space along its edge, so it declares its thickness (its size across the edge, in points); it is not shown"
            )),
            _ => match (self.reserved_thickness, self.across()) {
                (Some(r), Some(t)) if self.reserves && !(r.is_finite() && r > 0.0 && r <= t) => Some(format!(
                    "shell surface `{name}`: reservedThickness {r} is not more than 0 and at most its thickness of {t} points; it is not shown"
                )),
                _ => None,
            },
        }
    }

    /// The drawn areas as the compositor takes them: whole points, each edge outward (a piece's
    /// own edge is never cut), x, y, width and height, within ±65536. None: the whole surface,
    /// when none is declared, more than [`DRAWN_AREAS_MAX`], or none left once an area with a
    /// number that is not finite, or with no width or height, is left out (the safe side: a
    /// surface drawn whole costs more, one drawn not at all is a wrong picture).
    pub fn drawn_rects(&self) -> Option<Vec<[i32; 4]>> {
        let areas = self.drawn_areas.as_ref().filter(|a| a.len() <= DRAWN_AREAS_MAX)?;
        let c = |v: f32| v.clamp(-DRAWN_SANE, DRAWN_SANE);
        let rects: Vec<[i32; 4]> = areas
            .iter()
            .filter(|a| [a.x, a.y, a.width, a.height].iter().all(|v| v.is_finite()) && a.width > 0.0 && a.height > 0.0)
            .filter_map(|a| {
                let (x0, y0) = (c(a.x).floor(), c(a.y).floor());
                let (x1, y1) = (c(a.x + a.width).ceil(), c(a.y + a.height).ceil());
                (x1 > x0 && y1 > y0).then(|| [x0 as i32, y0 as i32, (x1 - x0) as i32, (y1 - y0) as i32])
            })
            .collect();
        (!rects.is_empty()).then_some(rects)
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
    fn reserved_space_is_the_declared_thickness_and_the_offset() {
        let bar = parse(serde_json::json!({"name": "b", "level": "aboveWindows", "edge": "top", "reserves": true, "thickness": 28}));
        assert_eq!((bar.thickness, bar.reserved()), (Some(28.0), Some(28)));
        let half = parse(serde_json::json!({"name": "b", "level": "aboveWindows", "edge": "top", "reserves": true, "thickness": 36.5}));
        assert_eq!(half.reserved(), Some(37));
        let dock = parse(serde_json::json!({"name": "d", "level": "aboveWindows", "edge": "bottom", "align": "center", "offset": 8, "reserves": true, "thickness": 60}));
        assert_eq!(dock.reserved(), Some(68));
        let side = parse(serde_json::json!({"name": "s", "level": "aboveWindows", "edge": "right", "reserves": true, "thickness": 48}));
        assert_eq!(side.reserved(), Some(48));
        let free = parse(serde_json::json!({"name": "d", "level": "aboveWindows", "edge": "bottom", "thickness": 60}));
        assert_eq!(free.reserved(), None);
        let fill = parse(serde_json::json!({"name": "b", "level": "background", "reserves": true}));
        assert_eq!(fill.reserved(), None);
        assert_eq!(fill.problem(), None);
    }

    #[test]
    fn a_surface_that_reserves_space_declares_its_thickness() {
        let undeclared = parse(serde_json::json!({"name": "dev-strip", "level": "aboveWindows", "edge": "bottom", "reserves": true}));
        let p = undeclared.problem().expect("a reserving surface with no thickness is a problem");
        assert!(p.contains("dev-strip") && p.contains("thickness"), "{p}");
        assert_eq!(undeclared.reserved(), None);
        for bad in [0.0, -4.0, 10_001.0] {
            let s = parse(serde_json::json!({"name": "b", "level": "aboveWindows", "edge": "top", "reserves": true, "thickness": bad}));
            assert!(s.problem().is_some_and(|p| p.contains("thickness")), "thickness {bad}");
            assert_eq!(s.reserved(), None, "thickness {bad}");
        }
        // Declared without reserving: a fixed size across the edge, no problem.
        let sized = parse(serde_json::json!({"name": "b", "level": "aboveWindows", "edge": "top", "thickness": 30}));
        assert_eq!((sized.problem(), sized.across()), (None, Some(30.0)));
        // Without an edge there is nothing to be thick across.
        let fill = parse(serde_json::json!({"name": "b", "level": "background", "thickness": 30}));
        assert_eq!(fill.across(), None);
    }

    #[test]
    fn the_reserved_part_of_the_thickness_is_kept_from_windows() {
        // T555: a bar 28 points tall in a surface 160 points tall.
        let bar = parse(serde_json::json!({"name": "menu-bar", "level": "aboveWindows", "edge": "top", "reserves": true, "thickness": 160, "reservedThickness": 28}));
        assert_eq!((bar.across(), bar.reserved(), bar.problem()), (Some(160.0), Some(28), None));
        let offset = parse(serde_json::json!({"name": "d", "level": "aboveWindows", "edge": "bottom", "offset": 8, "reserves": true, "thickness": 100, "reservedThickness": 60.5}));
        assert_eq!(offset.reserved(), Some(69));
        let whole = parse(serde_json::json!({"name": "b", "level": "aboveWindows", "edge": "top", "reserves": true, "thickness": 28, "reservedThickness": 28}));
        assert_eq!((whole.reserved(), whole.problem()), (Some(28), None));
        for bad in [0.0, -1.0, 161.0] {
            let s = parse(serde_json::json!({"name": "menu-bar", "level": "aboveWindows", "edge": "top", "reserves": true, "thickness": 160, "reservedThickness": bad}));
            assert_eq!(s.reserved(), None, "reservedThickness {bad}");
            assert!(s.problem().is_some_and(|p| p.contains("reservedThickness") && p.contains("menu-bar")), "reservedThickness {bad}");
        }
        // Without reserving it changes nothing.
        let free = parse(serde_json::json!({"name": "b", "level": "aboveWindows", "edge": "top", "thickness": 160, "reservedThickness": 28}));
        assert_eq!((free.reserved(), free.problem()), (None, None));
    }

    #[test]
    fn the_pointer_can_be_taken_by_regions() {
        let s = parse(serde_json::json!({"name": "menu-bar", "level": "aboveWindows", "pointer": "regions"}));
        assert_eq!(s.pointer, Pointer::Regions);
    }

    #[test]
    fn namespace_is_the_app_id_and_the_name() {
        let s = parse(serde_json::json!({"name": "dock", "level": "aboveWindows"}));
        assert_eq!(s.namespace(Some("io.rouge.Dock")), "io.rouge.Dock.dock");
        assert_eq!(s.namespace(None), "dock");
        assert_eq!(s.namespace(Some("")), "dock");
    }

    #[test]
    fn drawn_areas_as_the_compositor_takes_them() {
        let none = parse(serde_json::json!({"name": "b", "level": "aboveWindows"}));
        assert_eq!(none.drawn_rects(), None);
        let bar = parse(serde_json::json!({"name": "b", "level": "aboveWindows", "drawnAreas": [
            {"x": 0, "y": 0, "width": 1e9, "height": 28}, {"x": 843.5, "y": 28, "width": 232.25, "height": 52.5}]}));
        assert_eq!(bar.drawn_rects(), Some(vec![[0, 0, 65536, 28], [843, 28, 233, 53]]));
        let one = serde_json::json!({"x": 0, "y": 0, "width": 1, "height": 1});
        let five = parse(serde_json::json!({"name": "b", "level": "aboveWindows", "drawnAreas": vec![one; 5]}));
        assert_eq!(five.drawn_rects(), None);
        // Nothing left: the whole surface, never nothing.
        let empty = parse(serde_json::json!({"name": "b", "level": "aboveWindows", "drawnAreas": [{"x": 0, "y": 0, "width": 0, "height": 5}]}));
        assert_eq!(empty.drawn_rects(), None);
        let none_given = parse(serde_json::json!({"name": "b", "level": "aboveWindows", "drawnAreas": []}));
        assert_eq!(none_given.drawn_rects(), None);
    }
}
