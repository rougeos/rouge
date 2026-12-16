# One shared web engine as the app runtime: an evaluation (Q83)

The owner's question (2026-12-15): "what if Chromium was the runtime. The problem with Electron
apps is that we have a runtime loaded for each app, but if the runtime was loaded just once by the
OS, would the apps be actually fairly fast if they were HTML/React?", with the web platform's
richness as the attraction.

Status: measured on 2026-12-15 in one Linux VM with no GPU, plus desk research. Nothing here is a
decision; the current direction (our own interface over a native renderer, D58) stands unless the
owner decides otherwise.

## The answer, in plain words

**Yes, mostly: once one engine is running, a small web app costs about what our React-on-Rune app
costs, and opens about as fast. What does not go away is the engine's fixed cost and the web's
appetite for memory as the page grows.** On this machine (no GPU, so software compositing):

- **A further small app** (the demo's basics screen) cost 24 to 28 MB in a shared Chromium or a
  minimal Chromium host: its own renderer process, whose code pages are shared with the others.
  That is the range of our stack on Node (21 to 25 MB), about twice QuickJS-ng or pure Rust on
  Rune (9 to 14 MB), and a fifth of a further Electron app (118 to 120 MB).
- **A further app showing 1,000 rows** cost 71 to 84 MB in every shared engine (Chromium, the
  minimal host, WebKitGTK), against 154 to 199 MB as one more Electron app. The DOM is the cost
  there, not the runtime.
- **The engine itself** cost 190 to 290 MB before the first app (Chromium as shipped 380 MB), paid
  once at login. Ten task-list apps came to 1.0 to 1.2 GB in a shared engine, against 1.7 to 2.1 GB
  as ten Electron apps.

**Speed is good where the engine does the work.** With the engine running and the machine quiet, a
new app's window mapped in 13 to 21 ms and painted its content in 58 to 139 ms (median 74) when the
OS asked a running host directly, the range of our stack (53 to 73 ms on Node). Through Chromium's
own launcher it took 153 to 308 ms (median about 200), most of it the launcher starting a second copy
of the browser binary just to hand over the request. With no engine running, the first app took 400
to 900 ms. Under heavy load on the host every start-up figure grew three- to tenfold. Scrolling
10,000 rows and the motion screen ran at 56 to 61 main-thread frames a second on the CPU, at 10 to
38 % of a core. A one-row change in 1,000 rows cost 14 to 58 ms of CPU, against 16.5 to 21 ms for
React on Rune.

**The web platform's richness is real** (text, input methods, every effect in the demo, the
DevTools protocol for agents, the npm ecosystem, media, PDF), and it is the strongest argument for
the idea. **Its costs are on the OS's side**: shipping and tracking Chromium (a build of 8 to 10
hours on a standard CI runner, a new major every two weeks, 100 to 270 security fixes per major),
designing every system API apps need as a privileged bridge, one browser process whose crash takes
every app down, every app moving to each new engine version at its next start, Linux accessibility
that Chromium itself still calls weak, and no native text controls on macOS (D53).

What the numbers settle: per-app memory (a renderer per app is the floor, about 25 MB for a small
app, and it grows with the DOM), the engine's fixed cost, and the start-up of an app into a running
engine. What they do not settle: anything on a real GPU, how real apps' DOMs compare with our
retained tree at equal content (only one content size, 1,000 rows, was compared), and whether the
web platform is worth the OS-side costs. Every successful precedent (webOS TVs, ChromeOS, WebView2, Android WebView)
shares the engine's code and services but gives each app its own renderer process, as measured
here; the ones that put every app in one engine instance (Palm webOS) ran out of memory.

## The comparison

One table, like for like where possible. 800x600 windows, CPU rendering, aarch64. Web apps open on
the 1,000-row task list unless the line says "basics". Our stack's figures are from spec 02,
sections 10.20 to 10.24 and `desktop/bench`, measured the same way in the same kind of machine with
one malloc arena ("best found"); spec 02 does not say which screen its demo app had open for the
memory figures, so set our row against both web rows. Start-up times are from the rounds with the
machine's load average under 5 (1.1 to 3.6); the busy rounds (load 13 to 15) are in
`results/startup.jsonl` and were three to ten times slower for every engine.

