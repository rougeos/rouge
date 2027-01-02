# Shell surfaces, and an app's id

The desktop's own pieces (the background, a bar, a dock, an overlay, the launcher's panel) are not
windows: they are attached to the display, sit above or below the windows, may keep windows out of
the space they cover, and take the keyboard on their own terms. An app on the framework draws one
as a **shell surface**. This page says what a developer writes, how it behaves, what happens where
no such surface can be had, how an app declares its id, and the limits of what is built today
(T242). The proposal it was built from, with the options weighed, is in the history of
`proposals/shell-surfaces.md`.

Nothing a developer writes, nothing in the core and nothing in the inspect interface names the
renderer or a windowing protocol. The words are ours: a surface's **level** says what it sits
between, its **edge** what it is attached to.

## What a developer writes

An app declares that it has no window (`"hasWindow": false`, below). Its tree then holds
`ShellSurface` elements at the top, from `@rouge-kit/react`. A surface mounted is shown; removed, it
is gone; its props change it while it is shown. The app's entry is as for any app:
`render(<Shell />)`.

```tsx
import { ShellSurface } from "@rouge-kit/react";

// The desktop's background: fills the display, under every window, never takes the keyboard.
export const Background: FC = () => (
  <ShellSurface name="background" level="background">
    <Picture />
  </ShellSurface>
);

// A bar along the top: the display's width, 24 points tall, windows kept below it from its first
// frame on.
export const TopBar: FC = () => (
  <ShellSurface name="menu-bar" level="aboveWindows" edge="top" isSpaceReserved thickness={24}>
    <BarLayout>…</BarLayout>
  </ShellSurface>
);

// The launcher's panel: while it is shown it has the keyboard; unmounting it gives the keyboard
// back.
export const Launcher: FC<LauncherProps> = props => {
  const { isOpen } = props;

  return isOpen ? (
    <ShellSurface name="launcher" level="aboveAll" edge="top" align="center" offset={120} keyboard="whileShown">
      <Panel>…</Panel>
    </ShellSurface>
  ) : undefined;
};
```

| Prop | Values | What it does |
|---|---|---|
| `name` | a string, unique in the app | What the surface is (`background`, `menu-bar`), and what it is known by (below, "Several surfaces"): for the compositor's rules, the inspect interface and the tests. The display server knows it as the app's id and this name (`com.rougeos.Dock.dock`). |
| `level` | `background`, `belowWindows`, `aboveWindows`, `aboveAll` | What it sits between: under everything; above the background and under the windows; above the windows and under a full-screen window; above everything. |
| `edge` | `top`, `bottom`, `left`, `right`; none | The edge it is attached to. None: it fills the display. |
| `align` | `stretch` (default), `start`, `center`, `end` | Along its edge: the edge's whole length, or its content's length at the start, center or end. |
| `offset` | points, default 0 | Between it and its edge. |
| `isSpaceReserved` | default false | Windows are kept out of its thickness (or its `reservedThickness`) plus its offset. A surface that reserves space declares its `thickness`. |
| `thickness` | points; none | Its size across its edge (a bar's height, a side panel's width), fixed. Required with `isSpaceReserved`. None: its content's size. |
| `reservedThickness` | points; none | With `isSpaceReserved`: the part of the thickness, from the edge, windows are kept out of, when less than the whole (a bar 28 points tall in a surface taller than it, for what grows out of it; T555). More than the thickness, or not more than 0: the surface is not shown, with a line. None: the whole thickness. |
| `keyboard` | `never` (default), `onPress`, `whileShown` | When it has the keyboard: never (presses on it leave the keyboard where it was); when pressed, as a window; or the whole time it is shown, no other app getting keys meanwhile. `mayConfirm()` judges a press as in a window where it takes it, and says no where it never does ([app-structure.md](app-structure.md), "A press that confirms"). |
| `pointer` | `all` (default), `none`, `regions` | Whether presses stop at it, go through to what is under it, or stop only at the elements inside it marked `takesPointer` (each its box) and go through elsewhere (T555). |
| `display` | a display's name (its connector's, `HDMI-A-1`); none | The display it is on; none: the main display. One that is not there gives the main display too, with a line, until it is. |
| `isDisplayRequired` | default false | With `display`: while there is no display of that name the surface is not shown, with a line, and it is once there is. A display that was just connected can be named to an app before its own connection knows it. |
| `isOpaque` | default false | The app's word that every pixel of the surface is covered by something opaque, from its first picture on and at all times. Nothing behind it is drawn then, and the display server may count on it (the lock does, T2220). Where it is not so, what is seen there is what was there before, not what is behind. Only the locked screen says it. |
| `onClose` | a function | The display server took away a surface that was shown (its display went away), told once. The surface is hidden and its element stays: another `display`, or mounting it anew (another `key`), shows it again. |

A `ShellSurface` takes `className`, `style` and `testID` too, and lays its children out as a view.

With `pointer="regions"`, any element inside it may say `takesPointer`: its box takes presses and
hovering, and so does what it holds. The rest of the surface lets them through to the windows
under it. The region follows the elements as they are drawn, set with the frame that draws them;
an element hidden or removed takes the pointer no more. Elsewhere `takesPointer` does nothing.

The Rust interface is not written yet (`crates/kit`); the core's types it will build on are in
`kit_core::shell`, and its declaration will be `[package.metadata.kit]` in the app's `Cargo.toml`
with the same fields.

## How it behaves

- **Sizes.** The display decides the axes the surface stretches along: both for a surface with no
  edge, the edge's length for `align="stretch"`. Across its edge, a surface is as thick as its
  `thickness` when it declares one. Otherwise the surface's content decides, laid out as any
  element is: a centered dock as wide and as tall as its box. The surface's element fills it on the
  display's axes, and at least its thickness across its edge, so `w-full` and percentages inside
  it work as in a window.
- **Content thicker than declared** is clipped at the thickness, and one line on standard error
  says so, once a surface: `kit: shell surface menu-bar: its content is 30 points across its
  edge, more than its thickness of 24; it is clipped`.
- **Reserved space** is the declared thickness (or the `reservedThickness`, when less) plus the
  offset, in whole points rounded up. It is
  known from the props alone, so it goes with the surface's first commit, before the surface has
  laid out or drawn anything: the session's first windows are placed below a bar, never behind it
  and then moved (T390). A new `thickness` or `offset` changes it at once.
- **A surface that reserves space and declares no thickness** is not shown, and one line says why:

  ```
  kit: shell surface `menu-bar` reserves space along its edge, so it declares its thickness (its size across the edge, in points); it is not shown
  ```

  So is one whose thickness is not more than 0 and at most 10000 points. Before T390 the space
  was worked out from the laid-out size, and reached the compositor only with the surface's first
  drawn frame: on a slow machine (about a second of CPU on the image's virtual machine) the
  session's first windows were placed on the whole screen and moved when the space came.
- **Mounted means shown.** Unmounting closes the surface, and gives back the keyboard and the reserved
  space. Mounting it again makes another, as quickly as the first (T808). The program keeps most of the
  memory a closed one used, for the next.
- **Several surfaces** (T808; [proposals/several-surfaces.md](proposals/several-surfaces.md)). An app
  mounts as many as it wants, each with its own level, size, pointer, keyboard and display. A change
  in one draws nothing in the others.
  - **A surface is known by its `name`.** One removed and mounted again in the same update, by
    another component too, never leaves the screen. Of two with one name, the second is not shown,
    and one line says so.
  - **A new `name`, or a `keyboard` changed to or from `onPress`, replaces the surface at once**: it
    is closed and another made, in one update. What is in it stays as it is: its components' state,
    and what was typed. To a screen reader it is a surface that comes: see the next.
  - **What is live in it as it comes** (`role="status"`, `role="alert"`) is announced once it has stood for
    a second, so that one that goes at once leaves no words behind; later ones as they are added. One that
    goes to another display says nothing again, and one that is there before a screen reader starts says
    nothing by itself (Linux).
  - **Those of one level** are stacked in the order they were shown. One that must be above
    another has a higher level.
  - **`useDisplayScale`** gives a component the scale of the display its own surface is on. A
    listener for keys that nothing else used (`addKeyListener`) hears those of every surface; given
    the surface (`useContext(SurfaceContext)`), only those typed while that one has the keyboard.
  - One update that changes two surfaces may reach the screen a frame apart. Two things that must
    move together belong in one surface.
  - They are all drawn on one thread: one that takes long to draw holds up the others.
- **The desktop's banners** are a surface of their own (`banners`, `desktop/apps/shell-notices`, T1781): `aboveAll`,
  so above a full-screen window, never the keyboard, `pointer="regions"`, and there is none while there is no
  banner.
- **The desktop's parts share one program** (D236, T809;
  [proposals/desktop-program.md](proposals/desktop-program.md)): `desktop/apps/shell`, whose `src/main.tsx`
  has one line a part, the menu bar first. A part is a component of a package of its own that
  mounts its surfaces itself. `<Part name="menu-bar">` around it, from `@rouge-kit/react`, is where
  an error of that part stops:
  - A part that throws as it draws or in an effect is mounted again in the same update, so its
    surface stays on screen. If it throws again it is away for 1, 2, then 4 s, and at the fifth
    failure within a minute it is left out until the program starts again. Each failure is one
    line, `{"event":"part-failed",…}`.
  - While it is away, its surfaces that reserve space stay, with nothing in them: no window moves.
  - In a program that has a `Part`, an error in a timer or a promise does not end the thread: it is
    written once a minute (`"goesOn":true`), and everything goes on.
  - The parts share one JavaScript thread, so a part does no work on it that could take longer than
    a frame.
  The painter and the development strip are programs of their own, and the wallpaper is the
  compositor's (T810).
