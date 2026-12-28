# An app that outlives its last window, and a launch that reaches it (T486)

**State: built** (T486; accepted by the owner on 2026-12-22, D225). How it works now is in
[app-structure.md](../app-structure.md), "An app that runs without a window" and "Launches".

The owner said
yes to the six leans of section 10, adding that an app ends when its last window closes unless it
shows a status icon (D173). The decision is in `decisions/D225-an-app-may-outlive-its-last-window.md`;
this document stays as the design, with its measurements and the steps of the build.

How claims are marked:

- **(M)** measured for this proposal; the conditions are given with it.
- **(R)** read in a file of ours or of the renderer at our pin; the file is named.
- **(S)** read in a public specification (the freedesktop specifications, the Wayland protocols).
- **(A)** assumed, not checked: each says what would check it.
- **(T512)** seen on our image: the development image of main on the lab PC (x86_64, systemd
  261.5, the session bus a dbus-daemon started with `--systemd-activation`), with a stand-in app,
  by the base system's coordinator in task T512. Not checked on aarch64, nor with a real app of
  ours.

## Why

The apps' coordinator has started the Files app (T117; T483 a watched folder cache, T484 the
first real window, T485 the first frame when no window is open). The owner's requirement for it
(2026-12-17, D91):

> As much as possible we should aim for instant load time when opening a folder. [...] This
> should also be the case when no Files window are visible, so that opening a window is always
> INSTANT.

And, the same day, on D85:

> The "nothing runs unseen" rule doesn't apply to our own system apps, especially the Files app,
> as its such a core part of the DE.

Today an app has one window, in one process. Closing that window ends the process after its
closing handlers (T432, `onClosing` with the reason `closed`, at most 200 ms). A second launch
starts a second process. Nothing lets a running app be asked to open a window. **(R)**
`kit/packages/cli/node/launch.mjs`, `kit/crates/backend-rune/src/closing.rs`.

What Files needs, in its coordinator's order (agentcom, 2026-12-22):

1. the process and its cache survive the last window's close, and a launch reopens a window in
   that process;
2. a launch that opens a given folder in the running app;
3. several windows in one process;
4. started at sign-in, before any launch.

The cache itself is JavaScript in the app's worker, behind a controller with synchronous
snapshots (T483). Its coordinator asked for a comparison of a resident process against a separate
watcher process on three figures: the time to the first correct contents after the last close,
idle memory and processor, and the number of watches.

## In one page

- **An app declares that it runs without a window** (`kit.runsWithoutWindow: true` in its
  `package.json`). Its process then stays when its last window closes. An app that does not
  declare it sees no change at all: no bus name, no new event, the same `onClosing`.
- **The whole process stays**, its JavaScript, its renderer and its cache, with the window's
  drawing parts released. Measured in the container: with two allocator arenas the kept process
  holds 35.5 MB private, about 18 MB more than a bare Node helper (17.0 MB); a cache of 10,000
  entries adds about 18 MB to either. A window comes back in 1.3 to 5.9 ms, against 63 ms for a
  cold start in the container and about 0.8 s for a first start on the image. A helper process
  would save those 18 MB and cost every first window a cold start.
- **A launch reaches the running app over the session bus**, through the freedesktop application
  interface (`Activate`, `Open`, `ActivateAction`). The renderer already serves it. The session
  starts the app on demand through a D-Bus service file and a user unit in `app.slice`, which are
  files of the image (area os). Flatpak apps and other toolkits' apps are launched the same way.
- **What a launch carries:** open or bring forward a window; open these paths; run one action
  the app exports. Restoring a window by its key is reserved for the session (T426).
- **Focus comes only with an activation token** (xdg-activation), minted by our compositor for
  the client that has the person's input. A window that arrives without one opens without the
  keyboard and asks for attention. Our compositor has no such protocol yet and focuses every new
  window when it maps: that is a compositor task.
- **Several windows in one process** are the third step. The smallest build is one window,
  reopened: a launch while the window is open brings it forward or navigates it.
- **A windowless app that crashes** is started again by its unit, windowless, within a limit. One
  that hangs is found by the next launch, which says so with the app's name and offers to end it.

## 1. Staying alive

### What an app says, and where

| | A field of the declaration | A call at run time | Both |
| --- | --- | --- | --- |
| How | `kit.runsWithoutWindow: true` in `package.json` | `keepRunning(true)` from `@rouge-kit/react` | The field says the app may; a call may end it sooner |
| Known before the process starts | Yes: the image's build, the session and the system's background list can read it | No | Yes |
| Cost | One field, read by `kit-react start` (`declaration.mjs`) | A state the backend must change while running | Both |

**Recommendation: the field, and nothing at run time for now.** The session needs to know it
before the process exists: to write the D-Bus service file and the unit (section 4), to start the
app windowless at sign-in if the owner wants that (section 10, Q1), and to tell the system's
background list what to expect (spec 32, section 3.1). A run-time switch is only needed by an app
that stays for a while (a transfer running), which is the status icon's case (D173) and comes
with T108.

Every app with an id is single-instance and owns its id on the session bus (section 4; the owner
said yes to Q5, D225), with the field or without it. An app without the field that is activated
while it is not running starts, opens its window, and ends with its last window, as before; one
with the field stays.

### Who may

Holding the rule is not the framework's job: an app that skips the framework (a plain Node
process, another toolkit) can stay alive anyway. The rule is held by the system (spec 32,
section 3.1): a subject with live processes and no mapped window, after a grace period, is ended
unless it shows a status icon (D173, answer 5) or is one of our own system apps (D85's
refinement). The framework's part:

- It honours the field for any app.
- Our own system apps are, as the OS coordinator proposed (spec 32, section 3.1), the ids the
  image's build writes for apps under `/usr/lib/rouge/apps`. Nothing a person installs can be on
  that list. Which first-party apps are on it is Q2.
- For an app that is not on the list, the field will mean "and shows a status icon while it has
  no window". The status icon is T108's design (Q200, whose icon). This proposal leaves room for
  it and builds nothing of it: when T108 lands, the framework shows the icon for such an app
  itself, so that an app cannot run windowless without it.

What "seen" means for the others, in spec 32's words: "a subject with live processes and no
mapped window". Our kept process stays in its unit in `app.slice`, so it is that subject, found
from the user manager's units and the compositor's window table, as spec 32 has it. Nothing in
this design hides a process from that list.

## 2. Where the state lives

### The options

- **A. The whole process stays,** the window hidden and its renderer kept.
- **B. The whole process stays, the window's drawing parts released:** the GPU device, the
  swap chain and the renderer's caches for the window. The renderer has this as one call,
  `App::release_gpu_when_closed` **(R)** `rune-host/src/app/run.rs`.
- **C. A helper process holds the cache;** the UI process ends with its window, and each new
  window is a new UI process that asks the helper for the listing.
- **C'. A desktop service holds the folder cache** for Files and for the open and save panels.
  D91 leaves "where the cache lives" open (Q206). The cost is that of C, shared.

### What was measured

**(M)** On the remote build machine, in the workflow's container (Fedora, aarch64, 18 processors),
sway headless at scale 1, the demo app (`kit/apps/demo`) at 800x600, Node 26.15. The windows drew
on the CPU in both painter settings: this container has no GPU path for a window, so B's GPU
release is not measured here. A probe in the backend (two commits on this branch, reverted in
06d7c0b5: `crates/backend-rune/src/t486_probe.rs` and `tests/bench/t486_lifetime.py`) turned on
the renderer's `keep_running` and `release_gpu_when_closed`, closed the window as the compositor
does (`swaymsg kill`), and reopened it through `AppHandle::open`. Runs 20261222-132831-0e20 and
20261222-133655-5409. Private dirty memory is the figure to compare: proportional size (PSS) moves
with what else shares the pages.

| State | Private dirty | PSS | Threads |
| --- | --- | --- | --- |
| Open, idle | 88.9 MB | 141 MB | 30 |
| Last window closed, process kept (A) | 88.0 MB | 139 MB | 18 |
| The same, then `malloc_trim(0)` | 87.9 MB | 139 MB | 18 |
| Closed, GPU released on close (B, CPU path) | 87.5 MB | 163 MB | 18 |
| Open, idle, `MALLOC_ARENA_MAX=2` | 36.6 MB | 89 MB | 30 |
| **Closed, kept, `MALLOC_ARENA_MAX=2`** | **35.5 MB** | **86 MB** | 18 |
| Helper (C): Node, idle | 17.0 MB | 50 MB | 7 |
| Helper (C): Node holding 10,000 entries with their attributes, 100 folders watched | 35.2 MB | 77 MB | 7 |