| | React on Rune, Node (ours, D59) | React on Rune, QuickJS-ng | Rust on Rune | Xilem | Electron, one per app | Shared Chromium (lean) | Shared minimal engine (Electron host) | Shared WebKitGTK |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Engine, no app (MB) | – | – | – | – | – | 263–286 (as shipped 379–380) | 193 (as shipped 228) | 42–44, before its web and network processes start |
| First app, engine included (MB) | 80–95 | about 40 | 40–52 | 16 | 330 (as shipped 389) | 463–477 | 343–353 | 384–388 |
| Each further app (MB) | 21–25 | 11–13 | 9–14 | 6 | 154–162 (as shipped 191–199) | 71–84 | 75–83 | 80–84 |
| Each further app, basics screen (MB) | (same line as above) | | | | 118–120 | 24–25 | 27–28 | 52–58 |
| First app, basics screen, engine included (MB) | | | | | 289 | 407 | 286 | 343 |
| Ten apps (MB) | about 300 (estimate from the line above) | about 150 (estimate) | about 150 (estimate) | – | 1,749–1,753 (as shipped 2,122–2,140) | 1,087–1,227 | 1,004–1,110 | 1,110–1,118 |
| New app's first frame, engine running (ms, wall) | 53–73 (own process each time) | 31–37 | 25 ms CPU | 31 ms CPU (minimal) | (no shared engine: see next line) | map 151–201, paint 153–308 (median 206) through Chromium's launcher; as shipped 179–304 | map 13–21, paint 58–139 (median 74) over the host's socket | map 7–21, first frame 149–417 (median 185) |
| First app, engine not running (ms, wall, warm / cold) | as above | as above | as above | as above | paint 422 / 462 | 919 / 641 (as shipped 634 / 476) | 399 / 370 | 1,418 / – |
| Idle, one app: CPU / wake-ups per second | 0 % / 2.6–4 | 0 % / 2–4 | 0 % / 2–4 | 0 % / 2 | 0.1 % / 6–10 | 0.1–0.2 % / 11–15 (one outlier 130) | 0.1 % / 7–10 | 1.1–1.3 % / 178–213 |
| One-row change in 1,000 rows (CPU ms) | 16.5–21 | 38 | 5–17 | 99 | 27–58 | 31–48 | 14–33 | not measured |
| Click to frame (ms, median / worst) | 3.4 / 5.3 to new pixels | – | – | – | 12–14 / 22–104 | 9–12 / 19–23 | 10–11 / 18–21 | not measured |
| Continuous animation | about 30 fps on the CPU painter (Rust on Rune, 10.20) | – | – | 54–59 fps, 8–12 ms CPU a frame | 56 fps, 10–18 % CPU | 57–59 fps, 15–19 % CPU | 56–61 fps, 14–21 % CPU | not measured |
| What ships | Node 153 MB + 40 MB addon + 0.2 MB app | 41 MB binary | 37–39 MB | 20 MB | 279 MB runtime per app | 361 MB (Fedora's build), once | 279 MB, once | 123 MB of WebKit libraries + GTK 4 |

Not like for like, and why:

- **Click to frame:** ours is input to new pixels on screen; the web figure is the event's timestamp
  to the end of the main thread's next frame, without compositing and presentation, so it flatters
  the web side. The web clicks also run the counter bar's width spring, a main-thread layout
  animation, so "CPU per click" (25 to 113 ms) mostly measures that animation.
- **Animation:** different scenes. The web figure counts main-thread `requestAnimationFrame`
  callbacks; the loops themselves run on Chromium's compositor thread, and the frames the
  compositor actually presented were not counted (the attempt hung the engine). CPU is the solid
  figure.
- **Ten apps** for our stack is arithmetic on the measured one-app and further-app figures, not a
  measurement.
- Our stack's first-frame figures are for a whole new process; the shared engines' are a window of
  a process already running. The fair comparison for "an app starts" is our 53 to 73 ms against the
  engine-running column.

## What matters most

**For the idea**

- **Launching into a running engine is fast.** A minimal host asked over a socket mapped the window
  in 13 to 21 ms and painted the app in about 60 to 140 ms; the cost is in the app's renderer, not
  in starting a runtime. This is the owner's intuition, and it holds.
- **Sharing removes most of Electron's duplicated cost.** Electron's browser, GPU, network and
  zygote processes are paid once instead of per app: 24 to 28 MB per further small app against
  118 to 120 MB, and 71 to 84 MB against 154 to 199 MB with 1,000 rows. For a small app that is our
  stack's figure on Node.
- **The platform is rich and already agent-ready.** Every effect in the demo worked with standard
  CSS and APIs (springs as `linear()` easing, layout animation with the Web Animations API, View
  Transitions for screens and shared elements, scroll-driven animations, backdrop blur on the CPU),
  and the DevTools protocol gives an accessibility tree, input and screenshots for every app with
  no work by its developer (D51).
- **On the CPU it is smooth enough:** scrolling and the motion screen at 56 to 61 main-thread frames
  a second for 10 to 38 % of a core, with the loops on the compositor thread.

**Against it**

- **Each app's renderer is the floor, and it grows with the page:** about 25 MB for the basics
  screen, 75 to 85 MB with 1,000 task rows in the DOM (a Blink renderer with V8, the DOM and its
  style and layout data). Our stack on Node is 21 to 25 MB per further app; pure Rust on Rune or
  QuickJS 9 to 14 MB. No setting removed the per-app renderer: a renderer-process limit of 1 was
  ignored under site isolation, and turning off the spare renderer changed nothing. Only putting
  same-origin apps in one process (`--process-per-site`) shared renderers (36 to 58 MB per further
  task-list app), at the price of one main thread for all of them.
- **The engine's fixed cost comes first:** 190 to 290 MB with no app, paid at login, for the
  desktop's first app or for a web shell.
- **Non-UI code is extra.** A Node process per app for system access added about 27 MB per further
  app (70 MB for the first); one shared Node service added about 1 MB per app after its first
  70 MB, but is then one process all apps' system access goes through.
- **The OS's work is large and permanent:** building and tracking Chromium, every system API as a
  bridge we design and secure, crash and update behaviour across every app at once, version skew,
  and Linux accessibility and macOS native text (D53) that the engine does not give.

The precedents, the platform's fit against each requirement, the cost of shipping and the middle
path are in the research sections below.

## What was built

- **`demo/`**: the framework demo's screens (basics with a counter and text fields, a task list of
  1,000 rows, a 10,000-row virtual list, a motion screen with springs, layout animation, enter and
  exit, shared-element and screen transitions, loops under a backdrop blur, a scroll-linked header
  and a drag with spring-back) as an ordinary React 19 DOM app with Tailwind 4, built with Vite 8.
  Bundle: 237 KB of JavaScript (74 KB compressed) and 26 KB of CSS. Data comes from an in-page
  stand-in (arrays with live queries) or, for section 4 of the results, from a small Node process
  with SQLite (`node-side/server.mjs`).