- **A piece that ends is started again** (T809): after 100 ms, then after twice as long each time
  it ends again, 30 s at most, and it is never given up. After a run of a minute the wait starts
  over. In a piece with no `Part`, an error that nothing catches (in a timer, a promise, a socket's
  callback) ends the piece's JavaScript thread, and with it the process, with status 1. The last
  line in the log is then `kit: the app's JavaScript thread has stopped …`, after the error itself.
- **The inspect interface** of a shell app answers `tree` with a `shell` root and one
  `shellSurface` node per surface: its id and label the surface's name, its value its level, its
  bounds its laid-out size, and among its states `opening` from the moment it is asked for, then
  `shown` once its first frame is on screen (presented by the compositor; for a surface that
  reserves space, that frame carries the reservation, sent before it), and with either `available`,
  `unavailable` or `pending` (whether the display server has made it yet). A check or a tool that
  needs the surface on screen waits for `shown`, then reads once. Each `shellSurface` node holds
  the surface's content, as a window's tree does (roles, ids, labels, states, bounds in the
  surface's points), so a check finds a test id or reads a text in a piece (T543). The requests
  that take a window take a surface by its name (`act` press, `idle`, `drawn`); a surface's picture
  is what the display shows there, not the app's own render ([backend.md](backend.md), "The
  inspect interface").

## Menus

A `Menu`, a `MenuBar` or a `ContextMenu` in a `<ShellSurface>` is written as in a window (T879):

- **It opens out of the surface**, in a surface of its own: under a bar 28 points tall there is room
  for nothing. It does so whatever the switch for ordinary windows says (`KIT_OVERLAY_SURFACES`,
  [proposals/overlay-surfaces.md](proposals/overlay-surfaces.md)), and stays on the screen.
- **Out of a surface at the bottom of the display it opens above its title**, where there is no room
  under it.
- **It has the keyboard while it is open**, also from a surface that never takes it
  (`keyboard="never"`, the default): arrows, Return, Escape and letters go to the menu. The window that
  was active stays active, and has the keyboard again once the menu closes.
- **A press anywhere else closes it**, and does nothing more: not in a window, on the desktop, on the
  bar or on another surface of the program. A press on the open menu's own title closes it too.
- **What was chosen may open a `Popover`** out of the same surface, which has the keyboard as the menu
  had (T2389): the password's question of the Wi-Fi item. It is opened at the choice itself. One that
  waits more than a second, for an answer from a service for example, or a second one for the same press,
  is refused by the compositor and is told to close at once (desktop/compositor/README.md, "What follows
  it").
- **A `MenuBar` moves from title to title** while a menu is open, by the pointer over another title and
  by Left and Right, as in a window. After Left or Right with the pointer off the bar, the pointer opens
  another title's menu only once something was pressed again: the compositor takes such a menu for what
  was chosen (T2389).
- **Menus side by side are one row** inside a `MenuRow`, as the desktop's menu bar is (T1790). While one is
  open, Left and Right close it and open the next as it is seen, round at the ends. Each `Menu` and
  `MenuBar` inside takes its place by itself. What opens something else takes one with `useMenuRowStop`, as
  the clock does for the Control Center.
  - An arrow held down goes one step: the next menu is a surface of its own, which gets no repeats of a key
    that was pressed before it came.
  - A menu whose first row is a slider opens with no row chosen, and the arrows go on along the row. Down
    chooses the slider, and then they move it.
  - The Control Center has the focus on itself, and the arrows go on, until Down or Tab goes in to its
    first tile. From then on they are its own. Escape closes it from anywhere in it.
- **It goes with its surface**: when the surface is removed, made again or closed by the display
  server with a menu open, the menu closes first and the keyboard goes back to the window.
- **A screen reader reads it** (T535): its items, the row the arrows are on, and it can press one. In the
  inspect tree its items are under the title they opened from, in the surface's points, and `act`
  presses one by its id.
- **With no window active** (after a press on the desktop), a menu opened and closed leaves it so.

Limits of this first version:

- Its material is opaque, in the material's own tone: the compositor's blur does not cover popups
  yet (T530).
- A tooltip, and a dialog placed against nothing, still draw inside the surface, clipped to it.
- With the keyboard on a menu's trigger in a surface, Space opens the menu and gives it the
  keyboard. The bar never has the keyboard and no key brings it there, so its menus open by a press
  only.

## The material

An element in a `<ShellSurface>` has the material as its background in the words a window has (T1068):
it is marked `isWindowMaterial`, and paints the tint under `translucent:` only.

```tsx
const Plate = tiwi.view`
  rounded-[18px]
  corner-continuous
  bg-chrome
  translucent:bg-material
  shadow-floating
`;

export const Launcher: FC = () => (
  <ShellSurface name="launcher" level="aboveAll" edge="top" align="center">
    <Plate isWindowMaterial>…</Plate>
  </ShellSurface>
);
```

- **Where our compositor draws the blur**, what is behind the element shows through it, blurred, and
  its color takes the wallpaper's tint, as the chrome of a window does. Everywhere else, and while the
  compositor's blur is off, the element is opaque: `bg-chrome`.
- **The corners are the element's own**, as no window's outline cuts them. The compositor draws
  continuous corners of one radius, of whole points and at most 32: `corner-continuous` with
  `rounded-*`. With other corners the whole surface keeps its opaque form, and one line says so.
- **An element with an entrance or an exit** (`enter-*`, `exit-*`) has the blur as far as it is painted, in
  each frame on the way: half faded in, it is half the plate over half of what is behind, sharp. Nothing is
  to be written for it. Such an element may have any corners, and every marked element of its surface paints
  its own background then, which the wallpaper does not tint.
- **Its shadow is round it and never under it**, so it does not darken what shows through.
- Nothing opaque of the surface's own may lie under it, as in a window. At most 16 elements of a surface
  are the material.
- The inspect interface's `window` request has, in `material`, what was told of each surface that has
  some, by the surface's name: `rects` (x, y, width, height, radius), `fill`, `tint` (the opacity of 255 that
  the blur follows, for parts that come and go), `late`, whether the compositor draws the blur (`drawn`), and the number of the surface it was told for (`surface`), another
  one each time a surface is made.

How it is asked, and what is the compositor's to paint, is in [protocol.md](protocol.md), "The window's
material".

## A minimized window's picture

The dock shows a small picture of each minimized window (T2393). The compositor makes it as the window goes,
keeps it and draws it: no program gets it, the dock's neither. What the dock is told of it, on its feed, is its
size in pixels (`ToldWindow.picture`), and what the dock says is where it belongs:

```tsx
import { WindowPicturePlace } from "@rouge-kit/react/window-picture";

<WindowPicturePlace window={12} front={[28, 14, 20, 20, 5]} style={{ w: 48, h: 30, radius: 3 }} />
```

- **The picture fills the element**, over all that the surface draws there and under its menus, cut to the
  element's corners (`corner-continuous`, one radius). A border of the element's own is under it: a line round
  the picture is another element's, round this one.
- **`front`** is the part of the element where what the surface draws stays in front of the picture, with the
  radius of its corners last: the app's icon at its corner. It is as close round what is meant as it can be: a bar
  that paints its own background there, as it does while it grows, is in front of the picture too.
- **`shade`** (0 to 1) is how strong the black over the picture is: a press darkens the tile, and what the tile
  draws is under the picture.
- Only the surface that the piece's file names as the dock has any drawn. In every other, in a window and with
  another compositor the element is empty.
- An element that moves on a curve has its picture one frame behind it, as the material is.
- It is for the desktop's dock and no app's: it has an entry of its own in the package, and is not among the
  properties of a `view`. The property under it is `window_picture` ([protocol.md](protocol.md)).
- The inspect interface's `window` request has, in `windowPictures`, what was last told of each surface that has
  some, as the protocol has it (`desktop/compositor/protocols/rouge-window-pictures-v1.xml`).

## The Trash in the dock

The dock shows the Trash (T2884) by what Files says of it, and asks Files to open or empty it. The dock
reads no file of the Trash and removes nothing.

**How it is: Files to the dock.** On the dock's own service, `$XDG_RUNTIME_DIR/com.rougeos.Dock`, Files calls
`com.rougeos.Dock.ReportTrash` with `upgrade`, waits for the one answer (a message sent with the call ends the
connection), and from then on writes one JSON object and a
zero byte at the start and at each change: `{"state":"unknown"|"unavailable"|"empty"}` or
`{"state":"full","count":N}`, N from 1 to 1000, 1000 for that many or more. A field that is not known is passed
over, and a state that is not known is `unknown`. No name, date or path goes over it.

- The dock takes it from the image's Files alone, in `app-com.rougeos.Files.service`, as the system says it of
  the connection. Anyone else is closed with no answer. Files asks the same of the other end before it writes:
  `peer: desktopPeer` of `@rouge-kit/react/socket-peer`, which is the compositor's own child in its control
  group.
- One such connection at a time, a newer one in the older's place. It is not one of the service's 16 places,
  and it is taken when those are full.
- A message is 256 bytes at most, and there are 20 a second at most. More, or what is no message, closes the
  connection. The dock hears the last one, at most every quarter second.
- An older dock answers that it has no such method: Files stops asking until it starts again.

**What the dock shows.** No Trash until Files has reported once on the account; from then on always. Empty or
full with its number, spoken after the name, and a menu with Open and Empty Trash…, which is greyed while it is
empty. Where Files says `unknown` or `unavailable`, or has no connection, the last picture stays, "Contents not
known" is spoken and the menu has Open alone. The last word and count are kept in the dock's table over a
sign-in; a kept "full" is drawn and says no number.

**What Files is asked.** A press asks for Files's action `open-trash`, and Empty Trash… for `empty-trash`, with
`askApp` of `@rouge-kit/apps` and the press's token. Files asks the person before it empties. Any program of the
person's outside a sandbox can ask Files for these actions, so neither removes anything by itself.

**Not built:** a file dropped on the Trash.

## Where no shell surface can be had

A shell surface is made only where the display server offers one to this process: our compositor
to the shell processes it starts, or another compositor that offers layer surfaces to every client
(sway, which the framework's checks run under). Everywhere else (an ordinary process under our
compositor, GNOME, X11, macOS, Windows) an app declared without a window does not fall back to an
ordinary window: a background in a window is a wrong picture, not a degraded one. It prints one
line to standard error and exits with status **69** (`EX_UNAVAILABLE` of `sysexits.h`):

```
kit: no shell surface: <why>
```

The status and the line are part of the interface: our compositor does not restart a shell process
that exits 69 (it would fail the same way), and a tool that starts a shell piece reads the reason
from the line. The check is made before anything opens where the answer is known at start (macOS,
Windows, no Wayland display) and when the first surface is refused otherwise.

On macOS, the pieces are developed and reviewed in the canvas, as the desktop's prototypes are;
there is no development mode that shows them on the Mac.

## How the compositor starts it

Our compositor starts the desktop's pieces from small files in root's folders
(`/usr/share/rouge/shell.d/`, then `/etc/rouge/shell.d/`; desktop/compositor/README.md, "The
shell's pieces from folders"). The element that installs a shell app writes its file at build
time with the CLI, from the app's own declaration, so that the piece is defined in one place:

```
cd ../desktop/apps/shell
kit-react shell-piece --name shell --installed /usr/lib/rouge/apps/shell --order 20 --reserves \
  --out "$DESTDIR/usr/share/rouge/shell.d/shell.shell"
```

`--name` is the piece's name, by convention the `ShellSurface`'s `name` (or the program's, where
it draws several); `--installed` is where the
app (its package.json and bundle) is installed; `--bundle` (default `dist/app.mjs`, relative to
it), `--launcher` (default `/usr/bin/kit-react`) and `--order` (0 to 999, default 500) are
optional. The file's command is `<launcher> start --app <installed> --bundle <bundle>`, run with
no shell: every path must be absolute and hold no blank, and an app with a window gets no piece;
the command refuses otherwise, with the reason, and exits 1. `start --app DIR` starts the app
installed in DIR from anywhere (the compositor gives its pieces no working folder).

`--reserves` is for an app whose shell surface keeps space from windows (`isSpaceReserved`: a menu
bar, a dock, the development strip). It writes `reserves = yes`, and the compositor then holds the
session's start (`READY=1`, which opens the session's first windows) until that space counts, at
most 2 seconds (T351). The surface's declared thickness puts its space in its first commit (T390),
so the wait is the piece's start, not its first frame; without `reserves = yes` the compositor
would not wait for it at all, and the first windows could be placed before the piece is in.

A piece with several such surfaces names them in its declaration, `"reservingSurfaces": ["menu-bar",
"dock"]`. The file then says `reserves = yes` without the flag, and `zones =` with their full names,
and the session's start waits for the space of every one, not of the first (T780).

**All of them belong in the program's first commit** (T2434). The thread that draws makes its device and
draws the first frame before it takes the next commit: without a graphics processor that is 2 seconds
and more, and the space would come when the windows are already placed. So a surface whose thickness
the person sets reads it in its first render, as the dock does (`rowsAtStart` of `@rouge-kit/shell-db`),
and what is in it may come later.

`feed = yes` is written from the declaration, not from a flag: an app that declares
`"readsShellFeed": true` (with `hasWindow` false) gets the compositor's feed to the shell's
pieces, below. The background and the painter do not declare it, and so never have it.

## The compositor's feed

The compositor tells the pieces that ask for it (`feed = yes`) what they cannot learn otherwise:
today, which window has the focus (its app id and title) and which apps ask for attention. The
format, its limits and who may read it are in desktop/compositor/README.md and T431. It hands the
piece one end of a socket, named in `ROUGE_SHELL_FEED`, and writes JSON lines to it. An app reads
it from the framework:

```tsx
import { shellFeed } from "@rouge-kit/react";

const fd = shellFeed(); // a number, or undefined: no feed (not declared, another compositor, macOS, the canvas)
```

Read it once in a controller, open it once (`new Socket({ fd, readable: true, writable: false })`
from `node:net`) and keep it for the life of the process. What it says is the compositor's, but a
title in it is the focused app's own claim, and so is the app id of a program in no sandbox: draw
them as text that cannot change its neighbours' direction, and never act on them. An app in a
sandbox has the id that its sandbox gave, or an empty one (T2065).

While windows ask for attention (T511), the same line names their apps:
`"attention":[{"app_id":"com.rougeos.Tasks"}]`. Such a window opened, or asked to come forward,
without the person having asked for it, and may be covered whole. Each line with a `focus` is the
whole state: with no `attention` in it, none asks. The development strip reads it in
`apps/dev-strip/src/useAskingApps.ts`, and shows each app's name from `apps.names`.

The one piece that also declares `takesSystemKeys` (the menu bar; `keys = system` in its piece
file, T555) gets more on the same feed: its state line says `"capsLock"` (true while Caps Lock is
on), and each system key is a line of its own, `{"key":"volumeUp","repeat":false}`. The keys are
`volumeUp`, `volumeDown`, `mute`, `micMute`, `brightnessUp`, `brightnessDown`,
`keyboardLightUp`, `keyboardLightDown`, `play`, `next` and `previous`; a key line is an event,
not a state, so every one comes, in order, and a held level repeats from the compositor
(`"repeat":true`). While a piece takes them, no app gets those keys. While the screen is locked its state
line has `"levels":true` too, and it says what a key made of a level,
`{"level":"volume","at":4375,"muted":false}` (`sayLevel`; T2219): the locked screen shows it. While
another person's session is in front the state line has `"behind":true` (`watchBehind`; T2489): the
program pauses what plays then (`desktop/apps/shell/src/pauseMusicBehind.ts`).

The one piece that also declares `locksScreen` (the menu bar; `may_lock = yes` in its piece file,
T1516) has `"canLock"` in its state line: `true` while a person's order to lock the screen is taken,
`false` while no password can be checked. It gives that order with one line on the same descriptor,
`{"lock":"now"}`. The order counts only when the person's last press went to that piece, and once for
each press, so it is sent as the menu's line is chosen, not later. A screen reader's action is no such
press yet. What is typed at the lock is never on the feed, and Caps Lock is told once the screen opens.

The one piece that declares `showsAppMenus` (the launcher; `app_menus = yes` in its piece file, T741) has more in `focus`:
the window's number, whether it is the app's only one, whose it is, and where its menus are. An item that the person chose
is handed over first: `{"app_menu":"press","window":12,"n":5}`, with a press as the lock's order. The compositor
answers `"now"` once that window has the keyboard and its app answers, and `"refused"` if another window is in front by
then. In `@rouge-kit/shell-feed`: `watchFrontWindow`, `handOverTo`. A part takes the menus themselves from
`@rouge-kit/shell-app-menus` (`readFrontMenus`; `watchAppMenuBar` and `openInAppMenu`; `chooseInAppMenu`), and what an app calls its items goes into no log.

The one piece that declares `ordersSessionEnd` (the menu bar; `ends = yes`, T933) has `"canEnd":true`
in its state line. Before a sign-out, a restart or a shutdown it says `{"end":"begins"}`, with a press
as the lock's order: the compositor asks the other apps' windows to close and, while the order stands,
says `"ending":{"left":[{"id":"…","answers":true}]}`, what is still open. An end that waits for work to
finish says `{"end":"later"}` at the press, and `begins` when the work is done. `{"end":"back"}` takes it
back, as the lock and the end of the feed do. An order that is not taken is answered
`{"end":"refused"}`. In `@rouge-kit/shell-feed`: `watchEnding`, `watchEndRefused`, `orderEnd`.

That piece also does what a person starts at the locked screen (T2219): `{"leave":"restart","n":4}`, or
`"sleep"` or `"shutDown"`, and `"back"` once nobody waits for it any more. There `begins` needs no press
but the order's number, `{"end":"begins","n":4}`, and so does its `back`. If it comes to nothing the piece
says one word of why, with no name: `{"leaves":"work","n":4}`, `"people"` or `"failed"`. In the package:
`watchLeave`, `sayLeaves`. A saved network that is chosen there comes the same way, `{"join":"<id>","n":5}`, and is
answered `{"joins":"done","n":5}` or `"failed"` (`watchJoin`, `sayJoins`; `desktop/apps/shell/src/joinAtLock.ts`).
Each order but `"back"` has `"by"` too, when it has to have begun (5 s from the press, in milliseconds of
`process.hrtime`): the package answers a late `leave` with `"failed"` itself, and a join has `isLate()`, to be asked
right before the network service is.

The parts of the desktop's one program (`desktop/apps/shell`) read the feed through one package,
`@rouge-kit/shell-feed` (`desktop/apps/shell-feed`), which opens it once for the process: `watchFocus`,
`watchCapsLock`, `watchSystemKeys`, `watchLauncher` and `watchApps`. A part watches there in a
controller, and never opens the descriptor itself.

### How each app is

The one piece that also declares `readsAppStates` (the desktop's program; `apps = yes` in its piece
file, T662) is told of every app: how many windows it has, whether it answers, and since when it is
opening. The lines and the words back are in desktop/compositor/README.md, "How each app is".

A part reads it joined with how the starts of the apps went (`apps.runs`), by one hook of
`@rouge-kit/shell-app-states` (`desktop/apps/shell-app-states`):

```tsx
const { states, focused, ask, dismiss, end } = useAppStates();
```

- **`states`**: a row for each app and each program by itself, with how it is: `"open"`, `"opening"`,
  `"takingLong"`, `"notAnswering"`, `"quitUnexpectedly"`, `"couldNotOpen"`, or why it could not:
  `"couldNotAsk"` and `"changedMeanwhile"`. What each means is in
  [proposals/app-states.md](proposals/app-states.md).
- **`focused`**: the row whose window has the keyboard.
- **`ask(row)`** at a press on its icon or its menu, and **`ask()`** once a second while a list of the
  apps is open: they are asked whether they answer.
- **`dismiss(row)`** takes away the mark of one that ended.
- **An app that the person opened and that ended before a window** is said in a dialog, and the dock's mark
  goes with its answer ([proposals/app-states.md](proposals/app-states.md), "An app that does not open is said
  in a dialog").
- **`end(row)`** is Force Quit. Work that was not saved is lost, so it is for the person's own word alone.
- **An app that is left** with neither a window nor an icon in the bar is to be asked to go, ten seconds later
  (T486, `desktop/apps/shell/src/leftStarts.ts` and `letGoOfLeft.ts`): one in Flatpak's sandbox that had a window
  while the desktop's program ran, and has no work under way. For now the program only writes in its log
  which it would be (`[left]`).
- A row's `appId` is found by the unit it runs in. A `program` has none: its `claimed` name and title are
  its own words, to be shown as text and never acted on.

## The launcher's panel

One shell surface of one piece is shown by the compositor itself, at the launcher's key (T972;
the reasons are in [proposals/launcher.md](proposals/launcher.md), what the compositor does in
desktop/compositor/README.md, "The launcher's panel"). The piece declares `launcherSurface`, the
surface's `name`; its piece file then says `launcher = <the app's id>.<name>`.

- The surface is mounted and drawn from the program's start, and stays so. The compositor keeps it
  off the screen, and puts it there at the key without asking the app. So it is there at the next
  refresh, and the app must already have drawn what it shows.
- `keyboard="whileShown"` says that the panel is ready to be shown. The app closes it with
  `keyboard="never"`, and says `whileShown` again once it is ready for the next time.
- It stands in the middle of the display. `edge` and `align="center"` only make it its content's
  size.
- `watchLauncher` tells what became of it, each once done: `"opened"`, `"closed"`, and `"wanted"`
  when the key was pressed and no panel was ready. `"closed"` comes once at the start too. `now` is how
  the panel stands, `"opened"` or `"closed"`. A panel that came and went faster than the feed's lines
  still gives both words.
- Under another compositor nothing says `"closed"`, and nothing keeps the panel off the screen. So
  the app mounts it only once `now` is there, or a first event comes.
- `openLauncher()` opens the panel for a press on a button of the program's own, the dock's (T780). The compositor takes the word once for a press, and only for one on a surface of this program.
- The panel shows one of two (T741): the apps at Command-Space, or the list of shortcuts at Command-?. Which is the
  compositor's to say, before the panel is on the screen and while it is: `watchLauncherView`. Away, it is always
  the apps, drawn and ready. At the list's key the compositor waits until the app says that the list is drawn
  (`sayLauncherDrawn`, once `surfacesHanded` has answered), 50 ms at the most. So the app draws the list in one go, with
  the shortcuts of the app in front in it.
- `goToLauncherView(view)` goes to the other one, for a press on the panel's own button. It counts as `openLauncher` does.
- `askForLauncher(opening)` asks for the panel back, to say that an app started from it did not open.
  `opening` is what `launcherOpening()` gave as the app was started. The compositor shows the panel only
  for the last app started, while nobody has the keyboard for it and nothing was typed meanwhile
  (desktop/compositor/README.md, "Nobody has the keyboard while an app opens"). Ask only after
  `"closed"`: before, it is refused, and not remembered.
- A launcher that fails is a `<Part>` that comes back when it is asked for:
  `comesBackOn={comeBack => …}` is called as the program starts, and `comeBack` mounts the part at
  once if it is away or left out (`desktop/apps/shell/src/onLauncherWanted.ts`).

## The row of apps

While a person goes between apps with Command-Tab, one shell surface of one piece draws the row of them
(T2208; the reasons are in [proposals/switching-windows.md](proposals/switching-windows.md), what the
compositor does in desktop/compositor/src/switcher_row.rs). The piece declares `switcherSurface`, the
surface's `name`; its piece file then says `switcher = <the app's id>.<name>`.

- The surface is mounted only while there is a choice. The compositor keeps it off the screen until the
  piece has said that it drew the newest state and the key has been held for 150 ms, then puts it in the
  middle of the main screen, over all windows. A tap never shows it.
- It never has the keyboard, whatever it asks. A press on it is its own; one beside it ends the choice.
- `watchSwitcher` gives the choice: `n`, the place `at`, and at most 64 apps in the order of the steps,
  each `{id, stuck, asks}`; `null` when there is none. `saySwitcherDrawn(n)` once a picture of `n` is
  committed, `chooseSwitched(n, at)` at a press on an app. A word about an older `n` is not taken.
- A piece that is slow, gone or hung costs the picture alone: the key does the same without it.
- The id of an app in no sandbox is what its window says of itself: show it, never trust it.

## The dock's windows

One piece is told of the person's windows, and brings one forward at their press (T2390; the lines are in
desktop/compositor/README.md, "The dock's windows"). The piece declares `dockSurface`, the `name` of the
surface that shows them; its piece file then says `dock = <the app's id>.<name>`.