By kind of mapping, closed and kept: 77.6 MB of anonymous mappings (the C library's per-thread
arenas, as T323 found for a shell piece), 7.2 MB of the main heap, 1.6 MB of the node binary,
0.9 MB of our native module. With two arenas the anonymous mappings fall to 21.6 MB.

Processor while closed: no measurable time over 10 s and no wake-up of our own (the busy watchdog
parks since T416) **(M)**.

| First frame | Median (min to max) |
| --- | --- |
| Reopen in the kept process, request to the first frame drawn (A, 7 reopens) | 1.7 ms (1.3 to 5.7) |
| The same with the GPU released on close (B, CPU path) | 5.2 ms (4.7 to 5.9) |
| The same with two arenas | 2.6 ms (1.7 to 3.6) |
| Cold start in the container, warm disk cache: spawn to the first frame with the app's content (7 starts) | 63 ms (58 to 74) |
| Cold start of a shell piece on our image in a VM, after the compositor's ready (`kit/docs/on-our-image.md`, T242) | 829 ms **(R)** |
| First start on macOS with stale shader libraries (T465) | 5 to 7 s **(R)** |

The reopen reuses the React tree as it was: the probe has no way to ask the app for a fresh
screen. A real reopen mounts the window's content again (section 6), which costs a React render
of one screen: the canvas measured 39 ms for its heaviest entry (1,667 elements) and under two
frames for the median one (`kit/docs/perf-review/2026-12-22.md`) **(R)**. A folder of Files is
far lighter than the heaviest entry. To be measured in the smallest build (section 9).

### On a GPU, and on the image

Not measured here. T323's figures on the lab PC (an Nvidia card, our session) are the estimate
until then **(R)** `tools/task show T323`:

- a shell piece on the GPU: 240 MB PSS, 168 MB private, of which the GPU's user drivers take
  108 MB PSS (most of it the driver's code, file pages the kernel can drop), the driver's system
  memory 12 MB, and 74 MiB of the card's own memory;
- each further piece about 120 MB private;
- two arenas saved about 9 MB on one piece there.

So on a GPU, A keeps a device, its driver's allocations and some card memory for a window nobody
sees. B gives those back, at the price of making the device again on reopen. How to measure it:
the same probe, or the smallest build's own bench (section 9), on the lab PC through the base
system's coordinator (asked through the kit coordinator), reading private dirty, the card's memory
(`nvidia-smi`) and the reopen time with and without B; and the cold start on the image after
sign-in in the VM, as `kit/docs/on-our-image.md` measured the piece.

### What it points to

**Recommendation: B, with two arenas.**

- Against C: with two arenas, C saves about 18 MB (35.5 MB for the kept process without a cache,
  against 17.0 MB for Node alone; the cache costs either the same, about 18 MB for 10,000
  entries). Without two arenas it would save about 71 MB. It costs every first window a cold
  start (63 ms in the container, about 0.8 s on the image after sign-in) plus moving the listing
  from the helper, and it splits Files into two programs. The owner asked for an instant window;
  C cannot give one.
- Against A: B gives back the GPU's share where there is a GPU, which A keeps for a window nobody
  sees. Its reopen costs a few milliseconds more on the CPU path (5.2 against 1.7 ms); on a GPU,
  making a device again costs more, to be measured. If that measure is large, a window held
  closed for a short time (seconds) and released after is the middle way the renderer already
  offers for minimized windows (`release_gpu_when_minimized`).
- Two arenas are a process-wide setting, made at start (`MALLOC_ARENA_MAX`, or `mallopt` before
  the first threads). They cut 52 MB of a kept process and the same of an open one. Their cost to
  frame times is not measured: that measurement belongs with T323's cuts, and the kept app should
  take the setting whatever T323 decides for the others, since it spends most of its life idle.
- C' stays possible later for the open and save panels: nothing here prevents Files from serving
  its cache to them.

What a kept, windowless process can still release, in order of size: the allocator's arenas
(above), the GPU device and the window's surfaces (B), the renderer's glyph and image caches, and
the app's own data for the window (the app's part, told by the window's close, section 6). The
JavaScript heap is small (7 MB in the demo, `kit/docs/perf-review/2026-12-22.md`) and not worth a
collection of its own.

## 3. Several windows in one process

The design is now [several-windows.md](several-windows.md) (T820). It differs from what is written
here in two things: each window has a state of its own over the one tree, not `open_shared_window`,
which draws every window again at each change; and an app gives a window an `id`, not a `key`.

### What it takes

The renderer has it: `Tx::open_shared_window` opens a second native window on the same app
state, with its own view function, retained tree, focus, clocks and accessibility tree; closing it
drops only that window **(R)** `rune-el/src/el/tx/window.rs`. Our framework has one window in
every layer:

- **React** (`packages/react`): one root, which is the window. Proposed: a `<Window>` element.
  An app renders zero or more of them, each with a `key` (the window's opaque key, D501 and
  T423), a title and its size, and an `onClose` for the person's close. Closing a window is the
  app removing its `<Window>`. An app that renders no `<Window>` gets today's implicit one, so
  existing apps are unchanged.
- **The protocol** (`crates/core/src/protocol.rs`): no window in any operation or event. Needed:
  a window's root created and closed, and every event (keys, pointer, focus, close, resize, the
  appearance) carrying its window.
- **Core:** one tree with several roots, one per window, and each window's overlays and focus.
- **The backend:** one renderer window per root (`open_shared_window`), its view built from its
  root; `closing.rs` turns only the last window's close into the process's end, as its own comment
  already says; inspect, the canvas control and the behaviour checks address a window.
- **Commands and the menu bar** (D220): the focused window's scope.

This is the size of a brick of its own, larger than the rest of this proposal together.

### Can the smallest build do without it

Yes: **one window, reopened.** A launch while the window is open brings it forward, or, for
"open this folder", navigates it. What that costs Files:

- no "New Window" until this brick lands. Its coordinator had counted on a second process for it.
  With a single-instance app, a second process means opting one launch out of the single instance:
  a cold start, its own cache (35 MB and more) and its own watches for each window, and a process
  that no later launch reaches. Not recommended: it gives the owner's "same for new window open"
  the cold start the whole design avoids.
- the app's root should already render its window as a `<Window>` with its key, so that several
  windows later are more of the same rather than a rewrite.

**Recommendation:** the smallest build reopens one window; `<Window>`, with at most one at a time,
is its interface; several windows are the next brick, Files' third priority.

## 4. A launch that reaches the running app

### The options

- **D-Bus, the freedesktop application interface** **(S)** (the Desktop Entry specification,
  "D-Bus Activation"): the app owns its id as a name on the session bus and serves
  `org.freedesktop.Application` with `Activate(platform_data)`, `Open(uris, platform_data)` and
  `ActivateAction(name, parameter, platform_data)`. A desktop entry with `DBusActivatable=true`
  says so, and a D-Bus service file lets the bus start the app.
- **A socket of our own** in the runtime folder.
- **The compositor as the broker:** the launcher asks the compositor, which finds or starts the
  app and tells it over a protocol of ours.

What exists: the renderer's `single_instance(id)` does the first two together **(R)**
`rune-shell/src/open_url/instance.rs`, `instance/linux.rs`, `instance/dbus.rs`. The first process
binds `$XDG_RUNTIME_DIR/rune-instance-<id>.sock` (which decides who is first, one launch at a time
under a lock beside it), then owns the id on the session bus and serves the interface. A later
launch connects, hands its arguments and its activation token over, and exits. A process that has
died leaves a socket that refuses the connection and is taken over; one that hangs is taken over
too. A launch that arrives while the first is quitting is held and starts the app again once that
process has let go. `Activate` and `ActivateAction` reach `App::on_reopen` (the action's name is
not passed on today), `Open` reaches `App::on_open_files` for `file://` URIs and
`App::on_open_url` for links. Our build has the renderer's `dbus` feature on **(R)**
`kit/Cargo.toml`.

| | D-Bus application interface | Our socket only | The compositor as broker |
| --- | --- | --- | --- |
| A Flatpak app | The same: a Flatpak app may own its own id and names under it, and no other name **(T512)**; that Flatpak exports its service files is (A) | No: a sandbox's runtime folder holds only its own entries and the bus proxy, not the host's sockets **(T512)**, so the launcher would need to know each sandbox's path | Needs Flatpak apps to speak our protocol: they do not |
| Other toolkits' apps | The same: GTK's and Qt's single-instance apps use this interface (A: GTK's `GApplication` with `G_APPLICATION_HANDLES_OPEN`, Qt with KDBusService) | No | No |
| Who can call it | Any unsandboxed process of the person; a sandboxed one only for names its manifest may talk to (section 4, "Who can call it") | Any process of the person that can reach the folder | Whatever the compositor allows |
| Start on demand | The bus, through a service file that names a systemd user unit | Needs a launcher that tries the socket, then starts the app | The compositor starts processes: it does for shell pieces, not for apps |
| What we build | Little: the renderer serves it; the files are generated | The same, less | A protocol, a broker, and the start of every app moved into the compositor |

