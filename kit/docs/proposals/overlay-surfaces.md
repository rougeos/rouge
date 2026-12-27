# Overlays in a surface of their own (T535)

**State: built**, behind a switch (T535; `KIT_OVERLAY_SURFACES=1`). How it works now is in
[overlays.md](../overlays.md).

Kept for its reasons. What is the owner's to decide is listed at the end
(section 14).

The owner, 2026-12-22: "I don't think it should be a requirement that menus are drawn within
window's edge. That's not how macOS works."

Marks for macOS: **(D)** Apple's public documentation; **(R)** recalled from use, to observe in
the macOS test VM before copying (section 10). The renderer is read at our pin (`cb0f6aa1`).

## 1. In short

- Every overlay placed against an anchor or a point opens in a surface of its own wherever the
  platform gives one: menu, submenu, select list, context menu, popover, tooltip. Always, not
  only when the window lacks the room. A dialog's scrim stays in the window.
- Nothing changes in what a developer writes. The `overlay` prop keeps its fields; the backend
  decides from them. The components keep their props and their callers' code.
- It is built on what the renderer already has at our pin: its popup host (`PopupHost`), an
  `xdg_popup` with a grab on our desktop, a non-activating child `NSPanel` on macOS. Each popup
  is a small runtime of its own; the backend feeds it from the window's tree.
- Six renderer patches (section 12); P0 for the CPU painter, and two before anything lands: a popup's handlers reaching the
  window's state (P1), popups seen by screen readers (P2).
- Blur behind a popup is the compositor's (T530): told to ours (section 8), and the material's
  opaque form where no one draws it.

## 2. Which overlays leave the window

| Kind | macOS | Here |
| --- | --- | --- |
| Menu, submenu, menu bar menu | its own window, kept on the screen's visible area (D: `NSMenu`) | own surface |
| Select (pop-up button) list | a menu: own window, chosen item over the button (D) | own surface |
| Context menu | own window, at the pointer (D) | own surface |
| Popover | own window with an arrow, can leave its window (D: `NSPopover`) | own surface |
| Tooltip (help tag) | own window (R) | own surface, passive |
| Dialog, sheet, alert | attached to its window, inside it (D: sheets) | in the window, as today |

**Always, not only when room runs out.** One that is sometimes inside and sometimes not would
look and behave differently (blur, shadow, grab, keys) by where its trigger sits: two paths to
keep right, the rarer one breaking unseen. macOS uses a window for every menu (D).

It stays in the window where no surface can be had: a platform the popup host does not serve,
a window drawn on the CPU (the host needs a GPU device), a canvas preview (`<Preview>` draws
overlays in place), and an anchored modal overlay with `outside: false` (a grab cannot refuse an
outside press; no component asks for one today).

## 3. The core's primitive

No new field. The rule, in the backend: an `overlay` with `anchor` or `at` goes to a surface of
its own; one with neither (laid out by its style) stays in the window's overlay layer. Each
field keeps its meaning:

- `anchor`, `at`: the anchor's rect, or the point, in the parent surface's points. `side`,
  `align`, `gap`: the anchor's edge, the way it grows, the offset. Flipping and shifting are
  against the screen's usable area instead of the window (section 5).
- `margin`: for the in-window path. On a screen the popup may reach the usable area's edge; a
  distance kept there would be the compositor's (macOS's, to observe). `fit`: the platform may
  shorten it to the room on its side; a long menu then scrolls inside, "not built yet" either way.
- `modal`: a grab; the keyboard goes to the popup, what is below takes no input. `outside`: a
  press anywhere outside, another app's window or our own, sends `dismiss`.
- `restore`: on close, the backend gives focus back to the anchor in the window. `passive`: no
  grab, and the pointer passes through (an empty input region).

Two additions, for both paths:

- `native.rect` of a node in a popup answers in window points, as now; it may lie outside the
  window (negative, or past its size). Pointer events from a popup come in window points too.
- A `placed` event, `{"t": "placed", "id", "side", "x", "y", "w", "h"}`: where the overlay ended,
  sent when that differs from what was asked (flipped, shifted, shortened). For a popover's arrow
  or an open animation's origin. Today nothing reports an in-window flip either.

## 4. How the backend carries it