- `watchWindows` gives them all, on every desktop, the one used last first: `{window, app, title,
  isInFront, isMinimized}`. `app` is an app's id, or a number for a program that is no app, as in "How each
  app is". Dialogs are not in it.
- `bringWindow(window)` for a press on this program, for a minimized one too. Each press is good for one
  window. Nothing comes while the screen is locked.
- A window can be minimized only while the piece's `dockSurface` is on the screen: a dock that goes gives
  back what is in it.
- **A title is private.** Show it, and write it into no log and no file. The compositor and
  `@rouge-kit/shell-feed` do the same.
- With the feed gone there are none, and a press on an app starts it, as before.
- **It hides while it keeps no room** (T780): with `isSpaceReserved` off, the compositor has the surface off the
  screen until the pointer is at the edge under its `takesPointer` part, and moves it by itself. The program
  has nothing to do for it. A screen reader is told that what is in it is there and not showing. `showDock()` has it shown for a few seconds, for what is to be
  seen there at once: the dock says it as an app gets its mark. (desktop/compositor/README.md, "A dock that hides")

The dock reads them by its own hook, `useDockWindows` (desktop/apps/shell-dock), and shows the minimized ones after
the apps, each by its app's icon.

## The desktops' row

A screen can have several desktops (T629, desktop/compositor/docs/proposals/several-desktops.md). The piece
that declares `areaSurface` (below) is told of those of the bar's screen in its state line:
`"desktops":{"all":[1,3],"inSight":3}`, from left to right, each by a number that is never used again. It
says `{"desktop":3}` to go to one, at the person's press. The menu bar shows a dot for each while there are
several (`useDesktops`, desktop/apps/shell-menubar).