**Recommendation: the D-Bus application interface, started on demand by the session through
systemd.** The compositor is not the broker: it would have to know every toolkit, and it would put
the start of apps into the one process that must never wait on one (D86).

**Built (step 2): served by our backend, not by the renderer's `single_instance`**, which drops the
caller and the action's name, so that the caller's checks can be ours and run before any of the
app's code. Who is first is decided by the bus alone: the name is asked for without queueing and
without replacement (`DO_NOT_QUEUE`, never `REPLACE_EXISTING`), and the renderer's socket is not
used. The bus client is the renderer's own, `rune-dbus` (`kit/patches/rune/README.md` lists what
we use of it), in one file of the backend (`crates/backend-rune/src/bus.rs`); the rules are plain
functions in `crates/core/src/launch.rs`, which names no bus library.

Replacing `rune-dbus` would take a client of our own of the same parts (the wire format, the
authentication with descriptor passing, a blocking call, an object served on a thread): it is
5,900 lines without its tests **(R)**, of which this design uses a fifth; or a crate from outside,
a new dependency for the image's review.

### What a launch carries

| A launch | The call | What the app gets |
| --- | --- | --- |
| Open the app (the launcher, the dock, a second `kit-react start`) | `Activate` | "activate": bring its window forward, or open one |
| Open these folders or files | `Open` with `file://` URIs | "open", with the paths |
| One of the app's exported actions ("New Window" when there are several windows) | `ActivateAction` | "action", with its name and its typed input |
| Restore the window with this key (the session, T426) | reserved | "restore", with the key: the app's own opaque text, minted by the app (D501; T423 designs the key and its handoff, not this proposal) |

Each carries the launch's activation token in `platform_data` (`activation-token`), which the
framework uses for the window it shows or raises; the app never sees it.

In `@rouge-kit/react` (the names a developer writes; the Rust interface takes the same names when
it is built, spec 13, section 5):

```ts
// The app's launches, the first included: the paths it was started with, or none.
onLaunch((launch: Launch) => { … }): () => void;

type Launch =
  | { readonly kind: "activate" }
  | { readonly kind: "open"; readonly paths: readonly (string | Buffer)[] }
  | { readonly kind: "action"; readonly name: string; readonly input?: string };
```

Called in a controller's effect, like `onClosing`; the launches that come before the first handler
(the start's own) wait for it. An app whose window is open has it brought forward by the framework
before its handler runs; an app that runs without a window opens it in its handler (its
`<Window>`). An action's input is none or one text, as its declaration says (built: `kit.actions`).
A start by the session with no launch (sign-in, a restart after a crash) gives no launch event:
the app starts windowless and waits.

**What a second launch from a terminal does:** `kit-react start --app DIR [--open PATH ...]` for
an app that is already running hands its launch to the first process on the bus and exits 0, once
it has checked the owner (below, "A name taken first"); a refused or silent owner ends it with 1
and one line. There is no terminal in the product (pillar 6); on development images it is
how the strip and agents start apps.

**On the image, a start from a terminal goes through the unit.** When the image ships the app's
unit and the start is not in that unit's group, it does not ask for the name itself. If the name
is owned, the launch goes to the owner, checked as below (the unit's process gets it, another
program's is refused at once); if not, it asks the user manager to start the unit (`StartUnit`,
mode `replace`), waits for the name to be owned (at most 10 s), and hands its launch to the
owner, checked the same way. A start whose own group cannot be read is refused at once, with a
line that says so: it cannot tell whether it is the unit, and sent through it, it could wait for
itself. So the app on the image always runs in its own unit, however it is started, and two starts
from terminals meet the same process. If the user manager refuses, the start says so with the
unit's name and sends nothing. A developer who runs a build of their own of an app the image ships
runs it with `kit-react dev`, under its `.Devel` id, which has no unit; `--new-instance` is for
tests. **(Built; the image's side is checked by T519's image test, the container has no user
manager.)** A flag `--new-instance`, for development and tests only,
starts a second process beside the first, with no bus name (built: refused for an app that runs
without a window, but in dev mode or under the test harness).

**What the launcher and the dock call:** `Activate` or `Open` on the app's id, on the bus, with a
token they asked the compositor for (section 5); never a process of their own. A second
`kit-react start` costs a Node start (10 to 20 ms on the image, `kit/docs/on-our-image.md`
**(R)**) just to forward; a bus call does not.

### Who can call it, and what they can cause

This section is written to be read by the outside reviewers (`agents/outside-reviews.md`): a
process that any local process can reach goes to both before it merges.

**Who.** The session bus is the person's. Every unsandboxed process of the person can call any
name on it: that is "the person" for our services (D183), the same trust as a launch from the
launcher. A Flatpak app's bus goes through Flatpak's filter: from inside the image tests' app, a
call to another program's name fails (`ServiceUnknown`, the proxy's refusal), and so does asking
for its credentials; the only names it sees are the bus, the two portals and connection ids
**(T512)**. A manifest may widen that (`--talk-name`). A sandboxed app has no reason to call another app directly: it opens files and links
through the portal, whose backend is ours and is unsandboxed.

