# Where a window resizes, from the outline a person sees

Research and a proposal for task T448, second round. The first round (on `main` since
b77a9d70) made the resize areas follow the rounded outline, but kept them all outside it.

The owner tried it on the laptop (display scale 1.75), 2026-12-22:

"Rounded corner resizing is still not good. The cursor changes way outside the window, and it's
hard to find the right place. Look at best practices for this, and what macOS had to change for
this when they release 26."

This document covers four things:

- what macOS changed and what it does now, from public sources and measured in the macOS test VM (sections 2 and 3);
- what other systems do (section 4);
- why the rule on `main` feels wrong, with numbers (section 5);
- a proposal with values, pictures and a command to tune them on a running session (sections 6 to 8).

Section 1 holds the pick. Written 2026-12-22.

**Status: accepted, 2026-12-22.** The coordinator chose the pick as the defaults, with no question put to the owner first: the owner asked for best practice and for what macOS changed, and `set_grips` lets them move every value on the laptop, `inside` 0 included. Built on the same branch (`src/grips.rs`). `"show": true` (section 8) comes as a second change, after the first is on the laptop.

Sources are marked:

- **(P)** primary: the vendor's documentation, release notes or source code;
- **(S)** secondary: a write-up by someone who measured or read the source;
- **(M)** measured by us on macOS 27.0.1 in the test VM, from outside only (the pointer's shape and what a drag does). No private headers, tables or disassembly were used.

## 1. In short

- **macOS had the same fault, and fixed it the same way the owner asks for.**
  - macOS 26 kept square corner targets under its larger corners, about 75% of them outside the window (S).
  - 26.3 shipped a fix, then reverted it. 26.4 fixed it for good: "Window resize pointer does not follow the window's corner shape" (P).
  - Today (27.0.1, M) the band straddles the visible edge: about 3.5 pt outside and 3 pt inside.
  - At each corner, one diagonal area reaches 16 pt along each edge and about 7 pt into the window past the curve. 43% of it lies inside the window, and a press there resizes: the app does not get it.
- **Every other system keeps its band within a few points of the visible edge** (6 to 12 px).
  - Only the title bar's top strip, and ChromeOS's 1 px, lie inside the window.
  - None reaches as far out at a corner as our rule on `main` does.
- **Our rule on `main` puts the whole grip outside what the eye sees.**
  - Along an edge it runs 0 to 8 pt outside the edge: 0 to 14 px at 1.75. That is the "way outside".
  - At a corner it reaches 18 pt (31 px) from the curve on the diagonal and 30.5 pt (53 px) along each edge. All of it lies over the window's shadow, which has no line to aim at.
  - A hand aims at the line it sees, and half of its misses land inside the window, where nothing is a grip. That is "hard to find".
- **Pick:**
  - **The band:** measured from the visible outline, 4 pt outside and 3 pt inside it along every edge.
  - **The corners:** at each one, the diagonal is the whole corner square, as far along each edge as the curve runs (22.5 pt at radius 18): from 6 pt inside the curve, through the notch, to 4 pt past it.
  - **Values:** `out` 4, `inside` 3, `corner_inside` 6, `corner_reach` the curve's span (at least 12).
  - **On the laptop:** the band is 12.25 px wide at 1.75, half each side of the line. The corner area is about 23 px deep on the diagonal, from 10.5 px inside the curve to the notch's tip.
  - **Presses:** a press in the band resizes, even inside the window. The app under it gets no press and loses the pointer, as on macOS.
  - **Our own controls:** clear of it by measure: the window's lights by at least 6 pt, the toolbar's end control by 1.3 pt (section 6.4).
- **Tuning:** every value can be changed on a running session with a new control command, `set_grips`, and read back with `grips` (section 8). The owner settles the feel on the laptop, and the defaults are set from that.

## 2. What macOS changed in 26

- **macOS 26 (Tahoe) gave windows much larger corners, and left the resize targets as they were.**
  - Norbert Heger measured the corner target as a 19 × 19 pt square, about 7 pt outside and 12 pt inside the window's rectangle.
  - With a square corner, 62% of that square would lie inside the window. Under Tahoe's corner, more than 75% lies outside it, in the notch and beyond (S, [Heger][heger]).
  - Gruber summed it up as windows that "aren't really rounded" for the pointer (S, [Daring Fireball][df]).
- **26.3's release candidate** said "Window resize areas now follow corner radius instead of using square regions". A measurement of that build found the edge handles narrowed from 7 to 6 pt (from 3 to 2 inside, 4 outside) (S, [engineered.at][eng]).
  - The change was taken out of 26.3's final release (S, same source; [ifun.de][ifun]).
- **26.4** lists under AppKit, resolved: "Fixed: Window resize pointer does not follow the window's corner shape. (149726089)" (P, [macOS 26.4 release notes][rn264]).
  - Reports after it found the corner area closer to the curve. Some places that used to resize no longer do, and a resize pointer shows well inside a blank corner (S, [ifun.de][ifun], [anderegg.ca][and]).
  - Apple has published no values.

## 3. What macOS 27 does, measured

The test VM runs macOS 27.0.1 (26A434), at display scale 1. The probe is a small AppKit app that opens a standard window (titled, closable, miniaturizable, resizable; 400 × 300 content):

- either plain, or with a unified toolbar and a full-size content view;
- floating, active and key.

The probe moves the pointer with synthetic events to each point near a corner and along an edge:

- every 1 pt for the pointer's shape;
- every 2 pt for a drag (press, move 6 pt, release), noting whether the frame changed, which edges moved, or whether the window's content got the press;
- every 0.5 pt across an edge.

The probe, its results and a picture of each window are kept in the test VM; they are not in this repository.

**The corner's curve** was read from a picture of the window (`screencapture -l`, without its shadow). It is a continuous curve, not a circle:

- its profile fits a quarter superellipse of exponent 2^1.5 spanning 22 pt;
- that is our own `sd_continuous` at r = 17.6, against our 18;
- the plain window and the toolbar window have the same corner.

Distances below are from that curve, or from the window's edge where it is straight.

**Along an edge** (right and bottom; plain and toolbar alike):

| | outside the edge | inside the edge |
| --- | --- | --- |
| pointer shape | 3 pt (bottom: 2.5) | 3 pt (bottom: 3.5) |
| a drag resizes | 3.5 pt | 3 pt |
| a press goes to the app | | past 3 pt |

**Around a corner** (bottom-right, plain window).

Key: `\` is the diagonal pointer, `|` and `-` an edge's, `.` none. Columns run in from the right edge (positive is inside the window). Rows run in from the bottom edge (negative is below the window).

```
          in from the right edge: 20 at the left, 0 under the edge, -5 at the right
          20        10        0    -5
          |         |         |    |
     20   .................||||||...
     17   .................||||||...
     16   ..............\\\\\\\\\...
     13   ............\\\\\\\\\\\...
     10   ..........\\\\\\\\\\\\\...
      7   ......\\\\\\\\\\\\\\\\\...
      4   ....\\\\\\\\\\\\\\\\\\\...
      3   ----\\\\\\\\\\\\\\\\\\\...
      0   ----\\\\\\\\\\\\\\\\\\\...
     -1   ----\\\\\\\\\\\\\\\\\\....
     -2   ..........................
     ^ in from the bottom edge
```

- **Size:** the diagonal area runs from 2 to 3 pt outside the rectangle to 16 pt in along each edge, and the drag agrees with the pointer's shape.
- **Its inner side** is cut on a slant, at about i + j = 21, which is about 7 pt inside the curve on the diagonal. So it is the old square, with the part deep inside the window taken off.
- **Inside the window:** 43% of it, measured on a model of it (`resize-grips-picture.py`). A press there resizes.
- **The other corners:** the top-left measures the same for the pointer. The probe's drag map there is spoiled after a resize moved the window, so that half of the top-left is not used.
- **Where it ends:** the diagonal stops at 16 pt along each edge, before the curve ends (22 pt).

What macOS does with a press in the band inside the window: the window server takes it, and the app gets nothing (M: the content's press count does not move). This is the same answer as Windows, KDE and GTK give (section 4).

## 4. Other systems

Values are in logical pixels at scale 1 (points). (I) marks an inference from the source, not a stated value.

| System | Outside the visible edge | Inside it | Corner area | Corner radius |
| --- | --- | --- | --- | --- |
| macOS 27 (M) | 3–3.5 | 3 | 19 pt square, from 3 out to 16 in along each edge, cut at 7 inside the curve | ≈ 18 (continuous) |
| Windows 11 | 7 (left, right, bottom), measured by developers (S, [JDK-8372415][jdk]) | 0, except the title bar's top strip (S, [handmade][hm]) | an L along each edge of one caption button's width, square (Wine's `DefWindowProc` (S, [Wine][wine]); Windows itself (I)) | 8 ([Geometry][geom], P) |
| GTK 4 / libadwaita, client side | 12 (`RESIZE_HANDLE_SIZE`) | 0, but the gaps outside the curve | max(24, radius) along each edge (`RESIZE_HANDLE_CORNER_SIZE`), an L about 36 from the outer corner (I) (P, [gtkwindow.c][gtk]) | 15 ([libadwaita][adw], P) |
| mutter, server side | `draggable-border-width` 10 (P, [schema][mutter]) | 0 | | |
| KDE Plasma, Breeze | about 10, the title font's "M" (I) (P, [breeze][breeze], [kdecoration][kdec]) | the title bar's top 4 | rectangular, 2 × that along each edge, about 20 (I) | 5 |
| ChromeOS | 6 | 1 | the last 16 of each edge (P, [chromeos_ui_constants.h][cros]) | 12 |

- **The band stays close.** Every system keeps it within 6 to 12 points of the visible edge.
- **Inside the window** is rare: macOS's 3 pt, ChromeOS's 1, and the title bar's top strip.
- **Corners** are squares or L shapes that reach 16 to 36 along each edge. Only macOS (since 26.4) and GTK (in the gaps outside its curve) take the rounding into account.
- **Who gets a press in the band:** the resize, never the app, on every system. Windows' hit test returns a frame part and the press becomes the system's (P, [Custom frame][cf]). KDE's decoration and mutter's frames belong to the compositor. GTK's shadow is the app's own surface, but the toolkit takes the press for itself.
- **Guidance:** no published study gives a band width. Fitts's law holds for resizing (S, [Appert et al.][fitts]).
  - Ubuntu's long bug on 1 px borders records that a 5 px band was easy with a touchpad and 1 px nearly impossible (S, [LP #160311][lp]).
  - WCAG 2.2 asks for targets of at least 24 × 24 CSS px (P, [2.5.8][wcag]).
  - Our corner area at 1.75 is 39 × 39 px (22.5 pt); along an edge, 12.25 px wide.

## 5. The rule on `main` against the owner's two complaints

What `main` does (b77a9d70, with T450's radius of 18):

- A point is a grip if it is outside the visible outline and less than 8 pt (`EDGE_BAND`) outside the window's rectangle.
- In a server frame's bar, the top 4 pt are a grip too.
- Within max(1.25 r, 8) + 8 = 30.5 pt of a corner along either edge, a grip is the diagonal.
- Nothing inside the outline is a grip (`INSIDE` 0).

On the laptop, at scale 1.75:

| | `main` | macOS 27 | the proposal |
| --- | --- | --- | --- |
| an edge's band, outside / inside the visible edge | 8 pt = 14 px / 0 | 3.5 pt = 6 px / 3 pt = 5 px | 4 pt = 7 px / 3 pt = 5.25 px |
| the corner's farthest point from the curve | 18.2 pt = 32 px | about 9 pt = 16 px | 6.9 pt = 12 px (the notch's tip) |
| the diagonal along each edge, from the rectangle's corner | 30.5 pt = 53 px | 16 pt = 28 px | 22.5 pt = 39 px |
| the corner area's share inside the window | 0% | 43% | 53% |

The 18.2 pt for `main`: the curve crosses the diagonal 4.89 pt in from the rectangle's corner (1.25 × 18 × (1 − 2^(−1/2^1.5))), and the grip's outer corner is 8 pt beyond the rectangle on both axes. So it lies (8 + 4.89) × √2 = 18.2 pt from the curve, 32 px at 1.75.

**"The cursor changes way outside the window."**

- Along an edge, the pointer turns to a resize 14 px out, and at a corner up to 32 px out, diagonally.
- That is two to three times macOS's distance, and all of it is over the shadow (the active window's is `0 24px 80px`, frames.rs). The shadow is darkest there and has no edge, so the eye reads the pointer as changing over the desktop.

**"Hard to find the right place."** The coordinator's three guesses, checked:

1. **The grip is all outside what the eye sees: true, and the main cause.**
   - A person aims at the line they see, the window's edge or its curve, and lands on both sides of it.
   - With the band only outside, every landing on the inside is a press to the app (or a move, on the bar), and the pointer shows the app's shape there.
   - Every other system puts the line inside its band, or at its inner side with something just inside it (section 4).
2. **The shadow gives no edge to aim at: true.**
   - The band's outer side is 14 px out, inside a gradient. Nothing marks where it ends, so a person learns it only by moving the pointer until it changes.
3. **The corner's diagonal is a thin crescent far from the curve: half true.**
   - On `main` the diagonal area is not thin: it fills the notch and 8 pt beyond, an L of 30.5 pt along each side.
   - But all of it is outside the curve, so the part of the corner a person sees (the curve and just inside it) holds none of it.
   - Its centre of mass is about 13 pt outside the curve, 23 px at 1.75. Aiming at the visible corner lands on the window, not in the grip.

## 6. The proposal

### 6.1 The rule

One pure function, as now (`grips::grip`), from the window's rectangle, its corner radius, its bar, whether it may be resized, and the point. d is the signed distance from the point to the visible outline (`sd_continuous`, the curve the shader cuts the window with; positive outside).

- **Along every edge** (the bar's top included), a point with −`inside` ≤ d ≤ `out` is a grip for that edge.
- **In each corner's square:** the square runs `corner_reach` along each edge from the rectangle's corner, and outward to the band's end. A point there is the diagonal if:
  - −`corner_inside` ≤ d ≤ `out`, or
  - it lies in the notch (inside the rectangle and outside the curve).
  
  So the notch's tip, the rectangle's corner, is always a grip. A corner pushed into the screen's corner can still be taken there.
- **`corner_reach`** defaults to the curve's span, 1.25 r, at least 12 pt, and at most a third of the side (but never less than the span, as now).
- **No grips** on a maximized or fullscreen window, as now. Its bar is its bar.
- **A small window** whose curve becomes a pill keeps the same rule: d follows the pill.

### 6.2 The values

| Value | Proposed | `main` | macOS 27 | Why |
| --- | --- | --- | --- | --- |
| `out` | 4 pt | 8 (from the rectangle) | 3.5 | macOS's, rounded up for a trackpad at 1.75: 7 px. Half of `main`'s. |
| `inside` | 3 pt | 0 (bar's top: 4) | 3 | macOS's. Puts the visible edge inside the band, with 5.25 px of grip on the window's side at 1.75. |
| `corner_inside` | 6 pt | 0 | about 7 | Just short of macOS's, so that our toolbar's end control stays clear (6.4). |
| `corner_reach` | 1.25 r, at least 12 (22.5 at r 18) | 30.5 | 16 | The whole curve is diagonal: wherever the edge is bent, the pointer is the diagonal. macOS stops before the curve's end. Ours stops at it, as the eye does. |

- **The band** is 7 pt wide along an edge (12.25 px at 1.75), against macOS's 6.5 and `main`'s 8.
- **On the diagonal,** the corner area runs from 6 pt inside the curve to the notch's tip, 6.9 pt outside it: 13 pt, about 23 px at 1.75. Section 1 has the pick in short.

### 6.3 The pictures

`resize-grips-picture.py` (beside this document; standard Python only) draws a server-framed window with the frame's geometry, pixel by pixel at a display scale:

- radius 18 on our curve, the bar of 28, the three buttons;
- an illustrative shadow;
- over it, the regions of the three rules: `main` on the left, the proposal in the middle, macOS 27 as measured on the right. Blue is an edge, orange the diagonal, and the buttons come first, as `window_hit` takes them.

Run from the repository's root, it writes four pictures under `build/t448-grips/`:

- `window-1x.png` and `window-1.75x.png`, the whole window;
- `corners-1x.png` and `corners-1.75x.png`, its top-left and bottom-right corners magnified so each device pixel shows.

The pictures are not tracked: run the script to see them.

What they show:

- On `main` the orange L sits outside the window and the blue band runs 8 pt off it, over the shadow.
- In the proposal, the band straddles the edge. Each corner is an orange arc hugging the curve, half inside the window.
- macOS's area is close to the proposal's, square where ours follows the curve.

### 6.4 Presses inside the window

- **A press in the band resizes, even inside the window.**
  - The app under it gets no press.
  - While the pointer is in the band, the compositor shows the resize pointer and the app loses the pointer (a leave event), so its hover state clears, as over any frame part.
  - This is macOS's answer (M) and every other system's (section 4).
- **Against the owner's condition from the first round** ("keep inside-the-outline grabbing at zero unless you can show it does not steal presses from an app's own controls near a corner"):
  - **A shaped window's lights** (`windowFrame.tsx`) are centred 18 to 22 pt in from both edges (bar heights 36, 40, 44, and 38 without a toolbar), radius 6. Their nearest point lies 12.1 to 16 pt inside the curve, against `corner_inside` 6: at least 6 pt clear.
  - **A toolbar's end control** sits 8 pt from the window's end edge and from its top (`TOOLBAR_INSET`), with its own continuous corner (radius 7, 9 or 10). Its nearest point lies 7.3 to 7.9 pt inside the window's curve, against 6: 1.3 pt clear. That is why `corner_inside` is 6 and not macOS's 7. At 8 it would overlap the control by up to 0.7 pt.
  - **Along an edge,** our controls keep 8 pt from the window's sides (toolbars, popovers, the unified layout's card). `inside` 3 takes none of them.
  - **A server frame's buttons** start 8 pt from the side and 7 from the top. The corner area reaches them, but `window_hit` checks buttons before grips, so the buttons keep their presses. The picture shows the result.
- **What it does take:**
  - The outer 3 pt of any content that runs to the window's edge: a scroll bar along the right edge in a divided layout, the last 3 pt of a list row, a web page's or a terminal's edge column. macOS takes the same 3 pt.
  - Another toolkit's app (GTK, Qt, a browser) draws its own controls without knowing our band. A control within 3 pt of its edge, or within 6 pt of the curve at a corner, loses those points to the resize.

### 6.5 What it costs

- A press 3 pt inside a window's edge no longer reaches the app (6 pt at a corner). That is the cost macOS accepted, and the reason the first round kept it at zero.
- The band's outside shrinks from 8 to 4 pt. A person who learned `main`'s far band will find less of it there.
- The diagonal's L along each edge shrinks from 30.5 to 22.5 pt. Past the curve's end, a press at the side resizes one edge only.

## 7. What it changes for T451 (a dragged edge resists where it lines up)

- **The resistance applies to the window's edge, not to the pointer.**
  - The resize grab already works from the window's starting rectangle plus the pointer's travel (`grabs.rs`, `ResizeGrab`). The offset between the pointer and the edge at the press is kept, whichever side of the edge the press was.
  - A press 3 pt inside or 4 pt outside the edge resists at the same place. Nothing in T451's rule changes.
- **A window held flush against the screen's edge, or against another window, can now be resized from that edge.**
  - On `main`, a window whose edge lies on the screen's edge has its whole band off the screen: only the corners' notches can be taken there.
  - With `inside` 3, that edge keeps 3 pt of grip inside the window. T451 makes windows sit flush with edges more often, so the two go together.
- **Two windows that touch:** the front window's band covers 4 pt of the one behind (not 8), and its own 3 pt inside. The seam has 7 pt of grip for the front window, and none for the back one's edge under it (as now).
- **A corner held at a corner of the screen** is taken at the notch's tip, which stays a grip.

## 8. Tuning on a running session: `set_grips`

Beside `set_scrolling` and `set_alignment` on the control socket (`control.rs`):

```
{"cmd":"grips"}
  -> {"ok":true,"grips":{"out":4,"inside":3,"corner_inside":6,"corner_reach":"curve",
                         "corner_min":12,"defaults":{…the same fields…}}}
{"cmd":"set_grips","out":4,"inside":3,"corner_inside":6,"corner_reach":"curve","corner_min":12}
  -> any of them set now, the others kept; the reply is the new "grips"
{"cmd":"set_grips","default":true}
  -> the defaults
```

| Field | Meaning | Default | Range |
| --- | --- | --- | --- |
| `out` | points outside the visible outline that a band reaches, on every edge and around the curve | 4 | 0 to 16 |
| `inside` | points inside the visible outline that an edge's band reaches (the bar's top too) | 3 | 0 to 12 |
| `corner_inside` | points inside the curve that a corner's diagonal reaches | 6 | 0 to 24 |
| `corner_reach` | along each edge from the rectangle's corner, where the diagonal ends: a number of points, or `"curve"` for the curve's span (1.25 r) | `"curve"` | 0 to 64 |
| `corner_min` | with `"curve"`, the least reach, for a window with a small radius | 12 | 0 to 64 |

- **When a change applies:** at once, to every window, at the next pointer motion. It holds until the session ends and is not saved. The defaults in `grips.rs` are then set from what the owner settles on.
- **Same function for cursor and press:** the cursor and the press still come from the one function, so the pointer's shape shows each value as it changes.
- **Checks:** a value out of range is refused, with the range in the error.
- **An optional extra** (not needed for tuning; for the coordinator to decide): a `"show": true` field that tints the regions over every window until turned off, as the pictures do.
  - This would let the owner see what each value moves without hunting with the pointer.
  - It is a drawing in the compositor's overlay layer, more work than the rest. It can come later.

## 9. Stage 2, if accepted

- **Unit tests, seen to fail first on today's rule:**
  - the band from 3 inside to 4 outside the straight edge, and nothing beyond;
  - along the curve, 6 inside to 4 outside on its normal;
  - the notch's tip;
  - the corner square ending at the curve's span;
  - the shaped window's light and the toolbar's end control clear;
  - a maximized window, a small (pill) window, a corner on the screen's corner;
  - each `set_grips` value moving the right line.
- **The headless check `corner_grips`** is updated:
  - a press 2 pt inside the right edge resizes it, and 4 pt inside reaches the client;
  - a press 5 pt inside the curve on the diagonal resizes diagonally;
  - a press 6 pt outside the straight edge reaches nothing (today it resizes).
  - The cursor checks follow the same points, at 1x, 2x and 1.75x.
- **`set_grips` and `grips`:** checked through the control socket, a value moved and the press moving with it.
- **Docs:** the README's "Where a window resizes", `docs/window-frames.md` and `grips.rs`'s header say the new rule and its values.

## Sources

[heger]: https://noheger.at/blog/2026/01/11/the-struggle-of-resizing-windows-on-macos-tahoe/
[df]: https://daringfireball.net/2026/01/resizing_windows_macos_26
[eng]: https://engineered.at/articles/resizing-windows-on-macos-tahoe-the-saga-continues
[ifun]: https://www.ifun.de/macos-26-4-apple-passt-fenster-skalierung-an-neue-rundungen-an-276872/
[and]: https://anderegg.ca/2026/03/30/two-more-liquid-glass-fixes-in-macos-264
[rn264]: https://developer.apple.com/documentation/macos-release-notes/macos-26_4-release-notes
[jdk]: https://bugs.openjdk.org/browse/JDK-8372415
[hm]: https://handmade.network/forums/articles/t/9073/p/30563
[wine]: https://gitlab.winehq.org/wine/wine/-/raw/master/dlls/win32u/defwnd.c
[geom]: https://learn.microsoft.com/en-us/windows/apps/design/signature-experiences/geometry
[cf]: https://learn.microsoft.com/windows/win32/dwm/customframe
[gtk]: https://gitlab.gnome.org/GNOME/gtk/-/raw/main/gtk/gtkwindow.c
[adw]: https://gitlab.gnome.org/GNOME/libadwaita/-/raw/main/src/stylesheet/_common.scss
[mutter]: https://gitlab.gnome.org/GNOME/mutter/-/raw/main/data/org.gnome.mutter.gschema.xml.in
[breeze]: https://invent.kde.org/plasma/breeze/-/raw/master/kdecoration/breezedecoration.cpp
[kdec]: https://invent.kde.org/plasma/kdecoration/-/raw/master/src/decorationsettings.cpp
[cros]: https://chromium.googlesource.com/chromium/src/+/main/chromeos/ui/base/chromeos_ui_constants.h
[fitts]: https://typeset.io/pdf/improving-the-acquisition-of-small-targets-3xw5eq4qxd.pdf
[lp]: https://bugs.launchpad.net/bugs/160311
[wcag]: https://www.w3.org/WAI/WCAG22/Understanding/target-size-minimum.html

- Heger, "The struggle of resizing windows on macOS Tahoe" (2026-01-11): [heger]
- Gruber, "Resizing windows on macOS 26": [df]
- engineered.at, "Resizing windows on macOS Tahoe: the saga continues": [eng]
- ifun.de, on 26.4: [ifun]
- anderegg.ca, on 26.4: [and]
- Apple, macOS 26.4 release notes, AppKit: [rn264]
- Windows: [jdk], [hm], [wine], [geom], [cf]
- GNOME: [gtk], [adw], [mutter]
- KDE: [breeze], [kdec]
- ChromeOS: [cros]
- Usability: [fitts], [lp], [wcag]