## The computer woke

The same state line has `"wakes":2` (T1866): how often the computer woke, or a sleep was called off, since the
compositor started. A program's timers stand still while the computer sleeps, so one that is set to the next
minute comes late by the time that was left of it. Anything that shows the time of day may use the count: it
looks at the clock again when the count is another than before. The first count that a program reads is where it
starts from, and no wake. The menu bar's clock does this with `watchWakes(lookAtClock)` (desktop/apps/shell-feed and
`@rouge-kit/system`), which also has every listener of `onMinute` called, and the next minute worked out anew.

## How the person types

For a person with a typing method (T1922, desktop/compositor/docs/proposals/input-methods.md) or a second
keyboard layout (T2485) the same state
line has `"typing":{"methods":[{"layout":"us","name":"English (US)"},{"typing":"korean"}],"on":1,"plain":null}`:
the account's own layout, then their list, and which is on. The piece says `{"method":{"typing":"korean"}}` or
`{"method":{"layout":"us"}}` for the one chosen in its menu. A layout that is a variant has it beside its code,
both ways: `{"layout":"ch","variant":"fr","name":"French (Switzerland)"}`. The menu bar's item shows it (`useTyping`,
desktop/apps/shell-menubar), dimmed while `plain` says that the keys type plain letters all the same: `"app"`, the one
in front takes no text, or `"field"`, which may want a password. Everyone else's line has no `typing`.

