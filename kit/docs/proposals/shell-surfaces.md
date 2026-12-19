# Surfaces that are not windows, and an app's id (T242)

A proposal for the coordinator, written 2026-12-19 before any code. It covers what a developer
writes for the desktop's own pieces (the background, a bar, a dock, an overlay, a panel that takes
the keyboard), the model under it, how sizes are decided, what happens where there is no such
surface, how an app declares its id, what our renderer has and lacks, and how it is checked in
CI. Nothing here is built. The open questions are at the end.

The standing rule holds throughout: nothing in what a developer writes, in `crates/core` or in the
inspect interface names the renderer or a windowing protocol. The words below are ours: a
**surface** is a piece of the screen an app draws that is not a window; its **level** says what it
sits above and below; its **edge** says what it is attached to.

## 1. What a developer writes

An app declares once, at start, that it has no window (section 5 has where). Its tree then holds
`Surface` elements at the top: each one mounted is a surface on the screen, unmounted it is gone,
and its props can change while it is shown. A `Surface` is not the existing `surface` element (a
rectangle another process draws into, for the web view); the element kind on the wire is
`shell_surface`, and developers reach it as `Surface` from `@rouge-kit/react`.

```ts
interface SurfaceProps {
  /** What the surface is, for the compositor's rules, the inspect interface and the tests:
   *  "background", "menu-bar". Unique in the app. */
  readonly name: string;
  /** What it sits between, from the bottom: the background (under everything), below the windows,
   *  above the windows (under a full-screen one), or above everything. */
  readonly level: "background" | "belowWindows" | "aboveWindows" | "aboveAll";
  /** The edge it is attached to. Absent: it fills the display. */
  readonly edge?: "top" | "bottom" | "left" | "right";
  /** Along its edge: the whole length (the default), or its own length at the start, the
   *  middle or the end. */
  readonly align?: "stretch" | "start" | "center" | "end";
  /** Points between it and its edge (default 0). */
  readonly offset?: number;
  /** Windows are kept out of the space it covers along its edge (default false). */
  readonly isSpaceReserved?: boolean;
  /** When it has the keyboard: never (the default), when pressed, or the whole time it is
   *  shown (other apps get none meanwhile). */
  readonly keyboard?: "never" | "onPress" | "whileShown";
  /** Whether presses stop at it ("all", the default) or pass through to what is under it. */
  readonly pointer?: "all" | "none";
  /** The display it is on (an id from `useDisplays()`). Absent: the main display. */
  readonly display?: DisplayId;
  /** The surface was closed by the system (its display went, or the compositor closed it). */
  readonly onClose?: (reason: SurfaceCloseReason) => void;
  readonly children: ReactNode;
}
```

What is not a prop: its size. The axis along a stretched edge (and both axes of a surface with no
edge) is the display's; the other is its content's height or width, laid out as any element is
(section 3).

The five pieces, each written to `component-style.md`:

```tsx
// The desktop's background: fills the display, under every window, never takes the keyboard.

//
// Style.
//

const Picture = tiwi.view`
  grow
  bg-[#3b4252]
`;

//
// Component.
//

export const Background: FC = () => (
  <Surface name="background" level="background">
    <Picture />
  </Surface>
);
```

```tsx
// A bar along the top: the display's width, its own height, windows kept below it.
export const TopBar: FC = () => (
  <Surface name="menu-bar" level="aboveWindows" edge="top" isSpaceReserved>
    <BarLayout>…</BarLayout>
  </Surface>
);

// const BarLayout = tiwi(Row)`
//   h-7
//   items-center
//   px-2
// `;
```

```tsx
// A dock at the bottom: its own width, centered, 8 points above the edge. With
// isSpaceReserved it keeps windows above it (its height plus its offset); without, windows may
// go under it.
export const Dock: FC<DockProps> = props => {
  const { isSpaceReserved } = props;

  return (
    <Surface name="dock" level="aboveWindows" edge="bottom" align="center" offset={8} isSpaceReserved={isSpaceReserved}>
      <DockBox>…</DockBox>
    </Surface>
  );
};
```

```tsx
// An overlay centered near the top that takes no input at all: presses go to what is under it.
export const VolumeOverlay: FC<VolumeOverlayProps> = props => {
  const { level } = props;

  return (
    <Surface name="system-overlay" level="aboveAll" edge="top" align="center" offset={48} pointer="none">
      <Pill>…</Pill>
    </Surface>
  );
};
```

```tsx
// The launcher's panel: shown while open, and while shown it has the keyboard; closing it
// (unmounting, or `keyboard` back to "never") gives the keyboard back to the window that had it.
export const Launcher: FC<LauncherProps> = props => {
  const { isOpen, onClose } = props;

  return isOpen ? (
    <Surface name="launcher" level="aboveAll" keyboard="whileShown" onClose={onClose}>
      <Panel>…</Panel>
    </Surface>
  ) : undefined;
};
```

The app's entry is today's: `render(<Shell />)`, where the root holds only `Surface`s.

The Rust side, as the framework's Rust interface is written in the canvas's proposed examples
(`apps/canvas/examples/rust-proposed`; builder methods, required values in `new`, predicates as
`is_*`, the same names in snake case). The Rust runner itself does not exist yet (`crates/kit` is
a README), so this is the shape it would take, not code that compiles:

```rust
use kit::prelude::*;
use kit::surface::{Edge, Level, Keyboard, Pointer, Align, Surface};

pub fn top_bar() -> Element {
    Surface::new("menu-bar", Level::AboveWindows)
        .edge(Edge::Top)
        .is_space_reserved(true)
        .child(BarLayout::new().child(/* … */))
        .into()
}

pub fn system_overlay() -> Element {
    Surface::new("system-overlay", Level::AboveAll)
        .edge(Edge::Top)
        .align(Align::Center)
        .offset(48.0)
        .pointer(Pointer::None)
        .child(Pill::new())
        .into()
}

pub fn launcher(is_open: bool) -> Element {
    is_open
        .then(|| Surface::new("launcher", Level::AboveAll).keyboard(Keyboard::WhileShown).child(Panel::new()))
        .into()
}

fn main() {
    kit::run(shell); // the declaration of section 5 says: no window
}
```

In the core and the protocol: one element kind, `shell_surface`, with props `name`, `level`,
`edge`, `align`, `offset`, `reserves` (bool), `keyboard`, `pointer`, `display`, and an event
`surface_closed` with a reason. Valid only as a child of the root in an app with no window
(section 2); elsewhere the core refuses it with an error, as it refuses other misplaced
elements. The inspect interface gains a `surfaces` request (each surface's name, level, edge,
size in points, display, whether it has the keyboard); its nodes are in the one tree as today.

## 2. The model

Three were weighed:

- **A prop on the window.** Rejected. The window is opened before the app's script runs, from
  start-up options, because some platforms choose a window's frame only when they create it
  (`protocol.md`, "The window's title bar"). A surface's level, edge and keyboard change while it
  is shown (the launcher), and one app may need more than one (one background per display).
- **A separate entry point**, one surface per process declared at start like the window.
  Simple, but it fixes the props at start and forbids the one-per-display background.
- **An element at the top of the tree of an app that has no window** (recommended). The renderer
  makes these surfaces at run time and changes them in place, so mounting is opening, unmounting
  is closing, and a prop change is a live change. It is the same model as the rest of the
  framework: what is shown is a function of state.

**One app may hold several surfaces; the shell's convention is one piece per process.** What a
crash takes down is the process: every surface of that app goes at once, and the compositor's
restart policy (T241: per process, a few times a minute at most) brings them back together. So
pieces that must not fail together are separate apps: the background, the menu bar, the dock,
notifications and the launcher are five processes, and a fault in the dock does not take the
menu bar with it. Pieces that only make sense together live in one: one background surface per
display; a notification banner and the notification centre, if they share their list.

Two consequences for the compositor's side, for T241:

- A bar that reserves space and dies gives the space back, and windows move; when it is started
  again they move back. The compositor may hold a dead shell process's reserved space until it is
  back or its restart limit is reached, so that windows do not jump twice. Proposed, not mine to
  decide.
- An app that cannot have surfaces at all exits with status 69 (section 4). The compositor should
  not restart a process that exits 69: it will fail the same way.

An app that has a window and also wants a surface (an ordinary app's floating panel) is not
offered: on our desktop such an app would not get the protocol anyway (only the shell's processes
do), and the model stays simpler. Open question 2.

## 3. Sizes

- **The compositor decides the stretched axes**: a surface with no edge is the display's size; a
  surface with `align="stretch"` is as long as its edge (the display's width for a top or bottom
  bar). It learns the size when the compositor first configures it, and again on any change.
- **The app decides the others**, by layout: the bar's height is its content's (its `h-7`), the
  dock's width and height are its box's. The backend lays the surface's subtree out with the
  stretched axes fixed and the others free, and asks for that size; a change in the content's size
  is a new request in the same frame as the change.
- **Reserved space** is the surface's size across its edge plus its offset, computed by the
  backend from that same layout and kept in step with it; the developer never writes a number for
  it.
- **Into layout:** the surface is the root of its subtree, as the window is today; its children
  see a parent of the configured size, so `grow`, `w-full` and percentages work as in a window.
  Until the first configure the backend lays out against the display's size (the renderer already
  does this, `stretched_base_size` in `overlay/wayland_layer.rs`), so that text measures against
  the real width and the first frame is the right one (D70: no frame with a misplaced surface).
- **Scale** is the display's, as for a window.

## 4. Other platforms and compositors

- **Our compositor**, to a shell process: the surface is made.
- **A compositor that does not offer surfaces to this client** (our compositor to an ordinary
  process, GNOME, any compositor without the protocol), **and macOS, and Windows**: the app is
  told, and nothing else is opened. Proposed behaviour:
  - The backend learns at connection, before the app's script runs, whether surfaces are
    available. In an app declared without a window, if they are not, `start` exits with status 69
    (`EX_UNAVAILABLE`, the same the compositor uses) and one line saying why ("this display
    server offers no surfaces to this app"), before the app's code runs. That is the default
    because a shell piece has no sensible fallback: a background in an ordinary window is a wrong
    picture, not a degraded one.
  - An app that has a fallback of its own (a development tool) says so in its declaration
    (`"onNoSurfaces": "run"`); its script then runs, `useSurfaceSupport()` returns
    `{ isAvailable: false, reason }`, and any `Surface` it mounts draws nothing and sends
    `onClose("unavailable")` at once.
  - Never: an ordinary window, an X11 override-redirect window or a macOS panel in place of a
    surface. The renderer does each of these by default today (section 6); the backend must turn
    them off.
- **macOS**: there is no such surface in our use. The pieces are developed and reviewed in the
  canvas, as the desktop prototypes are today; on macOS a windowless app exits 69. Open question 3
  asks whether a development mode that shows them as panels on the Mac is wanted.

## 5. The app's id

**Declared once, in the app's package.** For a TypeScript app, `package.json`:

```json
{
  "name": "@rouge-kit/tasks",
  "kit": {
    "id": "org.rougeos.Tasks",
    "name": "Tasks",
    "hasWindow": true
  }
}
```

For a Rust app, the same fields in `Cargo.toml`, `[package.metadata.kit]`, read at compile time
(the `kit` crate's build helper turns them into constants that `kit::run` uses). `hasWindow:
false` is the declaration of section 2. `name` replaces `KIT_TITLE` as the default title.

**How it reaches the window.** `kit-react build` checks the id (below) and `start` passes it to
the native module with the rest of the window's spec (`WindowSpec` gains `app_id`); the backend
gives it to the renderer before the window is made, which sets it as the Wayland window's app id
(and X11's class). A shell surface carries it too (as its namespace's prefix, `org.rougeos.Dock`
→ namespace `org.rougeos.Dock.dock`), though our compositor tells shell processes apart by their
connection, never by this. Dev mode and the canvas run with the id of the package they run, with
`.Devel` appended, so that a development copy is never taken for the installed app (the
convention GNOME's apps use for development builds).

**On macOS** nothing is set for now: an app run by `node` has no bundle, and the renderer ignores
the id there. When kit makes an app bundle, the id is its bundle identifier.

**Reverse-DNS: yes**, because both later consumers require it:

- Flatpak requires the app id to be reverse-DNS (as we read its naming rules: at least three
  parts of letters, digits, `_` and `-`, a part not starting with a digit; the exact rules are
  taken from Flatpak's own validator when the build's check is written), and names the app's exported files after it
  (`<id>.desktop`, `<id>.metainfo.xml`, icons); the app's folder in our layout is `~/apps/<id>`
  (spec 03, section 4.2).
- A Wayland compositor and the desktop's dock match a window to its app through the desktop file
  whose name is the window's app id; with the two equal, our compositor finds the app's name and
  icon with no table of its own.

The build refuses an id that Flatpak would refuse, so the mistake is found on the developer's
machine and not at packaging. What namespace our own apps take (a domain the project holds, or
GitHub's `io.github.<org>`, which Flathub verifies through the organization) is open question 1;
`org.rougeos` above is a placeholder.

The check (Done when, item 2): an app declares an id, opens its window under a compositor, and the
check reads the window's app id back from the compositor (sway's tree in CI; our compositor's
control socket lists it too, `{"cmd":"windows"}`).

## 6. What the renderer has and lacks

Read in the fork at the pinned commit (`kit/Cargo.toml`, the `patched` branch). Paths are under
`crates/rune/src/`.

**Has:**

- Surfaces of this kind as the renderer's "overlays": `App::overlay` at start and
  `AppHandle::overlay` at run time from any thread (`app.rs:433`, `app/requests.rs:716`), each with
  its own state, view, key handler and poll (`overlay/options.rs:412`, `overlay/configured.rs`).
  The view's signature is the one our backend's view already has, so a surface can draw a subtree
  of the same core tree.
- On Wayland they are layer surfaces (`platform/layer_shell*`), sharing winit's connection
  (`platform/layer_shell/globals.rs:130`: `Backend::from_foreign_display`), with:
  - all four layers (`overlay/wayland_layer.rs`, `WaylandLayer`);
  - an edge with margin, alignment and inset, a full rectangle, or the whole display
    (`OverlayPlacement`, `overlay/options.rs:154`); `span_edge` stretches along an edge and lets
    the compositor size that axis (`set_size(0, h)`), with the other axis fitted to content
    (`ContentSizing`, `fit_content_height`);
  - exclusive zone: none, reserve N points, ignore others (`ExclusiveZone`), changeable live
    (`OverlayHandle::set_exclusive_zone`);
  - keyboard: never, on demand (needs the protocol's version 4), or exclusive until released, with
    a watchdog that gives the keys back after 2 s of unread input (`KeyPolicy`,
    `overlay/options.rs:275`);
  - pointer: all, none (empty input region), or only marked regions (`OverlayInput`);
  - the display chosen by id, with a hook on displays added and removed (`DisplayTarget`,
    `App::on_displays`);
  - the size from the compositor's configure, before which layout uses the display's span
    (`stretched_base_size`);
  - the effect compositor our scenes use (`OverlaySpec::compositor`), so a background can be a
    scene;
  - an availability callback and capabilities that say when a backing is degraded
    (`on_availability`, `OverlayCapabilities`).
- An app with no window: `App::windowless` (`app/run.rs:227`).
- The app id: process-wide `rune::set_app_id` (`tooling.rs:227`), per window `App::app_id`
  (`app/options/window_policy.rs:268`); Wayland `app_id`, X11 `WM_CLASS`, and activation tokens;
  ignored on macOS and Windows.
- `WAYLAND_SOCKET`: honoured. winit connects with `Connection::connect_to_env`
  (`vendor/winit/src/platform_impl/linux/wayland/event_loop/mod.rs:89`), which takes a
  pre-connected descriptor from it, and its platform detection accepts it without
  `WAYLAND_DISPLAY` (`vendor/winit/src/platform_impl/linux/mod.rs:741`); every other Wayland user
  in the renderer reuses that connection (layer shell, activation, popups), so there is no second
  connection to fail. Not yet run: a start with only `WAYLAND_SOCKET` set, which the first build
  stage checks under T241's compositor. One thing to watch in our own process: a child process
  started with the variable still set (a clipboard tool, the web view's helpers) would try the
  same descriptor; the native module should clear it from the environment once connected. Shell
  pieces start no such children today.

**Lacks** (each would be a patch proposal under `patches/rune/proposed/`, for the coordinator):

1. **No way to refuse the fallbacks.** Without layer shell, an overlay becomes an XWayland
   override-redirect window or an ordinary toplevel (`overlay/lifetime.rs:225`), and on macOS a
   panel; only a session-lock surface refuses (`WaylandSurface::SessionLock`). Needed: an option
   that makes an overlay fail instead (`Availability::Unavailable`, with the reason), and a public
   question, asked once after connecting, "does this connection offer layer surfaces"
   (`SharedGlobals` has the answer but is crate-private). Small; the first patch.
2. **No CPU painter for overlays on Linux.** An overlay is drawn on the GPU only;
   `RendererKind::Cpu` is honoured on Windows alone and is "a planned follow-up" on Linux
   (`overlay/configured.rs:210`). Our windows on Linux draw on the CPU where there is no real GPU
   (a VM, the CI container), because the software GPU paths are two to three times slower there
   (`scenes.md`, "Without a GPU"). A full-display background on llvmpipe or lavapipe in the VM
   costs more than the same background in a window, and breaks the rule that a decoration never
   moves drawing onto a software GPU. Needed: shared-memory presentation for layer surfaces with
   the CPU painter. Larger than the first; it does not block a first background (a solid colour
   or a picture draws on either), and it is needed before the dev image's shell is judged for
   speed.
3. **Popups from a surface.** Native popups are parented to a window's xdg surface
   (`platform/wayland/popup/wire/controller.rs:358`); a layer surface's popups (the protocol's
   `get_popup`) are not made. Our menus are drawn inside the window today (`overlays.md`), so a
   menu from a 28-point bar would be cut to the bar. Not needed for this task (no menus in the
   background, bar or overlay checks); needed before the menu bar is a real piece.
4. **The namespace is a `&'static str`** (`OverlaySpec::name`): the backend leaks one string per
   surface name. Harmless at our counts; noted only.

## 7. How it is checked in CI

- **Today's behaviour checks run under sway, headless** (`tests/lib/session.sh`: sway with
  `WLR_BACKENDS=headless`, pixman, in the Fedora container of `kit.yml`). sway is a wlroots
  compositor and offers layer shell to every client, so the framework's own checks can run there
  now, at no cost in time: a test app with a background, a top bar that reserves its height and a
  pass-through overlay, read three ways:
  - the inspect interface's `surfaces` (each surface's configured size and whether it has the
    keyboard);
  - sway's tree (`swaymsg -t get_tree`): the workspace's area shrinks by the bar's reserved height
    (to confirm that sway reports the usable area there; if not, an ordinary test window
    maximized must start below the bar), and the test window's `app_id` is the declared one;
  - a picture of the output (`grim`, already in the container): the background's colour where
    nothing else is, the bar's at the top, the window's below it; and a press through the overlay
    reaches the window under it (vinput, as today).
  Layer surfaces are drawn on the GPU (lack 2): in the container that is Mesa's software Vulkan
  (`mesa-vulkan-drivers` is installed), so these pictures come from a different painter than the
  windows'; the checks compare colours in regions, not pixels.
