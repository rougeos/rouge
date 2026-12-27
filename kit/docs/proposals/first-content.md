# A window's first presentation waits for its first content

**State: built** (T590), as `<Window isLoading>`: [app-structure.md](../app-structure.md). The
opening time on a real graphics card is still to be read.

The kit coordinator ruled on the choices below on 2026-12-23 (marked "ruled").
What was still to be measured then is marked so.

## The problem

An app's window is first presented with nothing in it, and its content follows a frame later. The
apps side measured it in Files (their T589, 2026-12-23): 12 interleaved starts a case, on Linux
arm64 under a compositor with the CPU painter. The first presented frame held an empty list in 11
of 12 starts on main, and in 12 of 12 with Files' new opening code. The complete rows came 44 to 46
ms later (median), and 52 ms at most. An earlier series on main found 36.5 to 85.7 ms, median 67.6.
A reopen in a running Files showed its rows in its first presentation 36 times of 36: the blank
frame comes only with a start.

The owner's rule for Files is that it opens instantly (2026-12-16). A window that flashes empty
reads as slower than one that appears with its content.

It is the framework's to fix, not Files'. The window's first frame is drawn at the first commit,
and an app whose content is read asynchronously (a folder's entries) commits it later. The apps
side also found that claiming the window before the launch is handled does not, by itself,
guarantee content.

## What happens today (read, not measured)

- A visible start's window is made with the process (`crates/backend-rune/src/lib.rs`: `App::new`,
  not windowless). Its first frame is drawn and presented at the first commit, whatever the tree
  holds then.
- A live query answers at once: `useLiveQuery` is `useSyncExternalStore` over a synchronous
  `current` (`packages/live-query`). An app whose first content is its database has it at its first
  commit.
- A folder's entries are read asynchronously, so Files' first commit is an empty list.
- The reconciler already waits for the app's first `<Window>` before it shows or hides the window a
  visible start made (`syncWindow`, `hasClaimed`, T569).

## What "has content" means

Three ways were looked at:

1. **React's own notion.** The first presentation waits for the first commit in which the
   `<Window>` is claimed and no Suspense boundary under it shows its fallback.
2. **A sign from the app**, on the window: `<Window isLoading={…}>`.
3. **Quiet after the first commit.** The window is presented once the JavaScript thread has been
   idle for some time after the first commit. Apps need to say nothing, but it is a guess: every app
   is held, and an app whose content needs two commits is still wrong.

**Ruled: 2 is built first, `<Window isLoading>`.** It is the smallest piece that lets Files open with
its rows. It is explicit and can be checked, and a wrong use is bounded: a sign that is never
cleared costs the bound, and a forgotten one costs today's blank frame.

- No hook of ours is added. The app's own component passes its controller hook's state:
  `<Window isLoading={folder.isLoading} onClose={…}>`. The controller hook (D209,
  [app-structure.md](../app-structure.md)) says whether its first result has come, as it already
  does for its own UI.
- A `<Window>` with no `isLoading` is shown at its first commit, as today (ruled). No app is held that
  did not ask.
- `isLoading` is for the first content only (ruled). Once the window has been shown, a later `true`
  does not hide it. A check proves this.

**Option 1 is not built now (ruled).** It changes how apps are told to load data: today that is
controller hooks and live queries (D209), not `use(promise)`. That pattern must first be agreed
with the apps coordinator and shown to the owner as developer experience. It may come as a second
step. The reconciler would know that a boundary under the window shows its fallback from its own
host operations. A Suspense boundary that suspends on a mount commits its fallback in place of its
children, and React hides already-mounted children with `hideInstance`. Both pass through the host
config the reconciler implements. The window's claim would count the fallbacks shown under it, and
the gate below would wait while the count is not zero. Nothing of this is built.

## The bound

**Ruled: 150 ms from the window's first commit**, one constant, counted once. That is about one
and a half times the slowest gap measured (94 ms), and well under the point where opening feels
slow. At the bound the window is shown with what it has: its loading state, as the app draws it.
A launch, or another commit during the hold, never moves the bound.

## Where the gate is

Two places were looked at:

- **a. Draw, but do not present, until released.** The window, its surface and the painter's
  setup are made at the start, as today, but nothing is presented until the release. A Wayland
  window is mapped at its first buffer; on macOS the window is ordered in at the release. It needs
  a patch to the renderer on our fork.
- **b. The window is opened when it is released.** This is the path an app that runs without a
  window already takes: the backend's `window` request and the renderer's `App::open`. No patch is
  needed, but the surface and the painter's setup come after the content, not beside it.