## The list of words

With pinyin on, one shell surface of one piece shows the words for what is being typed (T1922; the reasons are
in desktop/compositor/docs/proposals/input-methods.md, section 7, what the compositor does in
desktop/compositor/src/word_list.rs). The piece declares `wordsSurface`, the surface's `name`; its piece file
then says `words = <the app's id>.<name>`. The desktop's program has it (`desktop/apps/shell-words`).

- The surface may stay mounted, with nothing in it while there are no words. The compositor keeps it off the
  screen until the piece has said that it drew the newest ones, and takes it off when they go.
- It says where the list stands, by what of the surface takes the pointer (`pointer="regions"`): leave room
  for the shadow around that. It never has the keyboard, whatever it asks.
- `watchWords` gives them: a page of nine at most, each chosen with the key of its place, which one is marked,
  whether there are more before and after, and `text`, what is typed, where the app may not show it. A mouse
  is the only way that the piece chooses: `chooseWord(number, index)` at a press.
- `sayWordsDrawn(number)` once a picture of them is committed. Say it soon: a list that is not the newest is
  taken off after 150 ms.
- **It is what the person is typing.** Show it, and write it into no log and no file.

## The desktop's edge and the column

The compositor can move the desktop's end edge in and show one surface of one piece beside it: the
Control Center (T1731, T1732; desktop/compositor/README.md). The piece declares `areaSurface`, the
surface's `name`; its piece file then says `area = <the app's id>.<name>`.

Control-Escape opens the system menu (T2200). The piece declares `menuSurface`, the `name` of the surface
that has it, and its piece file says `menu = <the app's id>.<name>`. At the key the compositor gives that
surface the keyboard and then the key; where no popup of it has taken the keyboard within 250 ms, the
keyboard goes back (desktop/compositor/src/menu_key.rs).

- The surface is mounted and drawn from the program's start, on the end edge, as wide as the column.
  The compositor keeps it off the screen until the edge is in. It draws no background: the black
  behind it is the compositor's.
- `watchDesktopArea(listener)` of `@rouge-kit/shell-feed` tells how far in the edge is (`end`), how
  many asks are over (`backs`) and why it was given back (`why`); `now` is how it stands. Undefined:
  this compositor cannot move the edge, so make no surface and offer nothing that opens one.
- `askForDesktopEdge(points)` asks for it in, `askForDesktopEdge(undefined)` for it back. Show the
  content when `end` says the edge is in, never at your own ask: an ask can wait or be refused.
- `sayMotion(isReduced)` says whether the compositor moves at all, at the start and at each change.
- The column's own controller is `desktop/apps/shell-controls/src/useDesktopEdge.ts`.

## The dock's keyboard

Control-F3 gives the dock the keyboard (T2613). The piece is the one with `dock` in its piece file, and its surface
stays `keyboard="never"`: the compositor gives it the keyboard and then the key, and says so in the state line
(`dockKeys`, a number that is another each time; absent where the dock does not have it). It stays through the dock's
own menus and cards (desktop/compositor/src/dock_keys.rs).

- `watchDockKeys(listener)` and `dockKeysNow()` of `@rouge-kit/shell-feed` tell the number.
- `leaveDock()` gives the keyboard back, after what was opened by the keyboard; nothing where the dock has none.
- `askForDockKeys()` asks for it, from the launcher, on a press of its own.
- Escape, the key again and a press elsewhere are the compositor's, and need nothing of the piece.

## The system's question

The piece that declares `questionSurface` (its piece file: `questions = <the app's id>.<name>`) puts
to the person what an app may do, at the app's first start (T1734): `desktop/apps/shell-questions`.

- The service that keeps the answer is the base's (`permissionQuestions` of `@rouge-kit/system`). The
  compositor is told what is up and the person's yes, on the feed (`watchQuestionFeed`,
  `sayOfQuestion`), and says whether a question may be seen and whether the person's own press asked
  for it (desktop/compositor/README.md).
- An app's start, and a new build that asks for more, is a card in the middle. One thing the app wants
  now (`alone`) is a notice in the corner, which never takes the keyboard by itself.
- "See and change files in your folders" is the person's own folder. It leaves out what other apps keep,
  the system's settings and external drives; the dialog does not say so, to keep the row one line.
- A piece's press that must not be one from before what it shows asks `inputBegan()` of
  `@rouge-kit/react/platform` (not among what an app imports): when the pointer or the key went down,
  and whether it is a held key that came again; nothing for a press that no device made. The time is when
  the program read it, as Linux's window events carry none here. So the system's question asks the
  compositor before it does anything with a press (`answered`, and `judged` in the feed): it counts only
  if it began half a second or more after the question's surface was put up or uncovered, by the
  compositor's own clock. A press it never saw (assistive technology's, which does not go through it) does
  not count.