- **Our compositor in the same job**, once T241 lands: its headless backend is the real target
  (layer shell only on a handed-over connection), and it lists windows with their app ids on its
  control socket. The `desktop` workflow builds it (`--profile checked`, bins and examples) in
  63 s on an arm64 runner with no cache (run 50441711678, 2026-12-19). In `kit.yml` it would add
  that build to one Linux job, and its development packages (libseat, libinput, libudev, libdrm,
  GBM, pixman, xkbcommon) to the prepared image (`tests/ci/setup-fedora.sh`; a new image is made
  once, by the run that first changes it). Proposed: one behaviour part that starts the
  compositor headless with the test app as its shell process, checks that it starts with only
  `WAYLAND_SOCKET`, that its surfaces are there (the control socket's picture), and that the same
  app started as an ordinary client exits 69. About a minute more on the second shard. The sway
  checks stay: they are the "another compositor" case.

## Open questions

1. **The namespace of our own apps' ids.** A reverse-DNS name under a domain the project holds,
   or `io.github.rougeos.*` (Flathub verifies that through the GitHub organization). The owner's
   to answer; it is written into every app's package and later its Flatpak.
2. **Surfaces in an app that has a window.** Proposed: not offered (section 2). Is there a piece
   of the desktop that is both (the agent mode's overlay over an app's window, D89?) and should
   shape this now?
3. **macOS.** Proposed: a windowless app exits 69 there, and the pieces are seen in the canvas.
   The alternative is a development mode that opens them as panels on the Mac, which the renderer
   can do, at the cost of a second behaviour to keep correct.
4. **Names.** `Surface` (beside the existing `surface` element of the web view, which developers
   reach as `WebView`), the levels' names, and `isSpaceReserved` (a predicate as the rules ask;
   `reservesSpace` reads better but is not one). The coordinator's call.
5. **The compositor's side** (for T241): exit 69 means "do not restart"; and holding a dead bar's
   reserved space until it is back.
6. **Lack 2 (the CPU painter for surfaces)**: written as a proposal for the fork now, or after a
   first background is seen in the VM and measured.