The overlay's node stays where it is in the window's tree, for React, events, state and its
owner. The backend builds its element as it does today and hands it to a popup of the window;
the window's overlay layer lays it out but does not draw it.

- **Size.** The renderer's popup opens at a size fixed in advance. The window's layout pass
  gives it: the overlay is laid out in the layer as today, read after the pass, and the popup
  opened at that size. That costs one frame; P3 removes it.
- **Handlers.** The elements built for the window bind their handlers to the window's state
  (`Host`). A popup's runtime has its own state, so those handlers would not find theirs. P1
  lets a popup's handlers and builders reach the window's state, so one builder serves both.
- **Coordinates.** The backend knows each popup's rect relative to the window (the renderer
  reports it at every configure), and adds it to what the popup reports.
- **Focus effects** from the app (a field focused in a popover) go to the runtime that shows the
  node. **Updates:** a batch that changes a node in a popup rebuilds that popup's element.

**The alternative not proposed:** one runtime drawing into several surfaces, a portal whose
layer is a surface of its own. It is cleaner (one focus, one accessibility tree, one layout pass,
window points everywhere for free), but it is a deep patch on the runtime's painting,
hit-testing and presentation, which upstream reworked this month, and it would be carried across
every port (D215). It stays the fallback if the costs of this model are too high.

## 5. Placement