- With a screen reader the question is answered by its ordinary keys: Tab, Space, Return and Escape pass the
  compositor as without one. What assistive technology itself asks of the card, a press or the focus,
  changes nothing, and a sentence says which key does it (`assistiveRefusal` on the card's surroundings).
  The sentence is said at each such request, with no limit of its own: whoever is on the accessibility bus
  can have a screen reader speak in any case. While the surface has not the keyboard (a question that
  nobody asked for, and the notice) another sentence names the key that leads to it (below).
- A question that comes without the keyboard is said once, "A question is waiting. Control-Command-N goes to
  it.", and no word of the app's is in it. One that takes the keyboard is read as it does, and not said when it loses it later. One that
  comes back after the lock screen came without the keyboard, and is said.
- All that the card and the notice say is their accessible description, a sentence each, since a screen
  reader leaves out texts of one or two words. First that the last answer was not saved, if so, and what
  there is to warn of; then what is known of the app; and last what is the app's own text, its name and its
  reason, after words that say so. Nothing of ours comes after those: they are heard with no line of their
  own, and could go on as if they were ours.
- In an image whose Flatpak ceiling has no `ask` line nothing is connected and there is no surface.
- The compositor takes no touch input yet. When it does, a touch on the question's surface has to be told
  where a press is (`question_pressed`, desktop/compositor/src/questions.rs), or a yes by touch is refused.

## The question of a link to a development environment

The same piece asks whether an app that tried to run a command may be linked to a development environment
(T2357, D457): `desktop/apps/shell-questions`, `linkQuestion.tsx` and the rules in `linkFlow.ts`.

- The service is the base's (`environments` of `@rouge-kit/system/environments`): the piece follows its
  `requests` file and calls `Requests()` and `List()`. The file is replaced at every change of the links
  too, so its change never means that there is a request.
- It is put on the system's question's surface with the same words to the compositor, so it takes no
  keyboard by itself, is not drawn behind the lock, is reached by Control-Command-N and counts no press of
  the first half second. It waits while a question about permissions or a disk stands.
- "Don't Link" is a no that is kept. Escape and the close button are no answer.
- Starting an app again is a quit order (`link`) and then a start, once its windows are gone.

## The question when memory runs out

The piece that declares `memorySurface` (its piece file: `memory = <the app's id>.<name>`) asks the person
what to end when memory runs out and everything of theirs is paused (T2487): `desktop/apps/shell-questions`,
`memoryQuestion.tsx`. The compositor tells it what is paused and takes its two orders
(`watchPausedMemory`, `orderOfMemory`; desktop/compositor/docs/memory-line.md), and alone judges which press
counts.

- The surface is made with nothing in it as soon as the compositor has the program's first pictures, and its
  size never changes: what is needed when memory runs out is not made then. Made with those pictures, it would
  keep `notifyOnNextCommit` from ever answering for them, which waits until every shell surface that the commit
  changed is on the screen. It is as large as the question and not the screen, whose clear buffer would be 33 MB
  on a 4K screen. The compositor leaves it out of the picture until there is a question, and dims the screen
  under it then.
- The dialog dims nothing itself and leaves room for its shadow (`hasOwnSurface`). Its focus starts at Resume
  (`shouldFocusButtons`), which loses nothing: somebody who types on as it comes up would otherwise press the
  first Force Quit with Space.
- An app that is being ended is told by the feed, never guessed from the press.
- What assistive technology itself asks of a button is no press of the person's, as in the system's question.

## The key to what waits

A question and a notification's banner come by themselves and take no keyboard. Control-Command-N goes to
them (T2431): to the question if one stands, else to the banners. The piece declares `bannerSurface`, the
`name` of the surface that shows notifications as they come; its piece file then says
`banners = <the app's id>.<name>`.

- The compositor gives the surface the keyboard, whatever `keyboard` it asks for, and tells the piece where
  the key went: `watchWaitingKey` of `@rouge-kit/shell-feed` hears `question`, `banner` or `nothing`. Put the
  focus on the first control there; at `nothing` the desktop opens its column.
- Pressed again, the key gives the keyboard back to the window that had it. From a banner or the column it
  goes to what waits first, if something does, and the column goes away. Escape gives it back from a banner.
- Banners stay while their surface has the keyboard, as under the pointer.
- No app is sent the key. Over a full-screen window, and while a surface holds the keyboard for itself, it goes
  where every key goes. On the locked screen it does nothing.
- What the key does to a question is no answer to it: that is a press of its own, as before.

The rules are in desktop/compositor/src/waiting_key.rs.

## Personal setup's line

One piece draws personal setup, over a new person's desktop (`drawsPersonalSetup` in its declaration,
`personal_setup = yes` in its piece file; T2946, desktop/compositor/docs/proposals/personal-setup.md). It has
no feed. It has a line of its own (`ROUGE_SHELL_SETUP`, taken and closed as the feed is), which it only reads,
through `@rouge-kit/shell-menubar/setupLine`:

```tsx
const [displays, setDisplays] = useState<readonly string[]>();
useEffect(() => {
  const { now, stop } = watchDisplays(setDisplays);
  setDisplays(now);
  return stop;
}, []);
useEffect(() => watchLevel(showPill), []);
```

`displays` has every display by name, the main one first: a `<ShellSurface>` for each, the panel on the first.
`watchLevel` gives what the menu bar's pill would show, after a key for that level alone, for `OverlayPill` of
`@rouge-kit/shell-menubar/overlayPill`. Nothing is told while the screen is locked over setup.

## The locked screen

One piece draws what is seen while the screen is locked (`drawsLock` in its declaration, `lock = yes` in
its piece file; T2218): `desktop/apps/lock`. Under it is the compositor's own cover, which is drawn whenever
the piece ends, hangs or has not answered. The password, its check and the opening are the
compositor's alone: the piece is told how many characters are typed, never which, and has no word
that opens the screen. Its `<ShellSurface>`s are one a display, named by the compositor, with
`keyboard="never"`.

It has no feed, but a line of its own (`ROUGE_SHELL_LOCK`, taken and closed as the feed is), whose
words are in desktop/compositor/docs/proposals/lock-line.md. `shellLock()` of
`@rouge-kit/react/platform` gives its number; `desktop/apps/lock/src/lockLine.ts` is the one that reads it.

Each state it is told has to be answered once its pictures are with the compositor:

```tsx
useEffect(() => {
  void surfacesHanded().then(({ isHanded }) => { if (isHanded) sayDrawn(state.number); });
}, [state.number]);
```

Between the states the line says how loud or how bright it is after a key for that (`watchLevel`; T2219). The
pill for it is the menu bar's own, `OverlayPill` of `@rouge-kit/shell-menubar/overlayPill`. It is an event,
which is not answered.

The piece never has the keyboard, so it is told the keys that are for its bar (`watchKeys`; T2219): from Tab at the
password's field on, the arrows, Tab and Return, until a character is typed, which is the password's again and which
it is not told. `useBarKeys` has the bar's stops in Tab's order; an item that is to be reached by the keys goes in
that list. A `Menu` on such a surface takes its keys through `keysTo`, and `hasKeys` draws the ring on its trigger.
The compositor dismisses every popup of the piece, so the menu is drawn in the surface itself (`within`), which is
the display's whole size. What is to be pressed there says `takesPointer`, as everywhere on a surface with
`pointer="regions"`: the bar, the question, and the whole display while a menu is open, so that its rows
take a press, and one beside them closes it and does nothing else.

For a person with several keyboard layouts (T2485) `state.layouts` has their names and which one is on, the bar says
it always, and `askToType` goes to another, by its place. The names come in English (`useLayoutNames`).

What is started there, Sleep, Restart, Shut Down and a saved network and nothing else, it asks the compositor for
(`askToStart`, `askToJoin`), and the state says what became of it (`state.leave`, `state.join`). The names of the
networks are read while their menu is open and no longer (`useKnownNetworks`); the bar's sign needs none
(`network.connection`). Which are offered, and why one with no password is not always: the compositor's
`docs/proposals/lock-and-sign-in.md`, section 8. The desktop's program does it (`watchLeave` and `sayLeaves` of
`@rouge-kit/shell-feed`; `isAtLock` in `desktop/apps/shell-menubar/src/sessionEnd.ts`). At the sign-in screen the compositor
does Restart and Shut Down itself, and there is nothing else to start (T2455). At rest the screen draws no menu,
whatever is pressed late.

`surfacesHanded()` answers when every surface of the program has given the display server the picture
of all that was rendered before the call, seen or not. `presentedIn` waits for a picture to be on the
screen, which one under the cover never is, so it would never answer here.