The coordinator ruled b first, to be measured, and a only if b failed. **b was measured, and
failed on the GPU painter.** Remote job 20261223-045333-2944: 12 interleaved starts a case, the
fixture reading its rows 100 ms after its first render, times from the backend's start, medians:

| Painter | Today: rows first presented | With b: rows first presented (its first frame) | b's cost |
| --- | --- | --- | --- |
| CPU | 132 to 134 ms (after a frame of nothing at 6 to 14 ms, then one of loading) | 136.8 ms | 3 to 5 ms |
| GPU (lavapipe, in the container) | 157 to 166 ms (loading first at 96 to 102 ms) | 224 ms (max 234) | 60 to 67 ms |

b moves the GPU painter's setup behind the content.

**Ruled: a** (the kit coordinator, 2026-12-23), not b nor a middle way (a GPU device made at a
windowless start). The coordinator's reasons:

- A real GPU's device and pipeline setup is not known to be cheaper than the software one's.
- a keeps one path for every app, with the setup beside the JavaScript start, as today.
- It removes the CPU painter's frame of nothing before the first commit, which a person can see.
  That frame was measured on every start, 12 of 12 (job 20261223-044826-1db3).

**No entrance animation is added (ruled).** The held window appears as a window does today.

## Gate a: the design

This section was read by the kit coordinator and accepted as the design on 2026-12-23. Their five
additions are written in, each marked "(the coordinator's addition)". File references into the renderer are
at the pin, `c1ac1d45`, under `crates/rune-host/src/` unless named otherwise. They were read by
following the code, not by running it.

### Two holds, kept apart

They are kept apart in code and in checks:

1. **Every window holds its first present until the app's first commit**, whether `isLoading` is
   given or not. This is a fault fixed: the frame of nothing. It has its own check, which fails
   first, on both painters.
2. **A window with `isLoading` holds further**: until `isLoading` is false, or until 150 ms from
   the window's first commit, counted once. A later `true` never hides a shown window.

   By the owner's rule, what shows at 150 ms is the app's loading state: UI painted, not blank. An
   app whose loading state is itself an empty window breaks the rule. A line for the review
   checklist is proposed: "A window's loading state (`isLoading`) draws the window's frame and
   what is known (a title, a sidebar, a placeholder), never an empty window."

**The owner's rule** (2026-12-22, word for word): "One thing for the compositor and our own app
framework: I never want to have a window open blank. We need to have UI painted from the first
frame. Of course, for 3rd party apps that slightly out of our control. Though Electron on Mac can
decide to keep a window hidden until the content is ready. I hope the same thing will be possible
for Electron apps on rouge." (A window of another toolkit is T620, not this task.)

**An app that never draws anything** (the owner's answer on T590, 2026-12-23). They were asked what
a start that hangs or crashes before its first content should show. The options were: nothing until
there is content, however long; after 1 s, a frame the framework draws, with its close button; or
after 1 s the empty window, as the one exception.

They chose the first, and added, word for word: "You're right that we need a mechanism to show an
app that hangs in the dock."

- The window stays held until it has content. Our backend gives the renderer no bound (its patch
  also takes one, which nothing of ours uses).
- At 1 s from the window's making, with no first commit, a line goes to the journal naming the
  app: "its window is still held: no first commit".
- **What this leaves open:** until the dock and the bar show an app that is starting or not
  responding, a start that hangs is invisible to the person. That mechanism is not built and is
  not part of this task.

The figures that were gathered for a bound:

- **Measured:** the first commit came about 20 ms after the backend's start in the fixture (the
  first loading frame at 22 ms on the CPU painter).
- **Read:** the renderer already uses 1 s for a window whose first frame does not come
  (`READY_FALLBACK`, `window/surface/win.rs:18`), and 2 s for a launcher panel's hidden first frame
  (`PREPARE_FOR`, `window/state/first_frame.rs:20`).
- **Not measured:** a cold start of Files on the image.