- **`electron/`**: the demo as an Electron 45.7 app (`main.cjs`), and **a minimal shared engine on
  Electron** (`host.cjs`): one Electron process started once, which opens each app as a window with
  its own storage partition and a sandboxed renderer when asked over a Unix socket. Electron is used
  there only as a small Chromium embedder without Chrome's browser features; it is the closest
  tractable stand-in for "a content shell or CEF host of our own".
- **The shared Chromium**: Fedora's Chromium 159 (built from source by Fedora, with GTK), one
  browser process started with no window, each app an app-mode window (`--app=URL`) launched the
  way a desktop file launches an installed web app: the same binary hands the request to the
  running browser through its singleton socket and exits. Two configurations: as shipped (telemetry,
  sync, update checks and first-run off) and **lean** (also no component extensions, and software
  compositing without loading Mesa's software OpenGL in the GPU process).
- **WebKitGTK 6.0** (2.54) as a lighter-engine data point: one host process (`bench/webkit_host.py`)
  opening a window per app. It depends on GTK, so it is out under D54; WPE WebKit, which does not,
  is not packaged in Fedora and was not built.
- **`bench/`**: the harness (`bench.py`), its DevTools-protocol bridge (`cdp.mjs`), the run script
  (`all.sh`) and the summary (`summarize.py`). **`results/`**: the raw JSONL and `summary.md`.

## Method

Same machine type and method as [desktop/bench](../bench/README.md): one OrbStack Linux machine
(Fedora 44, aarch64, 9 vCPUs, 16 GB, Apple Silicon host, **no GPU**), one headless sway 1.11
session with the pixman renderer, output 1920x1080, every window floating at 800x600 (the session
script of `desktop/bench`).

- **Memory:** PSS from `/proc/<pid>/smaps_rollup`, summed over every process that belongs to what is
  measured: the browser process, zygotes, GPU process, network and storage services, crash handler
  and every renderer (descendants of the launched process plus any process naming its profile
  folder). For Electron, summed over all running apps. Read 3 s after each app's first contentful
  paint, apps started one after another and left running; the marginal cost of an app is the growth
  of that total. Apps open on the task list (1,000 rows in the DOM) unless noted. "Same" means every
  app is the same origin; "different" gives each app its own origin (`127.0.0.k`), so its own site
  and, with site isolation, its own renderer.
- **Start-up:** wall time from just before `exec` (or, for the Electron host, the request on its
  socket) to sway's window-map event, and to the page's first contentful paint (Chromium's and
  WebKit's own presentation timestamp, reported by the page); CPU summed over the engine's
  processes. **Cold**: the engine's and the app's files dropped from the page cache with
  `posix_fadvise(DONTNEED)` (only those files, so other machines sharing the kernel are untouched;
  pages a running process maps stay cached, which favours the "engine running" cold case).
  "Engine running" launches are repeated five times per round, each into an engine that has already
  opened and closed one window.
- **Idle:** CPU and context switches over 10 s, summed over all threads of all processes.
- **Click to frame:** 30 clicks on the counter's button sent through the DevTools protocol; time
  from the event's own timestamp to the end of the first frame that ran after the handler (the
  frame's main-thread work, not compositing or presentation), plus any event the Event Timing API
  reports at 16 ms or more.
- **One-row change:** 100 renames of one of the first ten tasks in the 1,000-row list, ten per
  second, triggered through the DevTools protocol; CPU over all processes per change, minus the
  cost of the same number of empty protocol calls.
- **Scrolling:** wheel events over the 10,000-row list for 4 s; main-thread frames counted with
  `requestAnimationFrame`, CPU over all processes.
- **Motion:** the motion screen's continuous animations (a spinner, three drifting circles under a
  backdrop blur) for 8 s: CPU over all processes, then main-thread frames per second over 8 s more.
  A frame count from the compositor side (WAYLAND_DEBUG) hung the engine and was dropped.
- **Telemetry:** Chromium ran with background networking, component updates, sync, domain
  reliability, crash upload and metrics off; Electron has none and its crash uploads were off.
- **Load:** the 1-minute load average inside the machine is in every raw record and in the tables.
  The host Mac was shared with other jobs.

**No GPU.** Chromium composited in software in every run (its GPU-feature report: compositing,
rasterisation and WebGL "disabled_software" or off). As shipped, its GPU process still loads Mesa's
software OpenGL through ANGLE, at 90 to 100 MB; the lean and `-sw` variants avoid that
(`--disable-gpu-compositing --use-gl=disabled`; `--disable-gpu` makes Chromium 159 exit on Wayland
with "GPU process isn't usable"). These numbers therefore say what a GPU-less agent desktop (D40)
would pay, and give memory and start-up that a GPU would change only in the GPU process; they say
nothing about frame rates or CPU per frame on real hardware, where rasterisation and compositing
move to the GPU.

## Results

All tables, with ranges over rounds and the load average of each, are in
[results/summary.md](results/summary.md), generated by `bench/summarize.py` from the raw JSONL next
to it. The main ones:

### Memory, task list open (PSS, MB)

| variant | 0 apps | 1 app | 2 apps | 5 apps | 10 apps | each further app (1→2 / 2→5 / 5→10) |
|---|---|---|---|---|---|---|
| Electron, one per app, as shipped | – | 389 | 587–589 | 1,174–1,185 | 2,123–2,140 | 198 / 197 / 190 |
| Electron, one per app, software compositing | – | 330–331 | 490–495 | 977–984 | 1,749–1,754 | 162 / 163 / 154 |
| Shared Chromium as shipped, same origin | 379 | 538–539 | 601–611 | 838–866 | 1,170–1,253 | 67 / 82 / 72 |
| Shared Chromium as shipped, different origins | 380 | 532–545 | 594–610 | 833–876 | 1,165–1,268 | 63 / 84 / 72 |
| Shared Chromium lean, same origin | 263–285 | 465–473 | 546–560 | 779–826 | 1,087–1,227 | 84 / 83 / 71 |
| Shared Chromium lean, different origins | 285–286 | 463–477 | 542–567 | 750–832 | 1,091–1,216 | 84 / 79 / 73 |
| Shared minimal host, same origin | 194 | 346–353 | 424–439 | 656–703 | 1,036–1,079 | 82 / 83 / 76 |
| Shared minimal host, different origins | 193 | 343–353 | 423–440 | 660–703 | 1,004–1,110 | 83 / 83 / 75 |
| Shared WebKitGTK, different origins | 42–44 | 384–388 | 468–471 | 712–716 | 1,110–1,118 | 84 / 82 / 80 |

Where one app's memory goes (lean Chromium): browser process 161, renderers 173 (two: the app's and
the spare kept ready for the next one), GPU process 50, network service 42, zygotes 31, storage
service 11, others 10. In Electron: renderer 126, browser 85 to 106, GPU process 51 to 88 (88 with
Mesa's software OpenGL loaded), network 29 to 34, zygotes 32 to 34. At ten apps the renderers are
750 to 890 MB of the total in every Chromium variant.

### Memory, basics screen open (PSS, MB; one round, load 9.7 to 11.9)

| variant | 0 apps | 1 app | 2 apps | 5 apps | each further app (1→2 / 2→5) |
|---|---|---|---|---|---|
| Electron, one per app, software compositing | – | 289 | 409 | 763 | 120 / 118 |
| Shared Chromium lean, different origins | 283 | 407 | 432 | 504 | 25 / 24 |
| Shared minimal host, different origins | 193 | 286 | 313 | 393 | 28 / 27 |
| Shared WebKitGTK, different origins | 40 | 343 | 400 | 557 | 58 / 52 |

### What the process model does (lean Chromium, task list, one round)

| setting | 0 | 1 | 2 | 5 | 10 apps | each further app | processes at 10 |
|---|---|---|---|---|---|---|---|
| default (site per process, spare renderer) | 285 | 463–477 | 542–567 | 750–832 | 1,091–1,216 | 84 / 79 / 73 | 20 |
| `--process-per-site`, different origins | 285 | 462 | 542 | 773 | 1,092 | 80 / 77 / 64 | 20 |
| `--process-per-site`, same origin | 285 | 463 | 522 | 659 | 840 | 58 / 46 / 36 | 11 |
| `--renderer-process-limit=1` | 286 | 459 | 538 | 781 | 1,138 | 79 / 81 / 71 | 19 |
| no spare renderer | 286 | 460 | 541 | 788 | 1,151 | 81 / 82 / 73 | 19 |
| minimal host with Mesa's OpenGL loaded (as shipped) | 228 | 382 | 471 | 733 | 1,148 | 88 / 87 / 83 | 16 |

- Same-origin windows do not share a renderer by default: each top-level window is its own browsing
  context group and gets its own process. Only process-per-site shares them, and then all those apps
  share one main thread: one app's long task freezes the others.
- The renderer-process limit is not honoured for distinct sites under full site isolation
  (measured: still one renderer per app; that site isolation takes precedence over the limit is an
  inference from this, not checked in Chromium's source).
- The spare renderer costs about 25 MB at one app and nothing measurable later (it is consumed by
  the next launch and replaced).
- Memory pressure was not simulated. Chromium on Linux reacts to the kernel's pressure signals by
  discarding caches and, in Chrome's tab discarding, unloading background tabs; app windows are not
  tabs, so a discarded app would reload (read, not measured).

### Idle (10 s, all processes)

One app: 0.1 to 0.3 % of one core and 6 to 15 context switches a second in every Chromium-based
setup (one lean round showed 130 a second, once); WebKitGTK 1.1 to 1.3 % and 178 to 213. Ten apps:
1.3 to 7.8 % and 46 to 109 a second in every Chromium-based setup (one outlier of 29 % in a lean
round, from a background task not identified). The WebKitGTK ten-app idle figures are negative,
because processes exited during the window; they are discarded.

### Start-up (task list, ms, quiet rounds)

| | to window map | to first contentful paint | CPU (engine + launcher) |
|---|---|---|---|
| Electron app, own runtime, warm / cold | 290 / 407 | 422 / 462 | 890 / 1,100 |
| Chromium lean, engine not running, warm / cold | 711 / 603 | 919 / 641 | 1,920 / 1,320 |
| Chromium lean, engine running, warm (5 launches) | 151–201 | 153–308, median 206 | 339–476 |
| Chromium as shipped, engine running, warm (5) | 163–197 | 179–304, median 184 | 370–442 |
| Minimal host, engine not running, warm / cold | 318 / 333 | 399 / 370 | 780 / 720 |
| Minimal host, engine running, warm (5) | 13–21 | 58–139, median 74 | 260–320 |
| WebKitGTK host, engine not running, warm | 1,202 | 1,418 | 1,550 |
| WebKitGTK host, engine running, warm (5) | 7–21 | 149–417, median 185 (first frame after React's commit; WebKit gives no paint entry) | 490–790 |

- Engine-not-running figures are one sample each in a quiet round; the warm-slower-than-cold
  inversions are noise at n = 1. The busy rounds (load 13 to 15) are in the raw data.
- Through Chromium's own launcher, most of the 150 to 200 ms is the second copy of the 302 MB binary
  starting, finding the singleton socket and handing over (its own CPU: about 150 ms). An OS that
  talks to the running engine directly, as the minimal host does, avoids it.

### Interaction and animation (CPU rendering)

| engine | click to frame, median / worst (ms) | one-row change in 1,000, CPU ms | scrolling 10,000 rows: frames/s, CPU % | motion screen: frames/s, CPU % |
|---|---|---|---|---|
| Electron, software compositing | 11.7–14.1 / 21.7–104 | 27–58 | 55–58, 24–32 % | 56, 10–18 % |
| Shared Chromium lean | 9.4–11.6 / 19.4–23.1 | 31–48 | 57–58, 26–38 % | 57–59, 15–19 % |
| Shared minimal host | 9.8–10.8 / 18.2–21.0 | 14–33 | 55–56, 29–33 % | 56–61, 14–21 % |

Loads 1.3 to 7.7. The virtual list kept about 35 rows in the DOM while scrolling.

### Where the non-UI code runs (shared Chromium lean, task list, PSS MB)

| | 1 app | 2 apps | 5 apps | of which Node at 5 | per further app |
|---|---|---|---|---|---|
| UI only (web APIs, data in the page) | 465 | 544 | 740 | – | 79 / 65 |
| UI + one Node process per app (SQLite, HTTP and server-sent events) | 531 | 636 | 942 | 177 (5 processes) | 105 / 102 |
| UI + one shared Node service for all apps | 531 | 611 | 838 | 74 (1 process) | 80 / 76 |

A Node process with SQLite and the demo's data: 70 MB for the first, about 27 MB for each further
one (shared code pages). The shared service adds about 1 MB per app but is one process, holding
every app's system access, that the OS must isolate per app itself (read: that is how webOS's and
Tizen's service layers work, see the research). A Node process per app is the Electron model's
"main process" again, at a third of its cost.

## What was not measured, and why

- **Anything on a GPU.** The machine has none. GPU compositing and rasterisation would move the
  CPU figures of scrolling and motion to the GPU and add GPU memory; renderer memory is mostly not
  affected.
- **WPE WebKit and Servo**: WPE is not packaged in this distribution and building it was not in the
  time box; Servo's embedding API was read about, not run (see the research). WebKitGTK stands in
  for the WebKit model, with its sandbox off (bubblewrap cannot run in this machine), which
  understates its process count.
- **A CEF or content-shell host of our own**: the Electron host is the stand-in (one browser
  process, no Chrome features, a window per app with its own storage partition and a sandboxed
  renderer). A CEF host should land between it and lean Chromium.
- **Presentation-side latency and frames:** click-to-frame stops at the end of the main thread's
  frame; animation frames are counted on the main thread. Counting presented frames through the
  Wayland protocol log hung the engine.
- **Memory pressure** and what the engine discards under it.
- **Cold start** only evicts the engine's and the app's own files; shared libraries mapped by other
  running processes stay cached.
- **Kit's memory figures** were taken with an unspecified demo screen; the web side was measured on
  two screens to bracket them.
- The lean Chromium kept a DevTools port open (on a random local port) to stay alive with no window;
  a real deployment would use an embedder that owns its lifetime.

## Research

The research part of the brief (precedents, the web platform against our requirements, lighter
engines, the cost of shipping Chromium, security and robustness of one shared engine, the shell as
web content, and the middle path), with sources, is in [RESEARCH.md](RESEARCH.md).

## Addendum: embedding Chromium as the framework's web view (D69, Q84)

Added after D69 (the framework ships a Chromium-based web view; a browser is built on it) and the
owner's choice of off-screen rendering into a texture our renderer composites, with Chrome's
extensions, protected media for Netflix, Chrome's developer tools and engine-driven downloads
required. Desk study, with every claim marked **verified** (with its source) or **inference**.

### What one more web view costs in an engine already running (measured above)

The minimal shared host is the closest measured stand-in for a CEF-style embedder: one Chromium
browser process without Chrome's browser layer, each view its own window with its own storage
partition and a sandboxed renderer. Software compositing, no GPU, windowed (not off-screen).

| | one more web view, small page (basics) | one more web view, 1,000-row page | time to window / to first paint, engine running |
|---|---|---|---|
| Minimal Chromium host | 27–28 MB | 75–83 MB | 13–21 ms / 58–139 ms (median 74) |
| Shared Chromium (full browser) | 24–25 MB | 71–84 MB | 151–201 ms / 153–308 ms (through its launcher) |
| Engine with no view yet | 193 MB (minimal host), 263–286 MB (Chromium) | | first view with the engine not running: 370–920 ms |
| For scale: a further React-on-Rune app on Node / pure Rust on Rune | 21–25 MB / 9–14 MB | | 53–73 ms / 25 ms CPU, a whole new process |

Off-screen rendering would add the texture (about 2 MB per 800x600 frame buffer at 4 bytes a
pixel, times the number of buffers in flight) and, without a shared GPU texture, a copy per frame
on the CPU (inference; not measured).

### The central finding

**Stock CEF cannot give off-screen rendering and Chrome's extension support at the same time.**
Off-screen ("windowless") browsers are always Alloy style; Chrome's extension system, its developer
tools popups and its browser interface are Chrome style only, and Chrome style requires CEF's own
Views windows. Protected media under off-screen rendering is, as far as can be found, limited to
Widevine's software tier, which Netflix serves at 1080p at most. So the owner's requirements (a)
and (c) point away from stock CEF's off-screen mode, and (b) caps at 1080p in any texture design.

### 1. Off-screen rendering with a shared texture, and extensions

- Windowless rendering always uses Alloy style. **Verified:**
  https://cef-builds.spotifycdn.com/docs/135.0/cef__types__runtime_8h.html
- Chrome style "does not support off-screen rendering" and requires the Views framework.
  **Verified:** https://chromiumembedded.github.io/cef/architecture
- The Chrome extension API works with Chrome-style browsers only; the Alloy extension API was to be
  removed around M127; the Alloy bootstrap was removed in M128. **Verified:**
  https://groups.google.com/g/cef-announce/c/s1WaovAopFo and the architecture page above. In 2020
  the maintainer said Alloy would get no extension APIs beyond what the PDF viewer needs.
  **Verified:** https://github.com/chromiumembedded/cef/issues/1947
- No plan was found for Chrome style with off-screen rendering. **Inference** (searches found none).
- Shared textures (`OnAcceleratedPaint`): D3D11 handles on Windows, IOSurface on macOS, dmabuf plane
  descriptors on Linux; the change says "verified to work on macOS and Windows", Linux "present but
  ... not verified" in CEF's sample client. **Verified:**
  https://github.com/chromiumembedded/cef/commit/77c1e82 ; the issue closed in April 2024
  (https://github.com/chromiumembedded/cef/issues/1006), so about M124 to M125 (**inference**).
  Linux planes are "usually" dmabuf descriptors with format and modifier. **Verified:**
  https://raw.githubusercontent.com/chromiumembedded/cef/master/include/internal/cef_types_linux.h
- The handle belongs to a pool and cannot be kept past the callback: the embedder imports it and
  copies it into its own texture each frame (one GPU-to-GPU copy). **Verified:**
  https://raw.githubusercontent.com/chromiumembedded/cef/master/include/cef_render_handler.h . The
  Rust `cef` crate already imports these into wgpu (Vulkan for dmabuf, D3D for Windows, Metal for
  IOSurface). **Verified:** https://docs.rs/crate/cef/latest/source/src/osr_texture_import/mod.rs
- Known Linux issues: a Chromium fix for NVIDIA in this path
  (https://chromium.googlesource.com/chromium/src/+/a531c83a9bbb552fa13ceeaf73d0a19d1203cc12), and a
  binding reporting frames at 1x under fractional scaling
  (https://pkg.go.dev/github.com/bnema/purego-cef2gtk@v0.5.1). **Verified** (that they are reported).
  The frame rate defaults to 30 fps and must be raised. **Verified:**
  https://raw.githubusercontent.com/chromiumembedded/cef/master/include/internal/cef_types.h
- What the embedder forwards or draws itself: mouse, keyboard and focus events in; `<select>` and
  other popups as a separate texture (`OnPopupShow`, `OnPopupSize`); drag and drop
  (`StartDragging`, `UpdateDragCursor`); input-method composition ranges; text selection; the
  accessibility tree (`OnAccessibilityTreeChange`), which the embedder must expose to the platform
  itself. **Verified:** the render handler header above and
  https://raw.githubusercontent.com/chromiumembedded/cef/master/include/cef_accessibility_handler.h .
  Context menus may be unavailable without a parent window. **Verified:**
  https://chromiumembedded.github.io/cef/general_usage
- Off screen with stock CEF, therefore: no extension action buttons or popups, no Web Store install
  flow, no extension options pages tied to the browser. **Inference.** Whether content scripts and
  extension service workers loaded through a hidden Chrome-style window also run in an Alloy-style
  off-screen browser of the same profile is **untested and unknown**; it is an hour's check in the
  proof.
- CEF's windowed mode on Wayland: Ozone builds work with Views, but embedding Ozone/Wayland windows
  into another application is an open issue; off-screen rendering needs no Wayland support from CEF.
  **Verified:** https://github.com/chromiumembedded/cef/issues/2804

### 2. Protected media and "full Netflix compatibility"

Netflix's own table of maximum resolution per browser. **Verified:** https://help.netflix.com/en/node/23742

| platform | browser | maximum |
|---|---|---|
| Windows | Chrome 117+, Edge 118+ | 2160p |
| Windows | Firefox, Opera | 1080p |
| macOS | Safari | 2160p |
| macOS | Chrome | 1080p |
| macOS | Edge | 720p |
| Linux (not officially supported) | Chrome, Firefox, Edge, Opera | 1080p |

- 4K on Windows needs Windows 11, the HEVC extension, a recent GPU and HDCP 2.2 on every display.
  **Verified:** https://help.netflix.com/en/node/55763
- Widevine L3 is software-only and does not reach 4K; Chrome and Edge reach 4K on Windows through a
  hardware-secure path. **Reported** in secondary sources (search snippets, pages not opened):
  https://chromeunboxed.com/netflix-finally-unlocks-4k-streaming-in-chrome-on-windows-11/
- Hardware-secure video on Windows is presented by Chromium as its own DirectComposition surface,
  not through the normal compositor. **Verified:**
  https://source-hub.etos-pro.ru/MicrosoftEdge/MSEdgeExplainers/src/branch/main/Media/MFCdm/explainer.md .
  Hence hardware-secured frames cannot be handed to an embedder as an ordinary texture.
  **Inference**, strongly suggested by that design and by protected video appearing black in
  captures (https://groups.google.com/a/chromium.org/g/graphics-dev/c/R14cLG4dRrY).
- The CDM is downloaded from Google by the component updater; old CDMs are revoked, and only
  browsers from the last 12 months get the current one. **Verified** (revocation):
  https://docs.axinom.com/services/drm/general/drm-announcements ; the component download in CEF is
  from search snippets (**reported**).
- On Windows and macOS, Widevine requires "verified media path" signing; unsigned builds report
  the platform as unverified and "production streaming services will typically not work". Linux has
  no such check. castLabs signs free of charge only builds derived from its own Electron releases;
  signing a custom Chromium or CEF build needs its paid third-party certification with an audit;
  otherwise a licence agreement with Google's Widevine team. **Verified:**
  https://github.com/castlabs/electron-releases/wiki/EVS and
  https://github.com/castlabs/electron-releases/wiki/VMP
- **What "full Netflix compatibility" can mean:** on Linux, playback up to 1080p, the ceiling for
  every browser there, without Netflix's official support. On Windows and macOS with off-screen
  rendering, playback once the build is signed, probably at 1080p. 4K on Windows only by presenting
  protected video outside the texture pipeline (a system overlay above our window, which breaks
  clipping and overlays for that element); 4K on macOS not reachable by any Chromium. **Inference**
  from the facts above.

### 3. Developer tools

- DevTools popups are Chrome style only and cannot be windowless; with windowless rendering the
  workarounds are windowed mode or remote debugging. **Verified:**
  https://groups.google.com/g/cef-announce/c/s1WaovAopFo
- So: a separate Chrome-style DevTools window, or the remote-debugging front end loaded into a
  second off-screen view of our own, which can then be docked in our layout. **Inference.**

### 4. What comes as callbacks for our own interface

| feature | in CEF | source |
|---|---|---|
| Downloads | `CefDownloadHandler`: allow, choose path, progress, pause, resume, cancel; Alloy's default cancels | **verified** https://raw.githubusercontent.com/chromiumembedded/cef/master/include/cef_download_handler.h |
| Permission prompts | `OnShowPermissionPrompt`, `OnRequestMediaAccessPermission`; Alloy default denies | **verified** https://raw.githubusercontent.com/chromiumembedded/cef/master/include/cef_permission_handler.h |
| File picker | `OnFileDialog` | **verified** https://raw.githubusercontent.com/chromiumembedded/cef/master/include/cef_dialog_handler.h |
| Printing | `CefPrintHandler`, Linux only | **verified** https://raw.githubusercontent.com/chromiumembedded/cef/master/include/cef_print_handler.h |
| Per-profile storage | one `cache_path` per request context under a common root | **verified** https://raw.githubusercontent.com/chromiumembedded/cef/master/include/internal/cef_types.h |
| Colour picker, picture in picture, passwords, autofill | no callbacks found; autofill and datalist come from the Chrome layer | **verified** (architecture page) for autofill; the rest **inference** from not finding them |
| Spellcheck | methods on the browser host | **inference**, not rechecked |

### 5. If CEF cannot give both: our own embedding, and who did it

- **OpenAI's Atlas (OWL):** runs Chromium's browser process as a separate host, driven over Mojo
  with Swift bindings (session, profile, web view, layer host, plus services for downloads,
  extensions and autofill); on macOS it shows Chromium's own layers through a private CoreAnimation
  mechanism; popups and some of Chrome's own interface are projected the same way; input is
  translated by the client; a small patch set and a prebuilt binary. **Verified:**
  https://openai.com/index/building-chatgpt-atlas/
- **Arc and Dia:** built on an in-house layer over Chromium; described by its CEO as "not just a
  Chromium fork". **Verified:** https://tollbit.theregister.com/2025/05/27/arc_browser_development_ends/
  Details are not public.
- **TeamDev JxBrowser:** its own Chromium embedding since 2008, with off-screen rendering (drawn
  on the GPU, then copied to a CPU buffer) and Chrome extensions with Web Store or file install and
  action popups the application renders. **Verified:** https://teamdev.com/jxbrowser/docs/guides/rendering/
  and https://teamdev.com/jxbrowser/docs/guides/extensions/ . Whether both work together is not
  stated.
- **Electron:** shared-texture off-screen rendering, but a subset of extension APIs and no Web
  Store. **Verified:** https://www.electronjs.org/docs/latest/tutorial/offscreen-rendering and
  https://www.electronjs.org/docs/latest/api/extensions
- What our own embedding involves (**inference**): build on Chromium's `chrome/` layer, not the
  content layer alone, because extensions, the Web Store flow and the CDM's component updater live
  there; run the browser process headless and take each view's compositor output as a texture
  (dmabuf, IOSurface, a DXGI handle), as OWL does with layers; replace Chrome's Views interface
  pieces we need (extension popups, permission and install dialogs) with views of our own; carry
  the patch set across every release.
- Maintenance reported by others: Vivaldi stays on Chromium's eight-week extended stable branch,
  one upgrade took "just over two weeks", and following every four-week release needs "at least two
  full teams" (**verified:** https://vivaldi.com/?p=441493). Brave keeps changes outside Chromium's
  tree with override files and patches as a last resort (**verified:**
  https://github.com/brave/brave-core/blob/master/docs/patching_and_chromium_src.md). Chrome's move
  to two-week releases in September 2026 (**verified** that the announcement exists:
  https://developer.chrome.com/blog/chrome-two-week-release ; details from snippets).
- Apps that ship CEF: Steam, Adobe apps, game launchers, OBS and others (**verified:**
  https://en.wikipedia.org/wiki/Chromium_Embedded_Framework). No major browser on CEF was found
  (**inference**).

### 6. A Chromium surface inside another app's window on a compositor we own

- `xdg-foreign` only relates windows of different clients (parent and stacking), it does not embed.
  **Verified:** https://wayland.app/protocols/xdg-foreign-unstable-v2
- A nested compositor inside the host app is the existing pattern (Qt Wayland Compositor, used in
  automotive and kiosks; GPLv3 or commercial). **Verified:**
  https://doc.qt.io/qt-6/qtwaylandcompositor-index.html
- Chromium connects to any `WAYLAND_DISPLAY` as an ordinary xdg-shell client, so it can be the
  client of a nested compositor in the host app, or of our system compositor with a private
  protocol that maps its toplevel into the app's scene. It will not act as a subsurface of another
  client without patches. **Inference**, not verified. On our OS this is the zero-copy path (option
  3 of spec 13 section 14); it does not exist on macOS and Windows.

### What a proof should measure first (a day or two)

1. **The blocking question:** current CEF, Chrome bootstrap, an Alloy-style off-screen browser with
   shared textures on Linux and on one of Windows or macOS. Install an extension (for example a
   content blocker) through a hidden Chrome-style window or the command line: do its content
   scripts and service worker act in the off-screen browser; can its action popup be opened and
   rendered as a second off-screen view? If not, Q84's answer for the browser is our own embedding
   on the `chrome/` layer (OWL's road), and the proof's second day should size that.
2. **Protected media:** Widevine L3 under off-screen rendering on Linux, with a test stream and
   Netflix; which resolution is negotiated. Signing on Windows and macOS cannot be settled by a
   proof (it needs the paid certification or a Widevine agreement); record it as a business step.
3. **Frame path:** latency from `OnAcceleratedPaint` to present, the GPU cost of the per-frame copy,
   60 and 120 fps, resize smoothness, fractional scaling, on a real GPU.
4. **Memory and start-up of the second to tenth view** in one process, set beside the figures above
   (27 to 28 MB and about 75 ms for a small page in the minimal host).

Main risks (**inference**): extensions do not work under off-screen rendering, forcing a fork of the
`chrome/` layer; protected-media signing is a commercial dependency; no 4K inside any texture
design; Linux shared textures less proven than Windows and macOS.