The renderer can say no of a surface that is there and draws: it does while the surface still waits for the
display server's word to draw again, which with a picture that moves is often (T2556). So `surfacesHanded()`
asks again by itself, 30 ms after a no, until a yes or for 400 ms from the first ask, less than the second the
compositor waits. `isHanded` is false when it is still no then (a surface that is closed or cannot be drawn):
say nothing. An app with no surface is told no at once. Two calls may wait side by side, and the older can be
answered after the newer: say only what is still so (the lock's numbers may come out of order, and the
compositor keeps the highest).

**A picture that is handed over to stand** (T2506). A surface that nobody sees is given no more frames once it has
handed one over, so what moves in that one stays half way, and is the first thing seen again: a menu that had just
begun to leave stood in the lock's first picture in half of the rounds on a busy computer. So a state at rest is set inside
`atRest(() => …)`, which lands what it changes and all that moves already. `instantly` is not enough: it leaves alone
what an earlier change set going, and is for a change that is seen and should not move.

**It comes and goes with the screen** (T2220; `useLockMove.ts`). The compositor moves the desktop and fades this
piece's whole picture over it, by its own clock; what is in the picture grows and blurs here, once the stage is
told. So the piece is drawn whole all the way (`isFadedAround` of `LeavingScreen`), and nothing waits for it. While
the desktop is open its picture at rest is the first one of the way back. Where the screen locks with no move it is
to draw itself in its place, and the compositor shows nothing from before that.

An error that nothing catches ends this piece's process, in a render too, where any other piece stays
with nothing drawn. The cover is seen meanwhile, and the compositor starts the piece again.

**The sign-in screen is the same piece** (T2398), and the only one that a sign-in screen's compositor
starts. A state has four words more there: everybody with an account, who is chosen, the step of a
sign-in and why the last one came to nothing (`signIn` in `lockLine.ts`). A press on a person's picture
says `{"choose": …}`, and the compositor decides. It runs there as a user that is nobody's, so what it
draws has to do without the session bus, the accounts' list of a person, and anything in a home folder:
the people come from the compositor alone, and a person's color from their sign-in name. The accounts'
list is not even asked for there. Two people whose names read the same have their sign-in names beside
them. Of the display only the pictures of people hear the pointer, and the button for Return while it can
be pressed.

A state that is not whole (a word missing or unknown where only some are possible, somebody chosen who is
not in the list, one sign-in name twice, a line without the people once there were some) is left out: it is
not drawn and not answered, so the compositor shows its cover. Of several states that come together only
the newest is read.

**Another person can be asked for from one's own locked screen** (T2316; `between` in `lockLine.ts`),
where the account service offers it: a button beside the bar says `{"choose": null}`. While the change
runs there is no field, and nor is there on a screen that came to the front without being picked. That
one says after a second how the field comes: not at once, as a screen that was picked has none either
until its first picture is seen.

**A question for an administrator stands over the open desktop** (T2380; `question` in `lockLine.ts`): a restart
while somebody else is signed in, another person's network or device forgotten, one's own app data shown. The same
piece draws it (`askedQuestion.tsx`), on one more surface, `question`, on the display that the compositor
names. The compositor reads the password, dims what is behind and says the keys for its buttons as for a bar. The
piece says a press on them: `askForCheck`, `answer(false)`, and `askForAdministrator` for another one of those who
can say yes. The surface is there only while a question is.

**The question whether it is really the person** (T2530, D475) comes the same way, with `app` and `keys` in its
state (`askedQuestion.tsx` draws both). Where `keys` is false, the piece says to click, and only its card takes the
pointer (`pointer="regions"`), so that a press beside it gives the question no keys.

The launcher closes this piece to the person's other programs before the app starts
(`PR_SET_DUMPABLE`, the native `closeToOthers`), and does not start it where that fails.

## What a piece hands its children