**What each call can cause, and the bounds the framework keeps** (before the app's code sees it):

| Call | What a caller can cause | Bounds |
| --- | --- | --- |
| `Activate` | The app's window shown or raised. It takes the keyboard only with a valid activation token (section 5) | Requests collapse to the latest (the renderer's window requests already do **(R)** `rune-host/src/app/handle.rs`); at most one window opened per call |
| `Open` | The app shows these paths: Files lists a folder, or shows a file in its folder | Local `file:` URIs only (`file:///path`, `file://localhost/path`; other schemes and hosts refused, unless the app declares them); at most 64 URIs; each names an absolute path of at most 4,096 bytes once its escapes are decoded (a URI as sent at most 16 + 3 × 4,096 bytes); refused: a bad escape (anything but `%` and two hexadecimal digits), an escaped slash or NUL, a raw character a URI must escape (a blank, a control character, `"`, `<`, `>`, `\`, `^`, a backtick, `{`, `|`, `}`), a query or a fragment. Bytes that are not UTF-8 are given to the app as bytes (T663). Raw characters beyond ASCII are taken (an IRI's). The path is passed on **as given**: `.`, `..` and repeated slashes are the file system's to resolve, on the app's thread (`/a/link/../x` is not `/a/x` when `link` is a link); never followed as a command; the app reads a path as data and never runs or opens what it names with another program |
| `ActivateAction` | One action the app's declaration exports, with an input of the declared type | An action not exported is refused; the input is checked against its declared type; no action that deletes, sends, writes or changes a setting may be exported (a review rule for the declaration, like the destructive button's mark, D213) |

**What a caller can never reach this way:** the app's data or database, any command that is not
exported, any permission (identity only ever restricts, D183), the keyboard without a token, and
anything the caller could not have done by launching the app itself.

**Refused callers.** The framework answers only unsandboxed callers: it reads the caller's
process from the bus (`GetConnectionCredentials`, which on the session bus gives `ProcessFD`
beside `ProcessID`, so that a reused number cannot pass **(T512)**) and refuses a sandbox's
process, told two ways, either enough:

- any part of its control group names a Flatpak's scope (`app-flatpak-*.scope`, spec 32,
  section 1.1), or starts with `flatpak-` at all (an older Flatpak's `flatpak-*.scope`, and on
  purpose the host's `flatpak-session-helper.service` and `flatpak-portal.service` too, so that a
  command a sandboxed app runs on the host through the session helper is refused as the
  sandbox's: the side to err on, not to be narrowed to scopes), the group read through the
  process descriptor;
- its root holds `/.flatpak-info` (`/proc/<pid>/root/.flatpak-info`, the file Flatpak puts in
  every sandbox and the portal itself reads), through the same process number, checked again
  against the descriptor once read. A process whose root cannot be read is refused as
  `UnknownCaller`: a host process of the same user has a root that can be read, unless it made
  itself unreadable (not dumpable), and is then refused the same way.
- **an app with a private `/tmp`** (`PrivateTmp=yes`, T657) is in a user namespace that maps its user
  alone, and the kernel lets it read no other process's root. It knows that of itself, from its own
  `/proc/self/uid_map`, read once as it starts (never when `/.flatpak-info` is under its own root: a
  sandbox has the same map). There a caller is refused when it is Flatpak's bus proxy by its
  name (`/proc/<pid>/comm`), and its root is not looked under (T661). So these callers, refused by
  every other app, are taken there, each a process of the person's:
  - one that made itself unreadable (not dumpable);
  - one with file capabilities, or with a group other than the person's own;
  - one that ended after its call and is not reaped yet;
  - one in a root or a mount namespace of its own that does not answer in time, or cannot be read;
  - one in a container that is not Flatpak's and has a `/.flatpak-info` of its own;
  - a Flatpak app that has no scope and was given the whole session bus: it has no proxy, and can
    start any program outside its sandbox anyway.

  The name holds only as long as Flatpak's proxy is called that. Were it renamed, a sandboxed app
  with no scope of its own would be taken. The image's test, with a real sandbox that has no scope,
  is what holds it.

A sandboxed caller's connection is its bus proxy's, a process of Flatpak's that runs inside the
app's own sandbox (T512; `os/docs/service.md`): so the refusal reads the caller's group and root,
never its executable, which is the proxy's and says nothing of the app. A proxy that Flatpak could
not place in a scope of its own still has the sandbox's root. Whether every way Flatpak starts a
process (a sub-sandbox through `flatpak-spawn --sandbox` among them) gives a proxy with that root
is checked on the image **(T519; section 8, base system, item 4)**; the container has no Flatpak.
A process whose group says it is a sandbox's is refused without its root being read; another
user's is refused as `OtherUser` before its root is read, which it would not let us read; a
process whose root cannot be opened (a zombie's, whose file system is gone) is `UnknownCaller`,
never "no such file" **(built; `launches.refused.zombie`)**. A caller refused as unreadable is
asked about again on its next call: only a refusal from what its process was read to be is
remembered. This
restricts and grants nothing, so it fits D183. An app that wants sandboxed apps to reach it opens a portal of
ours, never its bus name.

**A name taken first.** The session bus has no policy for names: any unsandboxed program of the
person can own any free name, so an app's id can be taken by another program before the app
starts **(T512)**. The unit's `BusName=` does not prevent it: it only makes the image's unit fail
to become active. A launch would then be talking to that program: it would get the paths the
person asked to open and the activation token, and could put up a window that looks like the app.
What our launchers do (the launcher, the dock, the forwarding `kit-react start`), before they send
any path or token:

- ask the bus for the name's owner's credentials, take its process descriptor, and read that
  process's control group and root through it, as for a caller;
- refuse a sandbox's process always, the image's unit or not;
- where the image ships the app's unit, compare the owner's group with that unit's group, whole:
  `/user.slice/user-<uid>.slice/user@<uid>.service/app.slice/app-<id>.service`, nothing above or
  below it. Only if they match is the call sent, with its paths and its token;
- if they differ, send nothing, and tell the person that the app could not be opened because
  another program holds its name, naming that program as D88 asks (its unit, or the app a Flatpak
  scope names), with a way to end it; once it is ended, the image's unit is started again.

What it protects against, said exactly: a mistake or a confused program of the person's own (a
development build or a second copy left running with the same id), and a sandboxed app whose own
id is the same as ours (a Flatpak may own its id; it is refused as a sandbox's process, with or
without the image's unit). It is not a defence against a hostile unsandboxed program: that program
is the person as far as our services can tell (D183), can already read every path Files can, and
could place itself in a group named after the app (spec 32, section 1). The trust level stays
"the person's own programs"; the owner's condition that no unauthorized program runs outside a
sandbox (Q170, T276) is what narrows it.

**What these checks cannot enforce**, so that nothing here is claimed beyond them:

1. That the process in the app's unit runs the image's program. The image's folder of units is
   read-only, but the user manager reads the person's own folders first
   (`~/.config/systemd/user`, `$XDG_RUNTIME_DIR/systemd/user`): a program of the person can write
   a unit or a drop-in of the same name, reload, and run in exactly that group, or move itself
   into the group (the person's user manager is delegated its groups). The read-only folder
   decides only whether the check is made, which no program can turn off.
2. That a caller cannot get a new bucket of the rate. A program of the person can make groups
   (`systemd-run --user`) or move its process between calls, since the group is read at each
   call. The bound for all callers together (50 calls a second, the table of callers so held to
   50) and the bound on questions about callers (100 a second, item 7) are what hold then.
3. That every sandboxed caller is refused. Only Flatpak is told: another sandbox with access to
   the bus (a Snap, Firejail, bubblewrap on its own, a container) is not. And Flatpak makes its
   scope as a best effort: the sandbox's root (`/.flatpak-info`) is the second sign. Where
   Flatpak's bus proxy runs, and whether its root holds that file, is observed on the image (T519;
   section 8, base system, item 4), not taken from a reading.
4. That a name is not taken first where the image ships no unit for the app (a development
   system, the tests). There the owner must be the same user and not a sandbox's process, and
   nothing more.
5. That a caller cannot make the app read a large message. The bus library reads a whole message
   before it is dispatched, up to the protocol's 128 MiB, and has no setting for less (read in
   `rune-dbus`, `src/connection.rs` and `src/message.rs`); the bus bounds what one connection may
   send (dbus-daemon's session default is the same, dbus-broker's 16 MiB). What the framework
   bounds is what it decodes: no part of a body is decoded before its size is checked against its
   method's bound (`Activate`, its platform data of 16 KiB; `ActivateAction`, a name, one text and
   the platform data; `Open`, 256 URIs at their bound and the platform data); an action's name is
   looked up before its parameter is decoded; and the platform data is decoded only for a call
   that passed every other check, its bound allowing the up to 3 bytes of padding that may come
   before it. A lower bound on reading would be a fork patch of the
   bus library, not made in this step.
6. That a process of the person whose root cannot be read is a caller: one that is not dumpable
   is refused as `UnknownCaller`, and a program with file capabilities is not dumpable. If the
   compositor or a shell piece is ever given a capability (other desktops give theirs one for
   scheduling), every launch from it would be refused. The image test (section 8, base system,
   item 4) checks that a launch from the shell's own process is accepted, so that the day comes
   with a failing test.
7. That a caller cannot hold the thread that serves the app's name for long (T584). A caller in
   our mount namespace whose root is `/` is read from `/proc` alone; any other has its root looked
   under for `/.flatpak-info` on a thread of its own within 200 ms, refused past it, the look left
   to the kernel and counted with the judging of opens: at four stuck, such callers and opens are
   refused at once (`opens.md`). Questions are bounded too: at most 100 about callers a second,
   for all of them (`MAX_QUESTIONS_PER_SECOND`, twice the calls the rate takes, so that callers
   within it never meet it), and each unique name at most one a second: a caller allowed or
   refused for who it is is not asked about again, and one refused because it could not be read
   is refused again for a second without a question. A program of the same person that opens many
   new connections a second can still use up those 100 questions, and honest launches are
   answered `TooFast` meanwhile. The same person can do worse by other means (end the app, take
   its name), which is why this is a limit and not a fault.
8. That the descriptor names the process that sends. `ProcessFD` names the process that
   connected, not one that was handed the socket later. Its group is read at its first call and
   kept with its unique name (T584): a process that moves itself to another group keeps its first
   key for the rate, and a process that hands its open connection to another could as well pass
   that one's calls on itself.
9. That a launch does no more than a start of the app would. It acts on the running app (its
   window, its live state, what it has open), which a process of its own would not reach: the
   rules bound what it may ask, and the app's exported actions what it may do.
10. That a launch is never lost. Only the clean `closing` is kept in step with calls: from its
    start a call is answered `Ending`, and a launch is given to the app under the same lock that
    `closing` sets that under. A call whose question about its caller is still in flight when
    `closing` begins may outlast its 50 ms wait: the caller then gets no answer and is told the
    launch may have reached the app (it did not), and nothing is sent again; the person starts it
    once more. A process killed, or crashing, after a launch was given and before its answer went,
    loses it the same way. One that had crashed before is sent nothing by our launcher: the launch
    goes to the next process ([opens.md](opens.md), "Its limits"; T693).
11. Starts that meet an ending app: a windowless start (the session's, at sign-in) beside an owner
    that is ending asks it nothing and exits, and no process runs until the next launch starts the
    unit again; a call to a starting app's own unique name, during its ask for the name, gets
    `Ending`, and a start on its last try then gives up with its one line.
12. Starts through the unit: on a cold start the unit's own start activates the app, and the
    launch handed to it activates it again, which brings the same window forward (an activate
    twice is one); a unit that fails at once leaves the start waiting its 10 s before it says so.
13. That an exported action does nothing destructive: that is a review rule for the declaration
   (D213), not a check the framework can make. `kit-react start` has no flag for an action, so an
   action is reachable only by a call; an unsandboxed caller could make that call anyway.

**Paths a caller could not read.** An unsandboxed caller is the person and could read any path
Files can; a sandboxed caller is refused. So `Open` lends no reading to anyone. What Files shows
of a path is shown to the person, never answered to the caller.

**Rate.** The renderer queues each request onto the drawing loop and collapses window requests.
Beyond that, at most 10 calls a second from one caller (its control group, so that connecting
again does not reset it) and 50 from all callers together are acted on, the table of callers so
holding at most 50; the rest are answered with the error `com.rougeos.Launch.TooFast`, never dropped
silently **(built; checked by `launches.refused.too-fast` and kit-core's tests)**. A caller refused
for what its process was read to be (`OtherUser`, `Sandboxed`) is remembered by its unique name on
the bus, which the bus never gives to another connection: its next calls are refused without its
process being read again. A caller allowed is remembered the same way, with its group, and one
whose process could not be read is refused again for a second without a question (T584). At most
256 of each, the oldest forgotten first; a name forgotten is asked about again. The app's log gets
at most one line a second for each kind of refusal, the next one saying how many were not
written; text from outside in a line (a group's name, an error's text) has its control characters
escaped (and the line and paragraph separators, and the controls that turn text around) and is
cut to 256 bytes. Every refusal is an error with a short
name under `com.rougeos.Launch.` (`UnknownCaller`, `OtherUser`, `Sandboxed`, `TooFast`, `TooMany`,
`TooLong`, `NotAFile`, `BadPath`, `UnknownAction`, `BadInput`).

**What the rules need of the system.** Control groups v2: a group is read from the unified line of
`/proc/<pid>/cgroup` (`0::`), as written, and a process with none (a system of v1 only) is
`UnknownCaller`. A bus that gives `ProcessFD` (Linux 6.5, with dbus-broker 34 or dbus-daemon
1.16): without it the app owns no name and says so in one line at its start, or does not start when
that start is its unit's (T714). A path that is
not UTF-8 is given to the app as its bytes (T663).

**On the image, said exactly.** The forwarding start compares the owner with the unit only when the
image ships the app's unit: when `/usr/lib/systemd/user/app-<id>.service` exists. That folder is
part of the image's read-only system, so no program of the person can add or remove the file, and
no variable of the environment decides whether the check is made (what the check then cannot tell
is item 1 above). Elsewhere (a development system, the tests' container) the owner
must be the same user, and nothing more.

### Starting on demand, and races

The image ships, for each app that runs without a window (generated by the build from the
declaration, as `kit-react shell-piece` writes a piece's file **(R)** `packages/cli/node/piece.mjs`):

```ini
# /usr/share/applications/com.rougeos.Files.desktop (excerpt)
[Desktop Entry]
Exec=/usr/bin/kit-react start --app /usr/lib/rouge/apps/files --bundle ... --files %F
DBusActivatable=true   # Files alone, for its kit.opensWithin (below)
X-Rouge-OnBus=true

# /usr/share/dbus-1/services/com.rougeos.Files.service
[D-BUS Service]
Name=com.rougeos.Files
Exec=/bin/false
SystemdService=app-com.rougeos.Files.service

# /usr/lib/systemd/user/app-com.rougeos.Files.service
[Service]
Type=dbus
BusName=com.rougeos.Files
Slice=app.slice
ExecStart=/usr/bin/kit-react start --app /usr/lib/rouge/apps/files --windowless
# Only for an app that runs without a window: after a crash, 1 s, then longer each time, to 30 s.
Restart=on-failure
RestartSec=1
RestartSteps=5
RestartMaxDelaySec=30s
# Each time it stops: tells the launches that wait for a start that failed (T714).
ExecStopPost=-/usr/bin/kit-react did-not-start com.rougeos.Files
TimeoutStopSec=5
[Unit]
StartLimitIntervalSec=0
# Only for an app that runs without a window: follows the graphical session (T574).
After=graphical-session.target
PartOf=graphical-session.target
```

The entry does not say `DBusActivatable=true` (T1315, 2026-12-24). That line tells a standard
launcher to call the bus itself, and one that ends as soon as it has sent the call (`gio launch`, or
any program that launches through GIO and quits) is gone before the app can ask the bus who called,
so it was refused: a launcher that ends at once cannot be identified, and the rule that an unknown
caller is refused stays strict. Such a launcher now runs `Exec`, our own start, which stays until it has its
answer. The rule about callers is as it was. Our own launcher calls the bus, by `X-Rouge-OnBus`. From
the call to the window's first frame, by `Exec`: 36 ms where the app runs and 117 ms where it does
not, against 9 and 77 ms by the bus (hosted arm64, sway headless, medians of 10, without the image's
launcher script).

One entry does say it: that of an app with `kit.opensWithin`, which is Files (D504: an app that asks
for a folder outside Home gets an error it can explain). So `gio launch` of Files' entry from a
program that ends at once is still refused, a known limit; `xdg-open`, and `gio open` from a
program that waits, open a folder in Home. `xdg-open` does not pass a refusal on, before T1315 or
after: it ends with status 0, the reason on its standard error only.

- The bus asks the user manager to start the unit, so the app runs in `app.slice` in a unit named
  after its id, as spec 32's rule (section 1.1) needs, and not under the bus's own unit: a call
  to the stand-in's name started its unit, whose control group was
  `.../user@1000.service/app.slice/…`, and with `Exec=/bin/false` the bus did not start it by
  itself **(T512)**.
- The unit is `Type=dbus` with `BusName=` the app's id (T579, the kit coordinator, 2026-12-22,
  from the base system's trials on the lab machine). It was `Type=exec` until then, so that the
  manager would not stop the app as it let its name go at the start of `closing`. That left a gap:
  a launch between the release and the exit found the unit still active, nothing started, and
  the bus's start stayed pending two minutes, every launch meanwhile hanging with it. Under
  `Type=dbus` the manager stops the app the moment its name goes and queues the next start
  behind that stop, so the bus holds such a launch for the next process: 20 launches of 20
  answered in the trial. The stop's signal is the closing already under way: its handlers run to
  their end, and the process exits 0 (`closing.rs`). The unit counts as started once the name is
  owned, which the app does before any of its code runs. From the gate's shutting, before the release,
  every call is answered `Ending` at once, nothing of it judged, which the launcher sends again
  (it was refused as refused until T558's second review, 2026-12-22: judging in the drain could
  take 10 s against its bound of 100 ms). A start of the unit that finds its name held by a process outside
  it (a development copy) says so in one line and ends with status 0: a failing status would have
  the manager start it again and again while that copy lives. No session bus, or a control group
  that cannot be read, stay failures: faults that repeat. A start through the unit asks the
  manager again while nobody holds the name, after 200 ms and then after twice as long each time:
  six times in the 10 s it waits (T693).
- No unit has a start limit, `StartLimitIntervalSec=0` (T693, 2026-12-23). It was three starts in
  60 s for an app that runs without a window, and systemd's five in 10 s for the others. The
  manager counts every start, those after a clean end too, and does not tell the bus when it
  refuses one: the bus then holds the call for its own 120 s, and every later call with it. On the
  lab machine, quitting and opening Files four times in a minute left it dead for two minutes. What
  the limit was for is done otherwise:
  - an app that crashes at every start is started again 1 s after the first crash and then later
    and later, 30 s at most (`RestartSteps=5`, `RestartMaxDelaySec=30s`);
  - a click does not wait for that: it has the unit started at once. Measured by the base system on
    the lab machine, in a unit with these values: six clean stops and starts, 39 to 49 ms each; six
    crashes, each followed by a click, 32 to 36 ms each; left alone, one start every 30 s at most.
    This takes systemd 257 or later (the image has 261): 255 leaves the start until the timer;
  - **a good run does not bring the waits back to the short one** (measured in the check below,
    systemd 259). The manager counts its restarts until the unit has been stopped, or
    `reset-failed`: a kept app that crashed five times on Monday and runs well since waits 30 s after
    one crash on Friday, unless it was closed or the person signed out in between. A click still
    starts it at once, so what a person sees is a kept app that stays away for up to half a minute by
    itself. **Proposed, not built:** a kept app that has been up for some minutes tells the manager
    `RESTART_RESET=1` (systemd 258 or later; `NotifyAccess=main` in its unit);
  - an app that is not restarted is started only by a call or by hand, so nothing repeats by itself.
    How often a client whose calls are refused can have it started is bounded by the time a refused
    start stays (`QUIET_FOR`, [opens.md](opens.md)).
- `kit/tests/ci/kept-app.sh` shows the two rules above and the helper beside the next start, in a
  real user manager and on a real session bus: a kept app that dies ten times comes back by itself; a
  press in a 30 s wait has it running within 2 s (about 0.1 s measured); the helper is gone before the
  next start begins. A call that reaches the helper after it has answered the others is told
  `NoReply` as the helper ends (seen in the check, within a few milliseconds of the answers).
- A start that ends before the app owns its name is told to those who wait for it (T714,
  2026-12-23). The bus does not learn of such an end from the user manager, and held the call for
  its 120 s. So the unit runs `kit-react did-not-start` each time it stops (`ExecStopPost=`): it
  takes the name, answers what the bus held with `com.rougeos.Launch.DidNotStart` and the app's id,
  and ends, the name with it. Tried by the base system on the lab machine, with a stand-in that
  only took the name and left: the caller had its answer 44 ms after a start that failed at once,
  43 ms with the program missing, 406 ms after a crash at 0.3 s.
  - It is a try, and no promise. It asks its questions within 2 s, the manager ends it after the
    unit's 5 s (`TimeoutStopSec=`), and a call that reaches it after its last question is told
    `NoReply` by the bus as it ends: not known.
  - It answers only for a run that the manager did not see start, by the times it keeps of the unit.
    After a close or a later crash, a launch that waits is for the start queued behind that stop.
    After an exit with status 0 that the manager calls a success it ends before Node is started: that
    is what an ordinary quit pays.
  - Seen to start is seen to own the name, which is not quite owning it: the manager reads that a
    process ended before it reads that a name changed hands (read in systemd 261's source, not
    measured). An app that dies within moments of owning its name was not seen to start. What waits
    then has asked for the start that failed, like the rest, and is told so.
  - **Open:** whether those times can be read wrongly for such an app is not known until it is
    measured on the image. If they can, the answer in the doubtful case becomes "not known".
  - The manager starts the unit again only once it has ended, so it cannot hold the name against the
    app's next start. That is why it is not a unit of its own (`OnFailure=`), which could. The bus
    may drop the name a moment after the process has ended: a start that finds the name held for a
    process that has ended waits for it, 1 s at most.
  - The app's own unit does not start without its name. It would show its window and be ended by the
    manager, whose start waits for that name, once its time to start was over. It fails at once, and
    those who wait are told. A start that cannot tell whether it is that unit's fails too.
  - A start asked for while it runs is given the failure of the one before (the same trial): right
    for a double click, and why it waits for nothing.
  - A start from a terminal reads the same times and the unit's state, and says at once that the app
    did not start, also when its program could not even begin. It waits 10 s for the name to be
    owned, not counting the time a launch it sent waited for its answer. With no launch of its own
    (`--windowless`), it is a success only when the manager says that the app has started.
- A start whose app fails while its code loads is told too (T714). The app has its name by then, and
  its launch was answered before any of its code had run: the caller was told that all was well,
  and nothing opened. A start by the bus now answers the launches it takes once the app's code has
  loaded, `DidNotStart` if it fails to, and as taken after 10 s; if the process dies, the bus ends
  the call. A start from a terminal waits 12 s for it where it waited 2, and 22 for an open where it
  waited 12, so it also takes that long to say that a stopped app does not answer.
  - The window does not wait for the answer. What it costs, and what is answered when the process
    ends meanwhile, is in [opens.md](opens.md), "When its launches are answered".
- A quit ends the process with 0 and the unit is inactive, not restarted; a stop by the user
  manager (the end of the session, an update) runs `closing` with its reason (section 6).
- The unit has no `@instance`: one process per app. Whether spec 32's naming takes a unit without
  one (`app-<id>.service`) is for the OS coordinator (A: the freedesktop naming allows it for an
  activated service).
- The unit starts the app **windowless**: the window comes from the launch's call, which the bus
  delivers once the app owns its name. The same unit serves sign-in (Q1) and a restart after a
  crash.
- The environment is the user manager's, where the compositor put `WAYLAND_DISPLAY` (spec 34,
  section 3, item 2) **(R)**: the activated unit had `WAYLAND_DISPLAY`, `XDG_CURRENT_DESKTOP`,
  `XDG_SESSION_ID`, `XDG_DATA_HOME` and the bus's address **(T512)**.

Races:

- **Two launches at once:** the bus holds both calls until the name is owned and starts one unit;
  systemd merges the two start jobs. Two `kit-react start` from a terminal meet at the bus: the
  first to ask owns the name, the other finds it owned and forwards **(built; `launches.together`)**.
- **A launch while the app is closing** (a quit, within its 200 ms): the process gives up its bus
  name first thing when `closing` begins, so the next call starts the unit again; systemd starts
  it once the stopping process has gone: a call sent 0.5 s into the stand-in's stop was held and
  answered by a new process 2.5 s later, and a plain start during a stop waited and ended active
  **(T512)**. From the start of `closing`, every call the app reads is answered
  `com.rougeos.Launch.Ending` (the launch did not reach it), checked again just before a launch is
  given to the app, and `closing` waits for the name's release to be confirmed (at most 50 ms of
  its 200). A `kit-react start` asks for the name again only when its call is known not to have
  reached the app (the name had gone, or `Ending`), for at most a second, with one last ask after
  the last wait, and becomes the app **(built; `launches.quitting` and `launches.ending`, without a
  unit)**. A call that had no answer, or whose connection ended after it was sent, may have
  reached the app: the start says so and never sends it again, so that a launch is never given
  twice. A call taken just before `closing` began is the app's, as any launch, and lost with the
  process if the quit was asked first: that is a few milliseconds of the app's own thread. For a kept app, closing the last window is no longer a quit, so
  this race is only on a quit or the end of the session.

## 5. Coming to the front

What exists:

- **The renderer** binds `xdg_activation_v1`, asks a token for its own surface, reads
  `XDG_ACTIVATION_TOKEN` at start, and activates a window with a token handed to it
  (`AppHandle::activate`, a launch's token) **(R)** `rune-window/src/unix/wayland/state.rs`,
  `window/mod.rs`, `rune-host/src/app/handle.rs`.
- **Our compositor** has no activation protocol, and focuses every new window when it maps, so
  any client can take the keyboard and the clipboard by opening a window **(R)**
  `desktop/compositor/README.md`, "Security notes" and "Not in it yet".

What the compositor needs (a compositor task):

1. **The protocol**, `xdg_activation_v1` **(S)**: a client asks a token, giving the serial of an
   input event it was sent and its surface; the compositor gives it one; another client presents
   it with its surface to be activated.
2. **When a token is worth something:** issued for a serial of a key or button press that the
   client received while it had the keyboard, among its recent ones (the rule the compositor
   already keeps for a popup's grab **(R)**); used once; a few seconds old at most; void as soon
   as the person gives input to another client after it was made.
3. **Who mints tokens:** only the compositor. The launcher and the dock are pieces of the shell:
   they ask for one when the person presses an app, like any client with an input serial. An app
   asks for one to hand to another (Files opening a file in another app). The session's relaunch
   after a restart (T426) has no input: its windows open without the keyboard, which is right.
4. **A window that maps without a valid token** opens without the keyboard, above the others or
   behind them as placement decides, and asks for attention: its dock icon is marked (when the
   dock exists) and the window's title shows it. It never takes the keyboard from the window the
   person is typing in (D86). A popup or dialog of the client that has the keyboard is not a new
   window and keeps today's rule.
5. **The change of today's rule** (focus at map) touches every client: a GTK app started from a
   terminal on a development image, with no token, would open without the keyboard. The order is
   the compositor coordinator's to choose; this proposal only needs that our launches carry tokens
   from the day the compositor honours them (Q4).

## 6. Starting and stopping

**Starting.** Two ways, the same unit:

- **On first use** (the default): the first launch starts the app through the bus. The first
  window after sign-in pays a cold start; every one after is warm.
- **At sign-in:** the session starts the unit, windowless, so that even the first window is warm.
  For our system apps only: D85's exemption covers what starts at sign-in, and D173's dialog
  (answer 4) is for the others. It costs the kept process's memory from sign-in on (35.5 MB
  private plus the cache, measured above), and the start's processor time during sign-in, when the
  desktop is coming up (D86). Whether Files does it is Q1.

**Stopping:**

| Why | How | What the app gets |
| --- | --- | --- |
| The person quits it | With a window: its Quit command. Windowless: from the task manager, or the dock's menu when it exists; the session stops its unit | With a window: `onClosing("quit")`. Windowless: `"ended"` (the unit's stop is a signal) |
| Memory runs short | The memory guard (spec 32, section 2.2): an app with no window and no work to lose is the first to end, before any pause and dialog (Q3) | `"ended"` |
| An update | The image's update restarts the machine (bootc). A kept app of another source (a Flatpak updated in place) is restarted windowless by the session after the update (D170's mechanics, Q165) | `"ended"`, then a new start, windowless |
| The session ends | Its unit is stopped with the rest | `"ended"` |

**`onClosing`'s reasons, once "closed" no longer ends the process.** For an app that declares
`runsWithoutWindow`:

- `"closed"` never comes: the last window's close does not end the process. The window's close
  is the `<Window>`'s `onClose` (section 3), where the app retires the window from its open set
  (D501: an explicit close retires it).
- `"quit"` comes when the app is asked to quit while it has a window.
- `"ended"` comes on a signal, as today, whatever the app's windows: a stop of its unit, memory,
  the session's end.
- The window's close also tells the app to let go of what only the window needed: it unmounts
  the window's content, so that a reopened window shows the state the app chooses (Files: the
  folder of the launch, or its default), not the closed window's. The data the cache holds stays.

**An app that does not declare it:** nothing changes. One window, the process ends when it closes
with `"closed"`, no bus name, no `onLaunch` events, a second launch starts a second process.

## 7. When it goes wrong

- **A crash while windowless.** The unit restarts it, windowless, after a second. If it crashes
  again it waits longer each time, 30 s at most, and is never given up (T693: with a limit on its
  starts, a launch past it had no answer for two minutes). A launch starts it at once, or, sent by our
  launcher while its memory is still written out, as soon as that is done. The
  person sees nothing; the next window may be cold. A crash while a window is open: the window
  goes, and the person sees it go, as today; the unit restarts the app windowless, and the window
  comes back only if the person launches it again or the session restores it (T426).
- **A hang of the app's JavaScript.** The bus is served on a thread of the renderer's, not the
  app's, so a launch is still answered: the window opens, drawn by the interface thread, and shows
  the busy state over its last frame (D72; `crates/backend-rune/src/busy.rs`) **(R)**. The
  compositor's "not answering" applies to it as to any window.
- **A hang of the interface thread** (or the whole process): a launch's call is not answered. The
  launcher waits a short time (2 s proposed; a kept app answers in milliseconds), then says that
  the app is not responding, naming it (D88's rule), with a way to end it: the session stops its
  unit (`TimeoutStopSec=5`, then it is killed), and a new launch starts it again. The person is
  never left waiting on the app (D84). Without a launch nobody notices; a systemd watchdog
  (`WatchdogSec=`, pinged from the drawing loop) would, at the cost of a wake-up every few seconds
  in an idle app (D119): not proposed for the smallest build.
- **The desktop always takes priority** (D86): the kept app is in `app.slice` like any app, below
  the session for processor and memory, and paused with the others by the memory guard. Its
  watches are its own (inotify's per-user limits are the person's; Files' budget, Q206).
- **A message that something is in use names the app** (D88): a kept Files must not hold a
  removable volume busy. inotify watches do not keep a volume from being unmounted **(A: the
  kernel removes them with `IN_UNMOUNT`; check in T483)**, but an open folder does: the cache
  reads a folder and closes it, never holds it open while windowless.

## 8. What it asks of others

Each a task to create, in the area named.

**Compositor (area kit, the compositor's coordinator):**

1. `xdg_activation_v1`, with the token rules of section 5 (an input serial, single use, a short
   life, void on later input elsewhere), and the launcher's and the dock's tokens.
2. A new window without a valid token maps without the keyboard and asks for attention; the order
   of the change for other clients is the compositor's (Q4).
3. The compositor's window table per app id, read by the session's background service (spec 32,
   section 3.1): already its own; to agree the interface with the OS coordinator when that service
   is built. Nothing new for this proposal.

**The session (area os, spec 34):**

1. D-Bus activation through systemd: the session bus starts a `SystemdService=` unit in the user
   manager, with the manager's environment. Done: seen on x86_64 in T512 (with the process
   descriptor, the Flatpak filter and a start behind a stop); aarch64 and a real app of ours
   remain.
2. The unit's name for a single-instance app: `app-<id>.service` with no instance, in spec 32's
   naming (section 1.1). Agree or give the name.
3. If the owner says yes to Q1: start the windowless system apps' units at sign-in, after
   `graphical-session.target`, and stop them with the session.
4. The memory guard's order (spec 32, section 2.2): a windowless system app with no work to lose
   is ended before the pause and the dialog, if the owner says yes to Q3.

**The base system (area os):**

1. Ship, for each app that declares `runsWithoutWindow`, the desktop entry with
   `X-Rouge-OnBus=true` (and `DBusActivatable=true` with `kit.opensWithin`), the D-Bus service file and the user unit of section 4, generated by the
   build from the app's declaration (the framework's command writes them; the element installs
   them).
2. The image's list of our own system apps (spec 32, section 3.1), which the session's background
   service reads: the ids of `/usr/lib/rouge/apps`, or the narrower list of Q2.
3. A check in the image's tests: an activated app runs in its unit in `app.slice`, a second
   activation reaches the same process, a Flatpak app's `Activate` works the same way (T091's test
   app), and a sandboxed caller is refused by one of ours.
4. For T519, the sandboxed caller's refusal on each way Flatpak starts a process, since the
   container has no Flatpak. With the image's test app `APP` (T091's), Files running, and the
   app allowed to see the name (an override for the test only):

   ```sh
   flatpak override --user --talk-name=com.rougeos.Files APP
   # The app's own process: its proxy runs in its scope and its sandbox.
   flatpak run --command=gdbus APP call --session --dest com.rougeos.Files \
     --object-path /com/rougeos/Files --method org.freedesktop.Application.Activate {}
   # A sub-sandbox: a proxy of its own, which Flatpak may not put in a scope of its own.
   flatpak run --command=flatpak-spawn APP --sandbox gdbus call --session --dest com.rougeos.Files \
     --object-path /com/rougeos/Files --method org.freedesktop.Application.Activate {}
   # Where each proxy ran: its group, and whether its root holds the sandbox's file.
   for p in $(pgrep -u "$USER" xdg-dbus-proxy); do cat /proc/$p/cgroup; ls /proc/$p/root/.flatpak-info; done
   flatpak override --user --reset APP
   ```

   And from the shell's own process, which is not sandboxed and must be accepted: the launcher's
   open of Files once the launcher calls the bus itself, or meanwhile a `gdbus call` run as a child
   of the strip; then

   ```sh
   journalctl --user -u app-com.rougeos.Files.service -g UnknownCaller --since -1min   # nothing
   for p in $(pgrep -u "$USER" -x rouge-compositor) $(pgrep -u "$USER" -f kit-react); do
     grep -E '^Cap(Prm|Eff)' /proc/$p/status   # all zeros: no capability
   done
   ```

   For a real sandboxed app's own call, the loop above prints where its proxy ran: its group, and
   whether its root holds `/.flatpak-info`. A reading of Flatpak says the proxy runs on the host,
   without that file, so that only its scope tells it: what this prints decides that, and a proxy
   with neither sign is a finding before Files ships.

   Each sandboxed call expects the error `com.rougeos.Launch.Sandboxed`, and Files' log one line for it. A call
   answered otherwise (or `UnknownCaller` for a proxy whose root cannot be read) is a finding for
   the kit coordinator before Files is shipped.

## 9. The smallest build

Steps, each landing on its own, each with its checks. A new behaviour check goes in a part, and
the part in a shard (`kit/docs/ci.md`).

**Step 1. The kept process (kit).**

- `kit.runsWithoutWindow` in the declaration (`declaration.mjs`).
- The backend: `keep_running` and `release_gpu_when_closed` for such an app; the window's close
  becomes the window's own event, not a quit (`closing.rs`); the allocator's two arenas set at
  the start for such an app (in the launcher, before the native module starts its threads).
- `@rouge-kit/react`: `<Window>` with at most one at a time; its `onClose`.
- `kit-react start --windowless`.
- Checks, a part `lifetime` in the behaviour suite: the last window closed leaves the process
  running with no window; a reopen draws the window's content again; `onClosing` gets `"quit"` and
  `"ended"` and never `"closed"`; an app without the field is unchanged (`closing`'s part still
  passes as is); the kept process's private memory under a bound, set from the measure.
- Measured, in the bench (`tests/bench`): reopen to the first frame with the window's content
  (remounted), against a cold start to the same frame; private memory open and kept.

Built on `kit/t486-app-lifetime` **(M)**, measured with `tests/bench/lifetime.py` in the
workflow's container on the remote machine (arm64, CPU painter, the behaviour suite's test app: a
window of 40 rows), ten rounds each:

| From | To the first frame with the content | Median (range) |
| --- | --- | --- |
| a start, the app not declaring the field | its window | 37.0 ms (35.5 to 42.5) |
| a start, the app declaring it (the launcher's one new start for the allocator's pools included) | its window | 51.1 ms (48.4 to 57.4) |
| a start with `--windowless`, opened as soon as it listens | its window | 61.0 ms (54.7 to 66.1) |
| the command, the window closed by the person and the process kept | its window again, the content mounted again | 6.8 ms (6.2 to 10.7) |

Private memory (smaps' Private_Dirty) 34.2 MB with the window open, 32.9 MB kept with none. The
launcher's new start costs about 14 ms of every cold start of such an app; a unit file that sets
`MALLOC_ARENA_MAX=2` itself (step 3) saves it.

Since T522 there is no second start: the script that starts any installed app sets the limit before
Node runs ([environment.md](../environment.md), "The memory pools"), and the units do not name it.

**Step 2. A launch that reaches it (kit).**

- `single_instance(id)` for an app with the field, before the window opens; the renderer's
  `on_reopen`, `on_open_files` and its action handler turned into `onLaunch`; the bounds and the
  caller check of section 4 (in the backend, before the app's code). The renderer passes no action
  name on today: a small patch of our fork, written into `kit/patches/rune/README.md`.
- The name given up at the start of `closing`.
- `kit-react service-files`: writes the desktop entry, the service file and the unit from the
  declaration.
- Checks, a part `launches`: a second `kit-react start` exits 0 and the first shows its window; a
  bus `Activate` and `Open` with a folder reach `onLaunch`; two launches at once give one process;
  a launch during a quit gives a new process after it; a caller in a scope named as a Flatpak's is
  refused; more than 256 URIs, a scheme other than `file`, an action not exported are refused;
  an app without the field owns no name.
- Measured: launch to the first frame with content, warm (`Activate` to a kept app) against cold
  (the same call, the app not running): the figure T485 asks for. In the container first; on the
  image after sign-in and on the lab's GPU through the OS coordinator.

Built on `kit/t486-launch` **(M)**, otherwise than planned above in three things: the interface is
served by our backend on the renderer's bus client, not by `single_instance` (section 4,
"Built"), so no patch of the fork; every app with an id owns its name, with the field or without
(D225, Q5); and the Flatpak caller's refusal is checked by kit-core's unit tests, since the
container cannot make a Flatpak's scope. The part `launches` checks the rest, each refusal by its
error's name.

Launch to the first frame on screen, warm against cold, measured with `tests/bench/launches.py`
on the remote build machine's container (sway, the CPU painter, the part's test app, ten rounds
each) **(M)**:

| From | To the first frame | Median (range) |
| --- | --- | --- |
| `Activate` on the bus to the app running with no window (gdbus's own start included) | its window | 6.7 ms (5.2 to 12.3) |
| A second `kit-react start` of that app, which hands the launch over and ends (a Node start included) | its window | 38.6 ms (37.1 to 55.7) |
| A cold start: no process, `kit-react start` | its window | 53.3 ms (51.2 to 55.6) |

So the launcher and the dock call the bus, never a second start: a call is about eight times
faster than a cold start, and a second start pays a Node start to forward. On a real GPU and on the
image after sign-in, the figures are T485's and the OS coordinator's to take.

Two outside readings were worked on the same branch, each fix after a check seen to fail without
it **(M)**: paths passed as given, decoded exactly, an escaped slash refused; the owner never a
sandbox's process and, with the image's unit, exactly its group; a sandbox told by its root too;
the rate bounded for all callers and in memory; refused callers remembered; one log line a second
for each kind of refusal, its outside text escaped; a body measured before it is decoded; a
process that cannot serve owns no name; `Ending` from the start of `closing`, and a launch sent
again only when it is known not to have reached the app; on the image, a start from a terminal
through the unit; an id whose unit name is over 255 bytes refused. kit-core's `launch` tests are
19, the part `launches` 22 checks.

**Step 3. The image's files (os):** section 8, base system, items 1 and 3. Files is then started on
first use from the launcher on the image.

**Step 4. Activation tokens (compositor):** section 8, compositor, items 1 and 2. Until it lands, a
launch's window takes the keyboard by today's rule.

**Step 5. Several windows (kit):** section 3. Files' third priority.

**Step 6. At sign-in (os),** if the owner says yes to Q1.

T483 to T485 stand on steps 1 and 2: the cache lives in the kept process, a launch with a folder
opens it in the window, the first frame is measured warm against cold. Step 3 puts it on the image.

## 10. Questions that are the owner's

**Q1. Is Files started at sign-in, or on first use?**

1. At sign-in, windowless: even the first window after sign-in is instant. Costs the kept
   process's memory from sign-in (about 36 MB private plus the cache) and a start during sign-in.
2. On first use: the first window after sign-in is a cold start (about 0.8 s on the image, to be
   measured with Files), every later one is instant.

Lean: 1, for Files only, since the owner asked for "always INSTANT".

**Q2. Which of our apps may stay running with no window and no indicator?**

1. Files only, for now, others added by name.
2. Every first-party app shipped in the image.

Lean: 1. The exemption was given for Files as "such a core part of the DE"; Mail or Messages
staying for their sync is a different case, better asked when they need it.

**Q3. When memory runs short, may a windowless system app be ended without asking, before the
pause and the dialog?**

1. Yes: it holds no work (it writes as it goes), and it comes back on the next launch, cold.
2. No: it is listed in the dialog like any app.

Lean: 1.

**Q4. A window that opens without an activation token: what does the person see?**

1. It opens without the keyboard and asks for attention (its dock icon marked, its title showing
   it); it never takes the keyboard from the window the person types in.
2. As today: it takes the keyboard when it maps.

Lean: 1. It also changes what an app of another toolkit started without a token does.

**Q5. Are our apps one process with several windows (as on macOS), and single-instance?**

1. Yes, every app of ours: a second launch reaches the first process.
2. Only the apps that run without a window.

Lean: 1. Each further app process measured 85 to 89 MB PSS (`kit/docs/perf-review/2026-12-22.md`)
**(R)**, so a window per process costs that per window.

**Q6. How does the person quit a windowless Files?**

1. Like Finder: Files has no Quit; closing its windows is enough, and the task manager can end it.
2. Files has Quit like any app.

Lean: 1.

## Sources

- **Ours:** `kit/packages/cli/node/launch.mjs`, `cli.mjs`, `declaration.mjs`, `piece.mjs`;
  `kit/crates/backend-rune/src/lib.rs`, `closing.rs`, `window.rs`, `busy.rs`, `present.rs`;
  `kit/docs/app-structure.md` ("When the process ends"); `kit/docs/perf-review/2026-12-22.md`;
  `kit/docs/on-our-image.md`; `kit/docs/shell-surfaces.md`; `desktop/compositor/README.md`;
  `specs/10-reactive-data.md`, `specs/13-app-framework.md`, `specs/17-first-party-apps.md`,
  `specs/32-guarantees-base-system.md`, `specs/34-session.md`; `os/files/kit-play/rouge-dev-app`;
  decisions D85, D86, D88, D91, D173, D183 (in spec 32), D213, D501; tasks T108, T117, T323, T426,
  T432, T465, T483 to T485.
- **The renderer at our pin** (cb0f6aa1): `rune-host/src/app/run.rs` (`windowless`,
  `keep_running`, `release_gpu_when_closed`, `release_gpu_when_minimized`),
  `rune-host/src/app/handle.rs` (`open`, `show`, `hide`, `activate`, `close`),
  `rune-el/src/el/tx/window.rs` (`open_shared_window`), `rune-shell/src/open_url/instance.rs`
  and `instance/` (single instance, the socket, the bus interface), `rune-window/src/unix/wayland/`
  (xdg-activation).
- **Specifications:** the freedesktop Desktop Entry specification (D-Bus activation and the
  `org.freedesktop.Application` interface); the D-Bus specification (service files,
  `SystemdService=`); the `xdg-activation-v1` Wayland protocol. Read for understanding; no code
  of another project was copied.