What we ask of the compositor, through the positioner (xdg-shell's rules):

- The anchor rect, the anchor edge and the gravity from `side` and `align`, the offset from `gap`.
- Constraint adjustments: flip on the side's axis, slide on the other; resize on the side's axis
  with `fit`. The select asks slide only, never flip, as AppKit moves a pop-up menu onto the
  screen (D). That also ends the in-window flaw noted in `overlays.md` (the over placement
  flipping at the window's end edge).
- Reactive, and `xdg_popup.reposition` when the anchor moves (a scroll or a resize under an open
  menu). Our compositor answers both.

What we ask of our compositor that it does not do yet: constrain against the usable area (the
output less the space shell pieces reserve, the menu bar), not the whole output
(`unconstrain_popup` in `src/state.rs` uses the output's rect). macOS keeps menus off its menu
bar (D: `visibleFrame` excludes it), and the renderer clamps its panels to that frame already.

What comes back: the configure's rect, relative to the parent. The side it ended on, a shift and
a shortening are read from it and sent as `placed`. Nothing else is needed from the compositor.

## 6. Focus, keys and dismissal

- **Keys.** On our desktop the grab gives the keyboard to the popup. On macOS the window stays
  key (its title bar stays active, as with a menu (R)) and the renderer routes its keys to the
  popup. Arrow keys, Return, Escape and type-ahead (`keys: ["*"]`) reach the menu's own handlers,
  which are unchanged.
- **Keys while a menu is opening** (T1606). Until the window has heard that it gave up the keyboard (not
  the popup that it has it, which can be read first), the window takes
  the keys and hands those the menu claims to it, in order. It swallows the rest, the window's
  main-modifier shortcuts included, as with the menu open, when the popup has the keyboard (that
  second half is read from the code, not checked). The window takes
  none for a popover, which claims no keys: what is typed while it opens goes to what has the
  window's focus, as before T1606, usually the button that opened it.
  Measured by a trial of many openings, not by a check: the key is read late in a few of a hundred
  openings. The trial cannot see a lost Down or letter when the menu's earlier pick is already the
  one that key would choose.
- **Escape.** Handled by the content as today (`modal` sends `dismiss`); the popup host's own
  Escape is turned off, so an overlay still never closes itself.
- **A press outside.** On another app's window, the compositor ends the grab (`popup_done`); the
  backend sends `dismiss` and the press is not delivered. On our own window, the compositor
  delivers the press to the window, where the backend's catcher over the window sends `dismiss`
  as the button goes down and passes nothing on, as `modal` does today. The popup host's own
  outside click is off for it (T1553): it would close the popup as the press arrives, ahead of the
  presses held for the app's answer, and the press would then reach what was under the menu. So a
  press is judged in its turn, as inside the window: after Escape or a chosen row it lands where it
  would there. An app that is stuck keeps its menu until it answers, or until a press on another
  app's window. A submenu keeps the host's outside click, and so does a popup off Wayland. On macOS
  the renderer watches presses (whether it swallows them is to check).
- **The grab's rule.** Our compositor gives a grab only for the client's own recent press or key.
  Every opener in our components is a press or a key (the context menu's release counts). A menu
  opened from code with no recent input gets no grab and stays in the window; a popover opened so
  opens without a grab, and the backend closes it on a press in the window.
- **While a modal popup is open** the window's content is inert, so nothing lights under the
  pointer between the menu and its trigger, as with a menu on macOS (R). In-window overlays stay
  live (the menu bar's titles, section 7).
- **The window loses focus, or another window is pressed:** dismissed. **The window closes with a
  menu open:** the popups go first; `dismiss` goes to a tree that may be gone, which ignores it.
- **The held press (T137).** The trigger keeps the press and hands the menu its moves and release
  in window points. Under a grab the pointer's moves go to whichever of our surfaces is under it,
  so the backend joins them: the popup's moves and its release are delivered as the trigger's
  track, in window points. The components' code does not change.

## 7. Submenus and the safe triangle

- A submenu is a popup of its menu's popup, anchored to its item's line in that popup's points,
  flipping to the start side when the end has no room, sliding up and down.
- It takes no grab: the keys stay with the top menu, which keeps the focus and hands them to the
  submenu, as today (`keysTo`). A non-grabbing child of a grabbing popup is allowed by xdg-shell.
- The safe triangle works unchanged, from `native.rect` and pointer moves in window points across
  both surfaces. Where the submenu lies 4 pt over the menu (`gap: -4`), the pointer belongs to the
  submenu, the surface on top, as now.
- The menu bar's live titles (an overlay inside the menu's overlay, anchored to a title) are
  anchored to a node outside the popup: they stay in the window, over the titles, and keep
  hearing the pointer while the menu is open.

## 8. The look

- **Shadow.** The surface is larger than the menu by 24 pt a side (`shadow-menu` reaches about
  16 pt below), transparent, our shadow drawn in it. Its window geometry is the menu's rect, so
  placement ignores the margin (the renderer does both). macOS's own shadow is off, so both
  systems look the same. On Wayland the margin takes no input: the surface's input region is the
  menu's rect. What lies under the margin hears the pointer, and a press there is one outside. The
  margin took input until T879, and hid a menu bar's next title from the pointer.
- **Corners.** The menu draws its own radius (12) in its transparent surface. Under the desktop's
  rounded screen corners a popup is cut like its window (the compositor's known limit).
- **The material (D226).** In the window, a menu blurs what its window drew under it. In its own
  surface its buffer has nothing under it: only the compositor can blur what is behind it.
- **On our compositor (T530, T1529)** the menu is told to it through `rouge_material_v1`: one
  rounded rect per popup, in surface points, inset by the shadow margin, with the menu's radius.
  It is told before the popup's first commit, so the first frame has its blur, and again from the
  layout of each new size. Our object is destroyed before we close a popup; what was told is
  double-buffered, so the picture the compositor fades out keeps its blur. The compositor draws
  its one fixed material, and the tint stays the menu's pixels.
- **The opaque form** everywhere else: blur turned off, another compositor, a layer surface's
  popup (a menu bar's: our compositor does not draw it), macOS. The answer can change while a
  menu is open, and the menu is painted again. When blur is turned off under an open menu, the
  compositor stops drawing it a frame or a few before the app has painted the opaque form.
- **macOS.** Blur behind a panel needs the system's own material view under our drawing, whose
  look is Apple's, not D226's numbers exactly. Until decided, the opaque form there too.

## 9. Opening and closing

- No entrance motion by default, as today (D62). The renderer maps a popup only once a drawn
  buffer is committed, so it never shows empty or unplaced (D70 holds, one round trip later).
- **A popup closes at once** (kit coordinator, 2026-12-23, T760), though a menu drawn in the window
  fades as it leaves ([overlays.md](../overlays.md), "Leaving"). An earlier version of this section
  had the backend keep the surface until the fade ended. That would swallow the next press and the
  next keys: the popup holds the pointer and the keyboard until it is destroyed.
- The fade is the compositor's to draw, from the popup's last picture once the popup is gone. That is
  a task of its own; whether the switch's default waits for it is open.
- Where an overlay asks for an entrance, it plays inside the popup's runtime. An open animation's
  origin comes from `placed`. A chosen macOS menu item blinks (R): not proposed.

## 10. macOS

What the renderer gives today: a borderless, non-activating `NSPanel`, attached with
`addChildWindow` (so it moves with its window), drawing with the window's Metal device; flipped
and clamped to the visible frame of the screen it is on; key events routed without making the
panel key; outside presses, the window's deactivation and close watched.

To check, maybe patch: the panel's level (AppKit's menus sit above other apps' floating windows
(R)); an input method in a popover's field, the panel never being key; VoiceOver (P2).

Observed in the macOS test VM (macOS 27, 2026-12-22), with a probe of our own on AppKit's public
interface and real mouse and key events, a 360 by 240 window near the screen's middle:

- Every menu leaves its window when the screen has the room. A pull-down at the bottom right
  ends 125 pt below the window. A pop-up button puts its chosen row over the button and also
  ends below. A context menu 20 pt from the right edge has its top left at the pointer, past the
  window's right and bottom edges.
- The menu's window is at the pop-up menu level (101), with a shadow, not opaque, never key; its
  parent stays key while it is open.
- A press on the window's own button while a menu is open closes the menu and presses nothing.
  A press on another app's button closes the menu and does press that button. A press on the
  desktop closes it.
- While a menu is open the window's tracking areas get no enter or exit: nothing in the window
  lights under the pointer.
- Down lights the first row; Down, Down, Return picks the second.
- Escape, or a press outside, closes it about 210 ms after the release (a fade). A row chosen
  with Return closes about 370 ms after (the row blinks, then the fade). Our menus drawn in the
  window fade for 0.2 s since T760, with no blink.

## 11. The menu bar (T430)

The same: a menu dropped below a title, a grab, the keys, submenus and the safe triangle. What
differs:

- The parent is a layer surface (`zwlr_layer_surface_v1.get_popup`), and the bar's tree runs in
  the renderer's shell overlay (`shell.rs`), not a window. The popup host binds to a window only:
  P5. Section 17 is the plan for it (T879).
- The bar never has the keyboard. A menu opened from it by a press gets a grab (the client has
  the pointer); one opened by a key (a system shortcut) has no serial of its own and needs
  another route, later.
- Its menus open below the bar, inside the usable area, above the desktop's corners (the
  compositor already orders the bar's popups so).

## 12. Renderer changes (proposed patches)

Written under `kit/patches/rune/proposed/` once ruled on, each with its reason and its check.

- **P1, popup-parent-state** (needed): `PopupHost` steps a popup's runtime with the window's state
  as a second state slot (the runtime's `States::two`), when the window polls it. A handler bound
  to `Host` then runs in a popup. Check: a menu row pressed in a popup emits its press.
- **P2, popup-a11y** (needed): a popup's nodes are seen by AT-SPI and VoiceOver, as a window of
  the app holding a menu. The popup host has no accessibility at all at our pin. Check: the
  `assistive` part reads a menu opened in its own surface.
- **P3, popup-size-from-content** (needed before the default): open at the content's laid-out
  size, within a maximum. Saves the frame of section 4; its design and numbers are in section 13.
- **P4, popup-surface-handle**: the popup's `wl_surface`, for the material request, set before its
  first commit. T530 proposes the same for a toplevel.
- **P5, popup-of-layer** (for T430): a popup whose parent is a layer surface of the shell overlay.

- **P0, popup-cpu-frames** (added after reading the checks): the popup host refuses to open on
  Wayland without a GPU device (`open_for_window`), and the behavior checks run on the CPU
  painter (`kitapp.py`'s default, `RUNE_CPU_FIRST=only`), so every popup there would fall back in
  the window. P0 paints a popup's scene on the CPU into `wl_shm` buffers, as windows already do
  (`cpu_frames/wayland.rs`). Placement against our compositor's usable area is checked in the
  desktop workflow (the behavior checks run under sway).

## 13. Cost

Measured by the spike (`kit/packages/components/test/overlay_surfaces.py`): one menu at the bottom
right of a 360 by 240 pt window, under our compositor headless, on the GPU painter, which is
lavapipe on the remote build machine. 20 opens a path, medians. Lavapipe's numbers bound nothing
on a real GPU: only the difference between the paths is read, and the default's bound is taken
on the laptop's GPU.

- **Press to first frame:** 23.1 ms in the window, 52.7 ms in a popup: +29.6 ms, 1.8 frames at
  60 Hz (runs of the same day: +36.0 and +39.5 ms).
- **Memory:** a warm app's resident memory, menu open against closed: +0.1 MB in the window,
  +0.9 MB in a popup (its runtime and buffers), all given back when it closes.

### Where the time goes, and P3

From the view that asks for the menu (the press to the view is 18.8 ms in the window, 21.7 ms
on the popup path; those 2.9 ms are not explained yet):

| Step | ms from the view |
| --- | --- |
| The window's frame, with the menu laid out invisibly in it | 1.6 |
| The menu's size read: its layout handler runs at the window's next frame | 20.4 |
| Its anchor read, the popup asked for (its role made, a commit with no buffer) | 20.7 |
| The configure's round trip, the popup runtime's first layout and paint, a new swapchain, the commit | 30.5 |

In the window the same view reaches its first frame in 3.3 ms.

- **The 18.8 ms wait is one window frame.** The size of the measured copy reaches the backend
  only when its layout handler runs, at the frame after the one that laid it out, and the
  compositor paces that frame (60 Hz here). P3 removes it.
- **The first frame is already sent with the configure's ack.** The popup host acks the
  configure, sets its geometry and scale, and commits its first buffer in one commit
  (`present.rs`). No frame is lost there; what remains of those 10 ms is the round trip and a
  new runtime's first frame on lavapipe.

**P3, popup-size-from-content.** `PopupHost::open` takes the content with a maximum size instead
of a size. Before it sends `get_popup`, the host lays the content out in the popup's own runtime
(a layout with no paint), and takes the root's size for the positioner.

- The window then keeps no copy of the menu: its size and its content come from one layout, in
  the popup's runtime.
- The backend opens the popup in the view that asks for it. The anchor comes from the window's
  last layout (the trigger was laid out before the press).
- A later change of size (rows added) is a `reposition`, as today.
- Check: the spike's steps line, the "sized" step gone and "opened" within 1 ms of the view.

**What remains after P3,** from the view: about 0.3 ms to ask, then the round trip and the first
frame, about 10 ms on lavapipe. That is about 7 ms more than the window's 3.3 ms, plus the
unexplained 2.9 ms before the view: under a frame at 60 Hz on lavapipe. Next is P0, the CPU
painter, then the same steps on a real GPU.

- **Not kept:** a surface kept for the next menu would save the swapchain's creation, but its
  role object is made again each time anyway. It is measured only if P3 leaves more than a frame.

## 14. Open, for the coordinator and the owner

1. Always in its own surface, or only when the window lacks the room (section 2). Proposed:
   always. The owner's.
2. Settled by T1529: our compositor blurs behind a menu in its own surface (section 8).
3. The satellite model (section 4) against one runtime drawing into several surfaces. The
   coordinator's.
4. Patches P1 to P5, and whether screen readers (P2) gate the first landing. The coordinator's.
5. Blur behind a popup on macOS: the system's material view, or the opaque form. The owner's.
6. The canvas entry (deliverable C): its triggers at the focused canvas window's own edges, so
   that what a menu leaves is a real window, on both systems.

## 15. Checks to add when it is built

A part `overlay-surfaces` on our desktop (its time in `kit/docs/ci.md`), the same scenes on
macOS in the VM: a menu, a select, a context menu and a tooltip at the window's right and bottom
edges, past the edge and `placed`; the keys; each dismissal, the window closed included; a
submenu past the edge with its safe triangle; the held press released on an item in the popup.

## 16. What the default waits for

The backend's `overlay-surfaces` feature is built into the native module by default (not yet
into the image's, whose element names its own features); the popup path runs only with
`KIT_OVERLAY_SURFACES=1`. It becomes the default only once all of these hold (the coordinator,
2026-12-22 and 2026-12-23):

- **Screen readers (P2):** done on Linux (section 18), which is what the default there waits for. On
  macOS a popup menu's items are in the inspect tree and are read by no screen reader yet.
- **The material behind a popup.** Done on our desktop (T1529, section 8). On macOS the material
  stays opaque until the owner rules (section 14, item 5).
- **The safe triangle across surfaces:** done, with a check that moves through it and one that
  leaves it (`os.<path>.triangle`, `triangle-out`).
- **The cost:** one frame at 60 Hz at most over the in-window menu, from the press to the first
  frame, on the laptop's GPU (measured at its trial). On the CPU painter it is about 8 ms, all
  after the view (the surface's creation, its configure and its first paint); the figures are in
  [../overlays.md](../overlays.md).
- **The compositor's popup keyboard (T583):** done. On main since ef3e554d, the press that closes
  a menu reaches no window and the keyboard goes back to the menu's own (D63); the check's lines
  (`os.surface.focus-away-consumed`, `focus-away-second`, `reactivated`) pass, and no
  right-click needs a second press.

## 17. A menu out of a shell surface (T879)

The coordinator, 2026-12-23: everything of the bar stands on this (the system menu, the apps'
menus, the Control Center, T868's sign), so it comes before screen readers (P2). A developer writes
`Menu` in a `<ShellSurface>` as in a window.

**Always in a surface of its own.** In a shell surface a menu has no other place: the bar's is 126
points tall. So there the popup path is on whatever `KIT_OVERLAY_SURFACES` says. Accepted for the
first version: a screen reader does not read such a menu yet, and its material is opaque, since our
compositor draws no blur behind a layer surface's popup.

**The compositor.** Its rules allow such a popup:

- A popup's grab is accepted from a layer surface, for a press the client itself received (its last
  16 inputs are remembered) while it has the pointer. The bar need not have the keyboard.
- Such a popup is kept within the whole output, not the usable area.
- No headless step opened a popup from a layer surface. `bar_menus` does: opened by a press, the
  keyboard in the menu, then each way it can end, the keyboard back where it was.
- What it had to learn: a bar never takes the keyboard, so when its menu ends the keyboard goes to
  the active window, never to the menu's root, and to nobody when no window is active. A bar's press
  still opens its next title's menu, though the keyboard went to the window between the two. A layer
  surface that goes takes its open menu's grab with it.

**The renderer (P5, `popup-of-layer`).** A layer surface and the popups share one connection, so a
popup needs only another kind of parent. From its window a popup host takes four things, and an
overlay on a layer surface has each:

| | From a window | From a layer surface |
| --- | --- | --- |
| Parent object | its `xdg_surface`, given to `get_popup` | none given to `get_popup`; then the layer surface's own `get_popup`, before the first commit |
| The press for the grab | the record of presses, by the window's surface | the same record, by the layer surface: it holds the presses of every surface of the app |
| Geometry | the window's geometry | the surface's size, from 0, 0 |
| Scale and wake | the window's handle | the overlay's handle |

- `PopupHost::bind_overlay` beside `bind_window`; the rest of the host does not change.
- The popups go before their parent, as the protocol asks: just before the renderer destroys a
  layer surface, for whatever reason (hidden, closed, made again), it ends the popups that hang from
  it, topmost first, and tells their host.

**Our backend.** `popups.rs` binds to the window when it is made; for a shell app it binds once to the
overlay the tree lives in, which finds its layer surface anew each time it is shown. `enabled()` is
true for a shell app. The rest works on the tree and stays.

**Along the bar with a menu open.** The pointer's moves over the bar still reach it, being the same
app's surface, but only where no menu lies over it. A menu opens 2 points under its title and its
surface reaches 24 further on each side, over the titles beside it, so that margin takes no input
(section 8; the renderer's `popup-shadow-takes-no-input`).

- The next menu opens after the first is destroyed, with the first press's serial.
- A menu bar hears the pointer over its other titles through live areas laid over them, which it
  puts inside the open menu's overlay (`menuBar.tsx`). In a popup they had no title to stand on, so a
  popup path had no such moves, in a window either. They stay in the window now, above the layer that
  catches a press outside the menu.
- The keyboard goes to the window and back between two menus, in one turn of the compositor. The
  window's look does not change.

**Opened by a key** (not in the first version). The bar reads the system's keys from the
compositor's feed, so it has no input of its own to show for a grab. The way: the compositor accepts
a popup's grab without one from a piece whose file says `keys = system`, for a short time after a
key it told that piece of, once for each key. The right stays in the piece's file, as the keys
themselves do; no other app gains anything. It needs a word in the popup's request that says which
key it answers, so it is designed with the shortcut that first needs it.

**Checks,** each seen to fail without the change: the compositor's step above; and on our
compositor, a test app with a bar: opens by a press, leaves the bar's surface, arrows and Enter,
Escape, the keyboard back to the window that had it, a press on another window and on the desktop, a
submenu, from one title to the next, and the bar hidden with its menu open.

## 18. Screen readers (T535, P2): the design

Accepted by the coordinator on 2026-12-23. Steps 1 and 2 are built and checked on Linux (hosted job
gh-51408385395). Step 3, macOS, is a proposed patch for the renderer, heard with VoiceOver on the macOS
test VM. What it says of the renderer was read in its code, at the version that holds
`popup-of-layer`.

**What is missing.** A popup has a runtime of its own, and with it a tree of its nodes. Nothing hands
that tree to the system: the popup host has no accessibility at all. Our own inspect tree asks the
renderer for windows and shell surfaces, and knows no popups either.

**Linux.** The renderer already serves a surface without a window: a layer surface has an
accessibility adapter made without one, as every shell surface of ours does. A popup gets the same:

- One adapter for each popup, kept beside its content and made with it. It goes with the popup, before
  the popup's surface does.
- It is served where the popup's frame is stepped, and once more when it asks for a wake. Its
  deadline for a late update joins the popup host's own.
- What a screen reader asks for (press this row, focus that one) runs on the popup's runtime with the
  window's state lent to it (P1), so a row pressed that way does what a click does.
- A popup that closes while a reader's press is on its way answers that it is gone. The press is not
  run, on it or on anything else.
- One gap is accepted (the coordinator, 2026-12-23). The bus answers a press when it arrives, not when
  the app has run it. A press that arrives just before the popup closes may so be answered as done
  and not be run. To close the gap, every answer would have to wait for the app.
- It is told that it has the focus while the popup has the keyboard. Without that a reader hears no
  move from row to row.
- When no reader is there it costs a check a frame, as a window's does.

**The highlighted row.** A menu's rows take no focus: the column that holds them has the keys. Until
this work a menu told no reader which row was highlighted, in an ordinary window either. The column
now names that row as its active one (`aria-activedescendant`), and the reader is told that it has the
focus.

**A submenu's highlighted row.** Its keys come through the first menu, whose list keeps the focus,
however the submenu was opened. So while the keys act on the submenu, its row says itself that it has
the reader's focus (`readerFocus`).

- In a window that is all: one tree has one such element.
- In a popup the submenu is a tree of its own on the bus, and its surface never has the keyboard. The
  renderer tells the reader that the focus is in the popup with that row, not in the one whose surface
  gets the keys (`popup-submenu-focus.patch`; both ways checked in hosted job gh-51413308570).

**macOS.** The adapter there is made from a window of the windowing library, and a popup's panel is
the renderer's own, with a view of its own. So the adapter needs a second way to be made, from a
view. (The renderer's lowest layer makes it from a view already; only the layer above asks for a
window.)

Two things were tried on the macOS test VM (macOS 27.0.1, 2026-12-23), with a panel of the same
settings as the renderer's and three rows that exist for accessibility only. What VoiceOver says was
read from its caption:

- **The panel is read, though it is never the key window.** Another process finds it among the app's
  windows with the menu in it, and VoiceOver speaks as it opens.
- **The focus inside it is announced only if the app itself answers with it.** VoiceOver asks the app
  which element has the focus, and the app answers for its key window.

| What the app does as the arrows move | What VoiceOver says |
| --- | --- |
| Tells that the focus moved to the row, as the adapter does now | "Trigger, button": the window's focus, never the row |
| The same, and answers with the row when asked for the app's focus | "Alpha", "Bravo", "Charlie"; "Trigger, button" once closed |
| Both, and tells that a menu opened and closed | "menu (3 items)", "Alpha", "Bravo", "Closing menu", "Trigger, button" |

So the menu need not be announced from the window. Step 3 is the third row.

Two more trials the same day, with the same panel, said how:

- **The window's own view can answer for the app.** AppKit takes the app's focus from the view of its
  key window. When that view answers with the panel's row, VoiceOver says each row. Nothing is to be
  set on the application.
- **The panel has to say nothing of itself.** It stays an element, with an unknown role:

| What the panel says it is | What VoiceOver adds |
| --- | --- |
| Nothing changed | "system dialog", as it opens |
| Its subrole unknown | "has new, window", and "Alpha, window" on the first row |
| A group | "Alpha, Edge, menu, 3 items group" on the first row |
| A menu | "Alpha, menu, 1 item" on the first row |
| Not an element at all | the rows are not said at all (tried twice) |
| Its role unknown, no subrole | nothing |

The renderer's patch for it is `popup-accessibility-macos.patch`, on top of
`popup-submenu-focus.patch`:

- The adapter is made for the popup's view too, and that view answers for its children, its focus and
  what is at a point, as a window's does.
- While clients follow a popup, the view of the window it opened from answers with the popup's focus.
  Which popup that is stays the rule Linux has, the submenu's row included.
- The outermost popup gives the focus back to its window as it closes.

**Heard with our own menus** (the same day, a build with both patches on the test VM). VoiceOver
follows the arrows row by row, into a submenu and back out of it, and through a select's list.
Closing names the button once.

**Its own press, Control-Option-Space, did nothing on a row.** Two causes, each tried with and
without:

- The patch first told that a menu opened (`AXMenuOpened`), for the number of items it makes
  VoiceOver say. VoiceOver then sends its press to no row. The patch no longer tells it.
- Our menu list had a group between the menu and its rows: the menu was the surface, and the column
  in it took the keys. No press reaches a row through that group, inside a window either. The
  surface now takes the keys itself, and the column is only layout, which readers do not see.

With both, our own menus are heard right in panels: the menu's name and the number of its items, each
row, the submenu with its own number, and the press chooses the row it is on.

**A select's list is told as a menu on macOS** (T1058). Its rows are menu items there, and the chosen
one has the check. The Mac's own pop-up button is told the same way. On Linux it stays a list box with
its options.

Told as a list, it goes wrong on a Mac either way:

- With a group between the list and its rows, VoiceOver presses the list's selected row. Its press
  chose the value that was chosen as the list opened, not the row just said: 9 of 9 times in a panel,
  4 of 7 inside a window. It was so before this work.
- With the rows directly in the list, VoiceOver selects each row the arrows come to. The renderer
  answers that with a click, and the first arrow chose a value and closed the list.

As a menu, the press chose the row just said 10 of 10 times, seven in a panel and three inside a window.
The arrows only moved, and each opening said the chosen row.

The rule is `Tree::mac_role` in the core: a list box that is an overlay. A list of the page's own is an
outline there, for another reason (T1121; [lists.md](../lists.md), "A row's place, for assistive
technology"). The inspect tree says what a reader is told, so on a Mac it has `menu` and `menuitem` for
a select's list that we draw.

**The inspect tree.** Tests and tools read one tree a window. A popup's nodes go in it once, under the
element they opened from, in the window's points: the popup's place against its root window, less the
shadow margin. The renderer knows both. For a shell surface it is the same against the surface.

**In order:**

1. The renderer's patch for Linux, `popup-a11y`: the adapter, its focus and its wake.
2. The inspect tree, with the acts (press, focus) on a popup's node.
3. macOS, as the trials say.

**Checks,** each to be seen to fail without the change:

- A client of the accessibility bus finds the open menu, its items with their names and roles, and the
  one that has the focus as the arrows move; it presses one, and the app hears it.
- The menu is gone from the bus when it closes, and when its window or its bar goes with it open.
- The same from a menu of the bar, whose surface never has the keyboard.
- The inspect tree holds each item once, at the place where the pointer finds it.
- A press sent to a menu that closes first is answered as gone, and the app hears nothing.
- With no reader there, an open does no more work than before: trees built and updates sent are
  counted, and both are none. Time on a shared runner says nothing here.

**The switch.** It may become the default on Linux before macOS reads menus (the coordinator,
2026-12-23). The blur and the laptop's frame time (above) still hold it.