A piece is started with descriptors that are its own: its display connection (`WAYLAND_SOCKET`)
and, for a piece that reads it, the feed, or for the one that draws the locked screen, its line.
No program the piece starts (an app it opens, a helper) may hold them or find their numbers (T431). The launcher sees to it first, right after the native
module is loaded (only the app's declaration is read before, a file), in the main thread, before
the app's code or anything else could start a program. Nothing fails open:

- a number is taken only if it is a whole number from 3 to 1048576 that names an open socket.
  What is not is left alone, not closed, with a line: closing a number that is not ours could
  close the runtime's own;
- each descriptor is marked close-on-exec by the native module (`closeOnExec`). Node marks
  inherited descriptors so at its own start today (seen on Linux, T431); the launcher does not
  rely on it. One that cannot be marked is closed, and for the display the start ends with its
  line, since a piece cannot run without it;
- a native module too old to have `closeOnExec` ends the start with one line naming it, while
  either variable is set;
- `ROUGE_SHELL_FEED`, `ROUGE_SHELL_LOCK` and `ROUGE_SHELL_SETUP` are removed from the process's environment, and no such variable is
  in the environment the app's thread starts with, which is what a child gets by default. Before this, a
  child had both variables (seen in `shell-feed`, 2026-12-22), and a child that is itself a
  Wayland client would have taken its own descriptor 3 for its display;
- a feed handed to an app that does not declare `readsShellFeed`, or a line to one without `drawsLock`, is closed, with a line: the
  process does not hold an end it will never read;
- for a piece that draws nothing (`hasSurfaces: false`, the painter) the renderer never connects,
  so the launcher removes `WAYLAND_SOCKET` too and keeps its number; `painter.serve` builds its
  connection from it (the native `painterServe`'s last argument; with none, an older launcher, it
  reads the variable). A piece of that kind that never asks for the painter keeps the descriptor,
  close-on-exec and unnamed.

A limit: where an app with surfaces runs in the main thread (`KIT_THREAD=interface`,
`--single`), `WAYLAND_SOCKET` stays in the environment until the renderer's connection is made
(the Wayland library removes it then), because the renderer reads it there; a child started
before that names it, though it does not hold the descriptor. The default model, a worker, has
no such window, and no piece on the image runs otherwise. So a piece that runs in the main thread
must not start a program before its surface is shown. `shell-feed` checks the default model and
the painter's.

## The app's id

Declared once, in the `kit` section of the app's `package.json`:

```json
{
  "name": "@rouge-apps/dock",
  "kit": { "id": "com.rougeos.Dock", "name": "Dock", "hasWindow": false }
}
```

- **`id`**: reverse-DNS, as Flatpak requires of an application id and as a compositor matches a
  window to its desktop file. `kit-react build` refuses an id Flatpak would refuse (at most 255
  characters; at least three elements separated by dots; each of letters, digits, `_` and `-`, not
  empty and not starting with a digit; `-` only in the last element). Our own apps' ids are under
  one namespace, `com.rougeos`, written in one place (`APP_ID_NAMESPACE` in
  `packages/cli/node/declaration.mjs`); an id outside it is said in a warning, not refused.
- **How it reaches the window**: `kit-react start` and `dev` read the declaration and give the id
  to the native module (`KIT_APP_ID`), which gives it to the renderer before anything opens: it is
  the window's Wayland app id, and the first part of its shell surfaces' names. Dev mode appends
  `.Devel`, so that a development copy is never taken for the installed app.
- **`name`**: the app's name as people read it, and the window's title unless `KIT_TITLE` says
  otherwise.
- **`summary`**, **`description`**, **`icon`**: one line that says what the app does, a few
  sentences for its page in a store, and the path of its icon in the app's folder, one square SVG
  drawing. A package needs all three (`kit-react package`,
  [making-an-app.md](making-an-app.md#packaging-it)); nothing else reads them yet.
- **`hasWindow`**: `false` for a piece of the desktop; the default is `true`.
- **`minSize`**: for an app with a window, the smallest its window may be made, `[width, height]`
  in points, two whole numbers from 1 to 10000 (`"minSize": [840, 420]`). `kit-react start` and
  `dev` hand it to the window, which states it to the platform. Without it, kit's default minimum,
  420 by 400 (`DEFAULT_MIN_SIZE` in `crates/core/src/backend.rs`), lowered on each axis to the
  size the window opens at: a smaller window opens as asked and cannot be made smaller than it
  opened. Kit always states a minimum, so no renderer's own default decides it. A person's resize
  is the compositor's, held to that minimum; a compositor's own command (sway's `resize set`) is
  not held by any window's minimum, and an app has no call to resize its own window. It is a fact
  about the app's layout, so it is declared here, never on a command line.
  - **A window can give a minimum of its own**, over this one: `<Window minSize={{ width, height }}>`
    (T439; [app-structure.md](app-structure.md), "The smallest a window may be"). It may change while
    the window is open.
  - **A size the app asks is held to the minimum too**, on Linux and on macOS: one asked below it
    (the inspect interface's `resize`, which the agent canvas fits its window with) is given the
    minimum on that axis. The `resize` answer is the size the window was given, and the app's log
    says it: `kit: the window was asked to be 528x288 points and was given 528x400, its minimum
    size 420x400`.
- **`size`**: for an app with a window, the size its window first opens at, `[width, height]` in
  points, two whole numbers from 1 to 10000, at least `minSize` on each side (`"size": [980,
  600]`; T561). It is the window's first size, not a fixed one: the person resizes the window, and
  an app that keeps its window's last size in its database restores it over this one (D501,
  docs/app-structure.md). Without it, kit's 1000 by 760. `--size WxH` on `kit-react start` or
  `dev` goes over it, for development.
- **`titleBar`**: for an app with a window, `"shown"` (the default) or `"hidden"`: the window
  opens without the platform's title bar and the app draws its own (docs/protocol.md, "The
  window's title bar"). `--title-bar` goes over it, for development.
- Every way of starting an app reads them, as it reads `minSize`: `kit-react start` and `dev`,
  the unit and the desktop entry the image ships (which carry no window flag), a start by the
  session bus, and a window a kept app opens again (docs/app-structure.md, "An app that runs
  without a window").
- **`readsShellFeed`**: with `hasWindow` false, `true` for a piece that reads the compositor's
  feed ("The compositor's feed", above). The default is `false`.
- **`takesSystemKeys`**: with `readsShellFeed`, `true` for the one piece told of the system keys
  and of Caps Lock on that feed (the menu bar; above). `kit-react shell-piece` writes
  `keys = system`. The first piece in start order that asks has them; another starts without
  them. The default is `false`.
- **`locksScreen`**: with `readsShellFeed`, `true` for the one piece whose menu locks the screen (the
  menu bar; above). `kit-react shell-piece` writes `may_lock = yes`. The first piece in start order
  that asks has it. The default is `false`.
- **`ordersSessionEnd`**: with `readsShellFeed`, `true` for the one piece that asks the other windows
  to close before a session ends (the menu bar; above). `kit-react shell-piece` writes `ends = yes`. The
  first piece in start order that asks has it. The default is `false`.
- **`showsAppMenus`**: with `readsShellFeed`, `true` for the one piece told where the menus of the
  window in front are (the launcher; above). `kit-react shell-piece` writes `app_menus = yes`. The default is `false`.
- **`restoresApps`**: with `readsShellFeed`, `true` for the one piece that starts the apps of the
  last session again ([restoring-apps.md](proposals/restoring-apps.md)). `kit-react shell-piece`
  writes `restores = yes`. The default is `false`.
- **`readsAppStates`**: with `readsShellFeed`, `true` for the one piece told how each app is
  ("How each app is", above). `kit-react shell-piece` writes `apps = yes`. The first piece in start
  order that asks has it. The default is `false`.
- **`launcherSurface`**: with `readsShellFeed` and an `id`, the name of the piece's surface that is
  the launcher's panel (above). `kit-react shell-piece` writes `launcher = <id>.<name>`. The first
  piece in start order that asks has it. There is none by default.
- **`reservingSurfaces`**: with `hasWindow` false and an `id`, the names of the piece's surfaces that
  keep space from windows (above). `kit-react shell-piece` writes `reserves = yes` and
  `zones = <id>.<name> …`. A surface that is not always shown, or does not always reserve, is not
  named: it would hold every session's start to its bound, 2 seconds. There are none by default.
- **`hasSurfaces`**: with `hasWindow` false, `false` for a piece that draws nothing on screen (the
  desktop's painter, [painter.md](painter.md)): `kit-react start` runs its script with no drawing
  loop, so that the connection the shell hands it stays the script's own. The default is `true`.
- **On macOS** nothing is set: an app run by `node` has no bundle.

## Limits today

Each is a present limit of what is built, not a principle:

- **An app with a window cannot open shell surfaces.** On our desktop such an app would not be
  offered them anyway (only the shell's processes are), and no piece of the desktop needs both yet.
- **The surface is drawn on the GPU** on Linux, as the renderer draws its surfaces; where the GPU
  is a software one it is Vulkan on llvmpipe, not the renderer's CPU painter. Measured with the
  desktop's background (`desktop/apps/shell-background`) on our image in a virtual machine (aarch64,
  1280x800, our compositor on pixman; T242, 2026-12-19): shown 829 ms after the compositor's ready
  (271 ms after a kill, when started again), 291 MB resident (peak 318 MB), idle 20 ms of CPU in
  10 s and no frame. The memory is the cost to cut: a painter on the CPU for surfaces is the
  candidate, measured against this.
- **The exit with 69 is not checked in CI**: sway offers layer surfaces to every client, and our
  compositor is not in the job yet. It was seen by hand against our compositor (an ordinary client
  exits 69 with its reason line; a shell process is shown), and the path is a unit test of
  `crates/backend-rune`. The renderer prints a line of its own before ours.
- **No `first-frame` event** is printed for a shell app yet, and the app's own code cannot see
  `shown`; a test waits on the inspect interface's `shown`.

## Checks

- `crates/core`: the element on the wire, its props and defaults, the space it reserves from its
  thickness, a reserving surface with no thickness left out with its line, its name, and the
  tree's refusal of a surface below the top (`cargo test -p kit-core`).
- `packages/components/test/session_start.py`, the behaviour part `session-start` (second shard,
  against our compositor): the development strip's first commit, with no buffer, holds its zone,
  and the usable area shrank before its first frame was presented. Then an app opens a window by
  itself, and the strip names it until the window is gone (T511). Last, the desktop's program: the
  session's start waits for the space of each surface that its declaration names (T780).
- `packages/components/test/several_surfaces.py`, the behaviour part `several-surfaces` (second
  shard), under headless sway: a background, a bar, a dock, a panel and an overlay of one program,
  each at its place with its own pointer and keyboard; one that goes and another that comes while
  nothing of the rest is built again; a bar replaced by one of its name that never leaves the
  screen; two of one name; a new name and a changed keyboard; a second display, named before it is
  there, with a scale of its own, and gone again; and the longest wait between two frames of one
  surface while another is updated. Two and five of them under our compositor too, by its own
  picture, where the rest draw no frame either.
- `packages/react/test/surfaces.test.mjs`: the scale and the keys of one surface reach the components
  in it only.
- `packages/cli/test/declaration.test.mjs`: the id's rules, the namespace, what the launcher sets.
- `packages/components/test/shell_feed.py`, the behaviour part `shell-feed`, under headless sway:
  a piece started as the compositor starts it, with an inheritable display connection and feed,
  once declaring `readsShellFeed` and once not. A child it starts, as the app starts and once its
  surface is shown, holds neither descriptor and has neither variable; the piece holds them
  close-on-exec; only the piece that declares it reads the feed's lines through `shellFeed()`, and
  the other one no longer holds the feed. The same of the locked screen's line, for a piece that
  declares `drawsLock` and one that does not. A piece that draws nothing: its children, before and
  after it asks to serve as the painter, have neither; it connects from the descriptor the
  launcher kept (refused under sway at the painter's interface) and holds it no more after. A
  feed's number that is not a socket is said and left open; a native module without
  `closeOnExec` ends the start with its line.
- `packages/components/test/shell.py`, the behaviour part `shell` (second shard), under headless
  sway: a background under a window; a top bar that reserves its thickness, a tiled window
  starting below it and moving when the bar declares itself thicker; content taller than the
  thickness clipped and said once, the window staying put; a reserving bar with no thickness not
  shown, with its line; an overlay with `pointer="none"` that a press goes
  through; a `whileShown` panel that takes typed keys and gives them back when unmounted; the
  window's app id read back from `swaymsg -t get_tree`; the inspect tree of a shell app; and a
  surface whose first frame is held back 1500 ms (`KIT_SHELL_TEST_SHOW_DELAY_MS`) is `opening`,
  not `shown`, until it is on screen; and the desktop's background (`desktop/apps/shell-background`) as it
  ships, from its own declaration: shown, the display's size, its wallpaper's colors at two corners
  and a window over it. Each check waits for `shown`, bounded, and reads once.
- `packages/components/test/shell_menus.py`, the behaviour part `shell-menus` (second shard, against
  our compositor): menus out of a bar that never takes the keyboard, the list above step by step,
  the bar taken away and the scale changed with a menu open included. The compositor's side is its
  own check's step `bar_menus` (`desktop/compositor/test/headless-check.py`).
- Our compositor (`desktop/compositor`, T241) is not in the `shell` part's job yet: adding it is the
  next step, its cost said first (its build is about a minute on an arm64 runner).