**What the edge costs (the coordinator's addition).** An app whose JavaScript hangs, or whose cold
start is slow, shows nothing until it commits. On main it shows an empty window at once.

**What hold 2 costs after its release (the coordinator's ruling, 2026-12-23).** A window held past
its first commit is drawn when it is released: what the release costs is the time from the release
to the frame on screen.

- **Measured** on the build machine, Mesa's software GL, from the `trace-launch` lines `release`
  and `first-frame` (`bound.*`'s `release_to_first_frame_ms`): CPU painter 2 to 4 ms, GPU painter
  16 to 17 ms, about one frame. The GPU's first-draw setup is not what is paid there: an app that
  never says it is loading reaches its first frame 67 to 73 ms after its first render on the GPU
  painter, as on main, and under hold 2 those ms pass during the hold.
- An earlier estimate of 85 ms (the first render to the first frame, less the 150 ms bound) was
  wrong: the bound counts from the first commit, which comes after the first render.
- The figure that decides is a real GPU's: it is on the laptop trial's list, and `bound.*` reports
  it, measured and not judged on software drivers. If it is over a frame there, one warm-up draw
  while held (the frame drawn once off screen, never presented) comes back with that number. It
  is not built now.

Before this lands, Files' cold first-commit figure on the image is read against the bound: T465's,
or one the OS coordinator gives. If a normal cold start can pass 300 ms, the bound is revisited
rather than shipped as a visible wait.

**What the renderer warms at the start does not hold our first frame up by a refresh** (T1045,
2026-12-23). As its loop starts, the renderer looks for a graphics device and loads the fonts, each
on a thread of its own. In the renderer's bare example that costs the first frame 8 to 11 ms under
our compositor. A window asked for just before the loop runs, for which nothing is warmed, does not
pay it.

Our apps, both ways from one module, under our compositor (headless, drawn by the processor; hosted
runners of 4 processors with no graphics card, 20 starts each way by turns, medians):

| App | arm64: launcher's start to the first frame | without the warming | x86_64: the same | without the warming |
| --- | --- | --- | --- | --- |
| The template | 79.0 ms | 0.8 ms sooner | 74.9 ms | 2.5 ms sooner |
| Tasks | 169.8 ms | 0.7 ms sooner | 168.4 ms | 3.6 ms sooner |
| Files | 169.0 ms | 0.9 ms sooner, within the error | 168.6 ms | 2.3 ms sooner |

- The warming makes the window about 10 ms later, but the window is there at least 35 ms before the
  app's first commit, and waits for it.
- What is left lies before the first commit, which comes that much sooner without the warming. The
  time from it to the frame is the same.
- It is the search for a device: warming only the fonts gave about the same times as warming nothing.
- With T420 that search loads no driver on a machine with no graphics card
  ([backend.md](../backend.md), "What draws a window").
- **Not measured:** a machine with a graphics card, where the driver is another one.

### What is held, on each platform

**Wayland.** The window and its surface are made as today.

- `create_window` commits the surface with no buffer (`crates/rune-window/src/unix/wayland/event_loop.rs:254`).
- The initial configure is acked in its handler (`dispatch.rs:243`). No frame is drawn before it
  (`can_redraw`).
- The painter's setup goes on as today:
  - GPU: the surface configured and the renderer built (`window/host/create/gpu.rs:178-194`);
  - CPU: its buffers and painter (`window/linux/cpu_frame.rs:140-227`).

While the window is held, each frame it would draw is skipped at the frame's gate, with a new reason
(`FrameSkip::Held`):

- **GPU:** no drawable is acquired and nothing is presented. Vulkan's window-system integration
  attaches and commits inside the present, so holding the present means not acquiring.
- **CPU:** no buffer is attached (`platform/cpu_frames/wayland.rs:428`) and no commit is made
  (`:437`).

The first frame is drawn when the hold is released. A frame drawn in advance and kept would hold a
swapchain image and save only its own draw time, a few milliseconds by b's CPU numbers. It is not
worth that on the CPU painter.

**On the GPU painter a first draw can carry setup** (the coordinator's addition). Pipeline setup is
an example: the first pill's cost in T577 was of that kind. So the time from the release to the
frame presented is measured on both painters, as a line of its own. If the GPU painter's is over
one 60 Hz frame (16 ms), I come back with a proposal before building anything: draw the held frames
to nothing, so that their setup is paid during the hold.

What the window system does with a surface that is configured but has no buffer:

- **The protocol (read):** xdg-shell requires the initial configure to be acked before a buffer is
  attached. It sets no deadline for the first buffer. A toplevel with no buffer is not mapped.
- **Our compositor (read):** it keeps such a toplevel in its list of windows that have shown nothing
  (`unmapped`, `desktop/compositor/src/state.rs:176-178`). It places, shows and focuses it at its
  first commit with a buffer (`map_if_ready`, `state.rs:1870`). Nothing is drawn for it before
  then. It sends no ping and has no timeout for an unmapped window.
- **Sway (the checks' compositor):** the checks run under it, so they are the evidence there.
- **No other compositor was read or tried.** The protocol allows a bufferless toplevel, and that is
  enough for the design (the coordinator's addition). The patch's notes say, among its limits, that
  a held window was tried under our compositor and the checks' compositor only.

**macOS.** Today the window is ordered front while it is made, by the window delegate
(`crates/rune-window/src/macos/window_delegate.rs:597-602`), before its first frame. That frame goes
in the same Core Animation transaction (`window/host/create/first_frame.rs:41-78`).

Held, the window is made ordered out. The renderer already has a path for deferring the first show
of a window, for restored state and tabbing (`macos_defers_initial_show`,
`window/host/create/plan.rs:35-41`, then `order_front`, `platform/macos.rs:634-639`). At the release
the window is ordered front in the transaction that carries its first frame, as a launcher panel's
reveal already does (`FirstFrame`, `Prepare` then `Show`, `window/host/stepping.rs:128-170`).

A window ordered out is not on screen and takes no focus. The Dock shows the app as running during
the hold. **Not measured on macOS:** no check runs there but `mac_flick`, and the macOS VM is not
mine to use.

### What is not held (the coordinator's addition)

Each of these is excluded, stated here and checked:

- **A menu's or a tooltip's popup surface.** This is the overlay-surfaces path, on main since
  5e019449 and off by default (build feature `overlay-surfaces`, switch read once in `popups.rs`).
  - Its surfaces are made by the renderer's popup host (`rune::popup::PopupHost`, `PopupSpec`), not
    as windows with window options. The hold is a window option, set by our backend on the app's
    window only, so a popup never has it.
  - Check: `first-content.popup-not-held`. The checks' module is built with the feature, and a menu
    is opened in a window that was released long before. Its first frame must be out within the
    frame after the press (the popups' own trace, `overlay-first-frame path=surface`), as on main.
- **A shell piece's surfaces.** A shell app has no window (`app.windowless()` when `w.shell`,
  `lib.rs`), and its layer surfaces are made by the renderer's layer-shell path. The backend asks
  for no hold there. Check: the shell parts as they are (`shell`, `shell-feed`), whose first-frame
  times must not move.
- **Every off-screen path.** The hold lives in a native window's host: its first-frame state and
  its two frame gates. These paths draw outside it and never see it:
  - the pictures' renderer and `snapshot-mac`, which use the headless stepper
    (`app/headless_stepper`, its own first frame, `is_first_frame`);
  - the canvas's inspect pictures, drawn off-screen by the backend's `picture` path.

  None may wait 1 s or 150 ms a picture. Check: the pictures' and the canvas's suites keep their
  times; and `first-content.offscreen-not-held`, one off-screen picture taken from a started
  fixture whose window is still held, in well under 1 s.

### The renderer patch

The patch adds:

- **A window option:** hold the first present, with a bound (`WindowOptions`,
  `window/spec/options.rs`).
- **A call on the app's handle:** release it. It is a window request applied in the window thread's
  drain (`window/host/lifecycle/drain.rs`), which clears the hold and asks for a frame.
- **A state of the first frame's machine:** held until released or until its bound
  (`window/state/first_frame.rs`, beside `Preparing { until }`). Its deadline is polled where
  `Preparing`'s is (`any_host/turn.rs:316-330`).
- **The two frame gates:** they return a skip while the state holds. GPU: `window/host/draw/frame.rs:44`.
  CPU: `cpu_first/frame_host.rs:52`.
- **The new skip reason:** `FrameSkip::Held`, in `crates/rune-present/src/timing/encoded.rs`. It is
  matched where the others are (the encoded frame's codes, `stall.rs`, the performance monitor).
- **macOS:** the window made ordered out when held, and ordered front at the release.

Its size, estimated from those places: 150 to 250 lines in about ten files. No unit case of the
renderer's is written: its suite is never run here, and a case nobody may run proves nothing (the
coordinator's addition). The state machine's proof is our `first-content` checks, and the patch's
notes say so.

It goes in as a file under `kit/patches/rune/proposed/`, on top of the fork's `c1ac1d45` (the
deferred reply), with a message that names nothing of ours. The kit coordinator reads it, scans
its message and pushes the fork. It lands after T584's step 3, whose pin it builds on.

Its regression check on our side is `first-content.*` (below). It is named beside the patch's notes
in `kit/patches/rune/README.md`, as the other patches' are.

**As built** (the first build, T590): three changes from the above.

- The hold is a setting of the app, `App::hold_first_present(bound)`, beside
  `release_gpu_when_closed`, not a window option: our app's window is the app's, and the setting
  then reaches every window it makes, a kept app's reopened one included.
- macOS lands second, in the same patch (ruled: part of this task). The window is made ordered
  out (`window_plan`) and ordered front at the release with its first frame in the same Core
  Animation transaction (`Host::order_in_released`), as designed. A reveal while held (a launch's
  activate) does not order it in. It is compiled and checked only by the workflow's macOS job:
  `os.mac.first-content.first-shown-holds-content` (`test/first_content_mac.py`) starts the
  fixture with its first render kept back 1.5 s, watches the window server's list every 2 ms
  (`macpointer watch`), and requires the window to come on screen no earlier than its first
  frame's presentation, give or take 100 ms.
- Windows does nothing yet. On X11 a window is mapped at its making, so a held one shows the
  display's background there until released.
- The release marks the window live again (`set_live_visible`). A held frame runs as a covered
  window's, which stops its motion, and on the CPU painter only an uncovering starts it again.
- 18 files, 194 lines added and 12 removed.

### Ours

- **The backend asks every window for the hold** (not a shell piece's surfaces), with no bound.
- **On the first batch applied while the window is open that leaves content in the tree,** the
  backend releases the hold, unless the app's `<Window>` says it is loading. (As built: content,
  not a `<Window>`, since most of our test apps and some apps render no `<Window>`; an app whose
  first render is nothing stays held until it renders something.)
  - **Content** is any node in the tree once the batch is applied: one that draws nothing (an
    empty view) counts (ruled by the kit coordinator).
  - So an app that mounts an empty root and fills it a frame later gets a blank first frame by
    this rule. What covers that case is the review checklist's line on the loading state, not the
    mechanism.
  - The reconciler sends `loading` on the batch when it changes. The claim is made in a layout
    effect, before the commit's batch is flushed, so the batch that carries the window's first
    content also carries its loading state.
  - A loading window is released when a batch says it is no longer loading, or 150 ms after that
    first batch was applied.
  - The timer is in the backend, on the window's thread, so a JavaScript thread that is busy
    cannot stretch it.
- **A window opened later** (an app that runs without a window, `App::open`) is held the same way.
  Its first batch has usually come already, so it is released at once, unless it is loading.
- **Nothing changes for an app's code** that gives no `isLoading`: its window is shown with its
  first commit instead of before it.

### While the window is held (the launches, T584)

- **Activate and opens.** Launch serving has its own thread, and the launch goes to the app's
  JavaScript. Neither waits on the window. A call is answered while the window is held, as it is
  today before a start's first frame.
- **A second launch.** It is delivered to `onLaunch`. It neither releases the hold early nor
  restarts a bound. Its activation token is kept (`launches::keep_token`). It is given to the
  compositor once the window is mapped, at the release, since a token is for a surface that is shown.
- **A close.** The person cannot close a window that is not mapped. `closing` that comes another way
  (a `quit` action, a signal, the session's end) runs as today, within its 200 ms. The window is
  never shown, and nothing waits on the hold.

  No close from the compositor can reach a window that was never mapped: it has no place on
  screen, no title bar and no entry in a window list, and our compositor's test control cannot
  stage one (its `close` looks only among mapped windows). So `quit-during-hold` (ended by a
  signal, nothing presented) covers a close during the hold (the coordinator's ruling).
- **The checks of a window shown before its content.** T569's early-close checks in the `lifetime`
  part close a window the app has not drawn yet. With the hold that cannot happen, but it still can
  on X11 and on Windows. So those cases run with the hold off, through the checks' own variable
  `KIT_TEST_SHOW_BEFORE_CONTENT` (docs/environment.md), named `.unheld`. That variable is not an
  app's choice. An app that wants to show a window before its content is an exception to the
  owner's rule, and the owner's to grant (the coordinator's ruling); no app has asked.
- **A start by the bus** (`--from-bus`) runs none of the app's code before its first launch, as
  today. Its window is made, and held, only when the app starts.

### The checks

Each check fails on main first. It runs on both painters, in the `first-content` part (shard 1,
sway).

- **Hold 1, no frame of nothing:** `first-content.no-empty-frame.*`. An app with no `isLoading`: the
  first presented frame holds its tree. It failed on main 12 of 12 on the CPU painter.
- **Hold 1, however long:** `first-content.first-commit-held.*`. An app whose first render
  waits 3 s: no frame is presented until its first commit, whose frame is the first presented, and
  the journal has the line naming the app at about 1 s.
- **Hold 2:** `first-content.holds.*`, `bound.*`, `stays.*` and `unasked.*`, as they are on the
  branch. `unasked` now asserts that the first presented frame is the loading state, never nothing.
- **The launches during the hold:** `first-content.launch-during-hold`. A second launch during a 2 s
  load is delivered, and a `quit` during it ends the process within its bound.
- **What is not held:** `first-content.popup-not-held` and `first-content.offscreen-not-held`
  (above).
- **The measurement:** the same fixture and method as b's, both painters, against today's numbers,
  with the release to the frame presented as a line of its own. It is not measured on a real GPU
  or on macOS.
