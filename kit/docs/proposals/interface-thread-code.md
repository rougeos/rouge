# Code the app writes, run on the interface thread: feasibility and costs

**State: open** (T135). Nothing of it is built. The constraints an app declares came first
([drags.md](../drags.md)); whether code of the app's follows is the owner's to choose.

It decides nothing until the owner has chosen among the options at the end.

**The question.** Can a function the app writes run on the interface thread, once per pointer
move or once per frame, so that a drag's constraint, or more generally a mapping from a gesture or
a scroll position to a style, can be code and not only a declaration? The owner asked for this to
be designed with its costs ("design JS worklets now too (a proposal with costs first)", D206), and
had said earlier: "We might need this escape hatch regardless at some point."

The declared constraints that come first are in [drag-constraints.md](drag-constraints.md). This
document assumes them: a function would be one more kind of constraint in the same list, given the
same inputs and returning the same thing.

**How claims are marked.** **(D)** documented: read in the vendor's documentation or source,
linked. **(M)** measured here, by the spike in section 5. **(B)** believed: our reading, not
confirmed. Sources were read on 2026-12-21.

## 1. In short

- **It is feasible in JavaScript, more cheaply than expected,** because the interface thread
  already holds an idle JavaScript engine. In the default model the drawing loop runs on Node's
  main thread, inside a native call that never returns until the window closes; that thread's own
  V8 instance sits unused beneath it. Native code can call a JavaScript function on it directly,
  as the interface-thread option already does for the whole app. Measured: 0.1 to 0.3 µs a call;
  rare pauses of 1 to 2.5 ms whose cause is not established; and a function that never returns
  stopped by V8's own termination in 4.7 to 6 ms at the median, with a 4 ms budget **(M)**.
- **What it costs is not the engine but everything around it:** a build step that lifts a marked
  function and what it captures out of a component; rules for what such a function may touch;
  values copied at each commit; errors and runaway functions handled without ever holding the
  thread; and a few hundred lines of C++ against V8's own interface, which Node-API does not cover.
  About four weeks of one agent after the declared constraints.
- **The alternatives:** a small embedded engine (QuickJS-ng, MIT) costs more (a C library in the
  image's build, a second dialect of JavaScript) for a cleaner budget; a restricted subset compiled
  to an expression tree is the safest and the least pleasant to write in; Rust functions are
  natural once the Rust interface exists, which the owner has put later (D203).
- **The agent's recommendation:** build the declared constraints first, with the place for a
  function kept in the protocol; build JavaScript functions on the main thread's engine next, when
  the first case the constraints cannot express arrives (list reorder is the likely one), not
  before. Section 8 has the options.

## 2. What it would look like

```tsx
import { custom, within } from "@rouge-kit/react";

// A dock icon: along x, but snapped to the slot the pointer is over, computed from the icons'
// widths, which a declared constraint cannot express. The function runs on the interface thread.
const toSlot = custom((s, slots: readonly number[]) => {
  "use interface";
  const i = slots.findIndex(end => s.place[0] + s.size[0] / 2 < end);
  return { place: [i < 0 ? slots[slots.length - 1] : slots[i] - s.size[0], s.start[1]] };
}, slotEnds);

<Icon
  follow={{ constraints: [toSlot, within("parent")] }}
  onTrack={e => setPlace(e.placed)}
/>
```

- `"use interface"` marks the function, as `'worklet'` does in React Native **(D)**: the build
  lifts its source out of the component.
- It is given the same state as a declared constraint (the proposed place, the element's size and
  start, the pointer, the rectangles it names) plus the values passed after it (`slotEnds`),
  which are copied with the commit. It returns a place, and data for the app.
- It may read shared values (`s.values.volume`) and return values to publish (`drives`); it may not
  reach React state, call into the app's thread, or wait.

In Rust, the same constraint is a closure, `custom(move |s| …)`, when the Rust interface exists.

## 3. Our threads, as they are

`docs/threads.md` has the models; the code is in `crates/node-host`, `crates/backend-rune`,
`packages/react` and `packages/cli/node`.

- **The default (D76).** The launcher (`packages/cli/node/launch.mjs`) starts the app's code in a
  Node worker (`worker_threads`), then calls the native module's `run` on Node's main thread. `run`
  opens the window and runs the drawing loop there until the window closes: that is the interface
  thread, and the renderer draws on it. The main thread's JavaScript is suspended inside that call;
  its event loop never turns again (threads.md, "When the app's worker ends").
- **From the app to the interface.** The worker calls `connect(onEvent)`, then `apply(batch)` for
  each commit: a JSON string decoded by native code on the worker's thread, queued, and applied
  whole on the interface thread before the next frame (`crates/node-host/src/lib.rs`, `apply`;
  `crates/backend-rune/src/lib.rs`, `submit`). Values cross as copies; nothing is shared but the
  queue.
- **From the interface to the app.** Events are encoded on the interface thread and handed to the
  worker through a Node-API thread-safe function, which runs the callback on the worker's own loop
  (`lib.rs`, `connect`). A synchronous `request` reads values the interface thread publishes.
- **Shared values.** A named number (a scroll offset, a drag's travel, a value the app sets with
  `["sv", name, value]`) to which `bind`s map properties, evaluated on the interface thread each
  frame it moves (`crates/backend-rune/src/live.rs`).
- **The interface-thread option** (Linux): the app's code runs on the interface thread, Node's loop
  pumped from inside the drawing loop (`crates/node-host/src/here.rs`). It already calls JavaScript
  from inside the drawing loop with Node-API's `napi_call_function`. On macOS it did not draw a
  real window's first frame, and the suspect is the pump of Node's loop, not the calls themselves
  (threads.md, "Not done yet").

So the one JavaScript engine that can run on the interface thread is the main thread's own. A
second V8 instance cannot be made through Node-API: it has no call to create an isolate or a
context, nor to stop a running script **(D)**: [Node-API](https://nodejs.org/api/n-api.html), read
in part; the absence is **(B)** for the part not read. A worker's engine runs on the worker's
thread, and a V8 instance runs on one thread at a time.

## 4. How others do it

**React Native's worklets** (Reanimated, and now the `react-native-worklets` package, MIT) **(D)**:
[docs](https://docs.swmansion.com/react-native-worklets/docs/).
- A second JavaScript runtime, a Hermes instance, on the UI thread, which "doesn't share any memory
  with the React Native Runtime" **(D)**:
  [runtime kinds](https://docs.swmansion.com/react-native-worklets/docs/concepts/runtimeKinds/).
- A Babel plugin finds functions marked `'worklet'` (and callbacks given to its own APIs, marked
  automatically) and turns each into an object with its captured variables (`__closure`), a hash and
  its code; in the default mode the code is sent as a string and evaluated in the UI runtime **(D)**:
  [plugin](https://docs.swmansion.com/react-native-worklets/docs/worklets-plugin/about/),
  [bundle mode post](https://rec.swmansion.com/blog/how-worklets-bundle-mode-accidentally-fixed-Hermes-v1-memory-regression/).
- Captured values are copied; in development an object passed in is frozen; "Capturing large
  JavaScript objects inside of a worklet can lead to performance issues" **(D)**:
  [worklets guide](https://docs.swmansion.com/react-native-reanimated/docs/guides/worklets).
- Shared values: a write on the UI thread is synchronous there; a read from the JS thread blocks
  until the UI thread answers **(D)**:
  [useSharedValue](https://docs.swmansion.com/react-native-reanimated/docs/core/useSharedValue).
- Calls the other way go through `scheduleOnRN` (formerly `runOnJS`); a worklet calling a function
  that is not a worklet fails **(D)**.
- Errors in a worklet are reported to the React Native runtime **(D)**; whether they are fatal in
  development is **(B)**.
- Costs they met: on Hermes V1, 512 KB for each distinct worklet evaluated, "at least 50MB at app
  startup" for an app with over a hundred, fixed by loading the whole bytecode bundle in the UI
  runtime ("Bundle Mode") **(D)**: same post. Debugging the UI runtime is a separate target that
  crashes on reload with a debugger attached **(D)**.
- Hermes's collector is "mostly concurrent"; its young generation is collected stop-the-world;
  its published pause is 48 ms at the 99.9th percentile on 64-bit devices **(D)**:
  [React Native blog](https://reactnative.dev/blog/2021/10/26/toward-hermes-being-the-default).

Reanimated's first version had no worklets: it built a declarative graph of nodes evaluated
natively. It was replaced because of "how difficult this way of defining interaction has been"
**(D)**: [Reanimated 2](https://swmansion.com/blog/introducing-reanimated-2-752b913af8b3). Its
fourth version added a declarative layer again, for animations driven by state **(D, via search
summary)**. React Native's `Animated` with the native driver is the same idea kept small: a
serializable graph, sent once, after which "the JS thread can be blocked and the animation will
still run smoothly", for properties that are not layout **(D)**:
[native driver](https://reactnative.dev/blog/2017/02/14/using-native-driver-for-animated).

**The web's worklets** **(D)**: [MDN](https://developer.mozilla.org/en-US/docs/Web/API/Worklet).
- *Audio worklet*: shipped; code called "synchronously from the audio rendering thread" for each
  128-frame block; an uncaught error silences the node for good **(D)**:
  [process()](https://developer.mozilla.org/en-US/docs/Web/API/AudioWorkletProcessor/process).
- *Paint worklet*: Chromium only; not in Firefox, off by default in Safari **(D)**:
  [caniuse](https://caniuse.com/css-paint-api).
- *Animation worklet*: an origin trial in Chrome 71 to 74, never shipped; the specification is still
  the first draft of 2019, and says a worklet's scope may be terminated at any time **(D)**:
  [chromestatus](https://chromestatus.com/api/v0/features/5762982487261184),
  [draft](https://www.w3.org/TR/css-animation-worklet-1/). No public reason found for its stall;
  that scroll-driven animations covered its main use is **(B)**.
- *Scroll-driven animations* (`animation-timeline: scroll()`), the declarative answer, shipped in
  Chrome 115, Firefox and Safari, "running off the main thread"; under heavy script "the CSS
  version is completely unaffected" **(D)**:
  [Chrome docs](https://developer.chrome.com/docs/css-ui/scroll-driven-animations),
  [case study](https://developer.chrome.com/blog/scroll-animation-performance-case-study).
  Our `bind` is the same idea.

**Flutter** runs the framework and the app's code on one UI thread, and draws on a raster thread
**(D)**: [performance](https://docs.flutter.dev/perf/ui-performance). Dart's young generation is
collected by a stop-the-world scavenger and its old one concurrently **(D)**:
[gc.md](https://dart.googlesource.com/sdk/+/stable/runtime/docs/gc.md); the engine tells the VM
when a frame is idle so that collection happens between frames **(D, via search summary)**. There
is no second thread for app code: gestures are app code on the UI thread.

**SwiftUI and Core Animation.** An app commits layer changes, and a separate render server draws
them **(D)**: [Apple tech talk](https://developer.apple.com/videos/play/tech-talks/10855/).
Animations committed to Core Animation run there without the app **(B)**; gesture code runs on the
app's main thread **(B)**.

**What they teach.** Every system that let app code run beside the drawing (React Native's
worklets, the web's animation worklet) paid for it in a compiler, a second runtime and rules about
captures, and the web did not ship it; every system also has a declarative path that carries most
of the use (scroll-driven animations, the native driver, Reanimated 4's declarative layer). Our
declared constraints and `bind` are that path.

## 5. The spike: JavaScript on the main thread's own engine

Throwaway code, run on the remote build machine (Linux arm64 container, 18 cores, Node 26.15),
outside the framework: a small Node-API module, in C and C++, whose `run` holds Node's main thread
inside a native call, as the drawing loop does, and calls a JavaScript function from there, each
call in its own handle scope, reading back the two numbers it returns. A worker thread stands in
for the app, busy all the time, allocating as renders do. The code is on the branch
`kit/t135-constraints` at commit 9a582750 (`kit/tests/spikes/t135-main-isolate/`), removed from the
branch's head afterwards. Remote runs 20261221-035727-8d74, 20261221-040342-80aa and
20261221-040714-2007.

**One call** (back to back, 200,000 calls, the app busy) **(M)**:

| Function | Median | 99th percentile | Worst |
| --- | --- | --- | --- |
| Clamp into a rectangle, returning a new array | 0.1 µs | 0.2 µs | 66 µs |
| The same, writing into memory the native side reads | 0.0 µs | 0.1 µs | 32 µs |
| Snap to the nearest of 200 guides | 0.3 µs | 0.4 µs | 145 µs |
| A careless function making 2,000 objects a call | 9.1 µs | 24 µs | 1.8 ms |
| Clamp, under Node's `vm` timeout (its only budget) | 36 µs | 93 µs | 3.4 ms |

**A minute of calls** (120 frames a second, 4 calls a frame, 28,800 calls, the app busy; ranges are over two or three runs) **(M)**:

| Function | Median | 99.9th percentile | Worst | Calls over 1 ms |
| --- | --- | --- | --- | --- |
| No call at all (the machine's own pauses) | 0.0 µs | 3.2 to 3.5 µs | 20 to 725 µs | 0 |
| Clamp, returning an array | 0.1 to 0.2 µs | 13 to 24 µs | 40 to 425 µs | 0 |
| Clamp, into shared memory | 0.1 µs | 16 µs | 0.98 ms | 0 |
| Snap to 200 guides | 0.3 µs | 20 to 29 µs | 1.1 to 2.5 ms | 1 to 2 |
| Careless, 2,000 objects a call | 9.8 µs | 179 µs | 2.7 ms | 7 |
| Clamp under `vm` timeout | 50 µs | 2.3 ms | 8.7 ms | 180 |

**A function that never returns** (`for (;;) {}`, 20 calls) **(M)**:

| Budget kept by | Median until stopped | Worst |
| --- | --- | --- |
| Node's `vm` timeout of 5 ms (a thread made for each call) | 7.1 ms | 17 ms |
| V8's `TerminateExecution`, called by a watchdog thread polling every 0.25 ms, budget 4 ms (three runs) | 4.7 to 6.0 ms | 7.1 to 7.8 ms |

After the 20 terminations the same engine went on: 200,000 more calls at 0.1 µs **(M)**.

**What it shows.**
- **A call costs nothing that matters**: a tenth of a microsecond, Node-API's own round trip
  included. A frame at 120 Hz has 8,300.
- **The engine's own collections are small**: the main thread's heap holds the launcher and the
  functions, about 5 MB; a function that allocates nothing much causes a handful of young
  collections a minute **(M)**, each well under a millisecond. Even the careless function, 593
  collections a minute, never paused longer than 2.7 ms.
- **Rare pauses of 1 to 2.5 ms**, one or two a minute, came in the function with a loop (snap).
  They are not the collector (its longest collection in those minutes was 0.08 to 0.72 ms), and
  not V8's optimizing compilers: they stayed with both turned off (`--max-opt=1`, 2.1 ms). The
  machine itself paused 0.73 ms once with no call at all, in a Linux VM that shares its host with
  a macOS VM. So their cause is not established; the machine is the likely one **(B)**, and a
  measurement on the lab machine or the Mac would settle it.
- **Node's `vm` timeout is not usable per call** (50 µs a call, 8.7 ms worst): it makes a thread for
  each call, as its documentation warns **(D)**: [vm](https://nodejs.org/api/vm.html), and its
  source shows **(D)**: `src/node_watchdog.cc`.
- **V8's own termination is usable**: no cost per call (an atomic store before and after), and a
  runaway function stopped within its budget plus the watchdog's poll and V8's next check: 4.7 to
  6 ms at the median and 7.8 ms at worst, for a 4 ms budget. It needs V8's C++ interface, from the
  headers Node ships, which is not a stable interface between Node's major versions **(B)**; we pin
  Node (26.15).
- **Not measured:** macOS (the same calls from inside the drawing loop there; the interface-thread
  option's failure on macOS was in pumping Node's loop, which this does not need **(B)**); x86_64;
  the cost of lifting and compiling a function on first use (V8 compiles a small function lazily,
  well under a millisecond **(B)**); memory beyond the heap's size.

## 6. The ways it could be done here

Each is judged for the same points: the build step, what the function may touch, how values are
shared with React, errors and runaway functions, the worst pause, memory, start-up and security.
The rule that decides is D70's spirit and the reason the interface thread exists: it must never
be late because of app code, so every way needs a budget that holds without the function's help.

### 6.1 JavaScript on the main thread's own engine (feasible; measured)

- **The build step.** A plugin beside the style compiler (`@rouge-kit/style/plugins`, which already
  rewrites TSX at build time, for esbuild and Vite) finds functions marked `"use interface"` or
  passed to `custom(...)`. It lifts each one's source, after TypeScript is stripped, with the names
  it captures, and replaces it with `{ kind: "custom", fn: <hash>, captures: [...] }`. The source
  crosses to the interface thread once per hash, in a batch (`["fn", hash, source]`), and is compiled
  there and kept by hash; the captures cross with every commit that changes them. The same path
  serves dev mode and a production bundle, with nothing loaded in the main thread ahead of time:
  a hot update that changes a function changes its hash, and the next commit uses the new one.
  Reanimated's default mode ("Legacy Eval Mode") works this way **(D)**; its cost there (512 KB a function on Hermes V1)
  is Hermes's, not V8's, which compiles a small function to a few hundred bytes **(B)**.
- **What it may touch.** Its arguments, its captures, `Math`, and shared values by name. Captures
  are plain values (numbers, strings, booleans, plain objects and arrays of these), refs (turned into
  elements), shared values' names, and other marked functions; anything else is a build error, as
  is a reference to module state, React state or a function that is not marked. It is synchronous:
  a promise or a timer it makes never runs (Node's loop does not turn on that thread), and returning
  one is an error.
- **Shared with React.** Nothing is shared but values. Captures are copied at commit and applied
  in the same frame as the tree they came with, so a frame never pairs a new tree with old
  captures. Results go back to the app in the `track` event (`e.placed`, `e.constraints`), and to
  the frame through published values (`bind`).
- **An error** (a throw): the call returns an exception, which is cleared and logged once, with the
  function's source location, to the app's log and the inspect interface; the function is skipped
  for the rest of the gesture, so the place is the one the constraints before it gave. The app's
  answer still has the last word.
- **A runaway function**: a watchdog thread (the framework already has one, `kit-busy`) stops any
  call past its budget with V8's `TerminateExecution`; the call returns, the termination is
  cancelled, the function is disabled for the gesture and logged. Budget: 4 ms proposed, so a
  runaway costs one late frame at 120 Hz, never a stuck window. One allocation too large to finish
  in time cannot be stopped this way: it can exhaust the main thread's heap, which ends the process,
  window included **(B)**. That is the same class of fault as a crash in the app's own native code.
- **The worst pause expected**: 1 to 2.5 ms, once or twice a minute, cause not established (section
  5), and up to 2.7 ms for careless functions **(M)**; within a 120 Hz frame's 8.3 ms, but not
  nothing. A runaway function costs at most its budget plus about 4 ms, once, and is then disabled.
- **Memory and start-up**: nothing new. The engine exists and holds about 5 MB **(M)**; each
  function is compiled on first use.
- **Security**: the code is the app's own, running in the app's own process, as all its code
  already does; its worker has the same access to Node as the main thread. Nothing changes in what
  the app can do. What changes is where a fault lands: a function that crashes the engine now takes
  down the window directly rather than the worker, after which the window shows the app gone.
- **Cost**: about four weeks of one agent, after the declared constraints: the build plugin with
  its errors and source maps (1.5 weeks), the protocol and the engine side in `node-host` with the
  C++ watchdog (1 week), the captures and shared values (0.5 week), tests on drawn frames and the
  runaway and error paths on Linux and in the macOS test VM (1 week). **Risk**: medium; the parts
  are known, the C++ interface is the fragile one (rebuilt at each Node update, which we already
  pin).

### 6.2 A small engine embedded for these functions

The candidates (licenses as published; the project's license is MIT, and anything else is the
owner's call):

| Engine | License | Size | Speed | Collector | Stopping a runaway | Rust binding | State |
| --- | --- | --- | --- | --- | --- | --- | --- |
| QuickJS-ng | MIT | about 1 MB **(B)** | interpreter | reference counts, cycles collected past a threshold **(D)** | interrupt handler, memory limit **(D)** | rquickjs, MIT **(D)** | active, ES2025 **(D)** |
| QuickJS (Bellard) | MIT | 367 KiB for hello world **(D)** | interpreter | as above | `JS_SetInterruptHandler` **(D)** | none current | active again (2026 release) **(D)** |
| MicroQuickJS | MIT | about 100 kB **(D)** | interpreter | tracing, compacting, in a buffer it is given **(D)** | not documented | none | new, close to ES5 **(D)** |
| Hermes | MIT | a few MB **(B)** | interpreter, optional JIT | mostly concurrent; young generation stops the world **(D)** | a time limit, not in its public header **(D)** | none official | active |
| Boa | MIT or Unlicense | several MB **(B)** | interpreter | tracing **(B)** | loop and recursion counters only **(D)** | native Rust | experimental **(D)** |
| JerryScript | Apache-2.0 | 258 KB **(D)** | interpreter | mark and sweep **(B)** | a halt callback, behind a build option **(D)** | thin `-sys` crates | partial ES2025 **(D)** |
| Duktape | MIT | about 150 kB **(D)** | interpreter | reference counts and mark and sweep **(D)** | experimental, known escapes **(D)** | community crates | slow-moving **(B)** |
| Nova | MPL-2.0 | unknown | interpreter, "not fast" **(D)** | compacting **(D)** | unknown | native Rust | early |
| Escargot | LGPL-2.1 | small **(B)** | interpreter | conservative **(D)** | unknown | none | active |
| Elk | AGPL-3.0 or commercial | 20 KB **(D)** | interpreter | mark and sweep | unknown | none | no arrays or closures **(D)**: unusable |
| V8, a second instance (rusty_v8) | BSD-3-Clause (V8) **(B)**, binding MIT **(D)** | tens of MB **(B)** | JIT | Orinoco | `TerminateExecution` from any thread **(D)** | `v8` crate, MIT | follows Chrome **(D)** |

Sources: [QuickJS](https://bellard.org/quickjs/), [QuickJS-ng](https://github.com/quickjs-ng/quickjs),
[rquickjs](https://github.com/DelSkayn/rquickjs), [MicroQuickJS](https://github.com/bellard/mquickjs),
[Hermes](https://github.com/facebook/hermes), [Boa](https://github.com/boa-dev/boa) and its
[RuntimeLimits](https://docs.rs/boa_engine/latest/boa_engine/vm/struct.RuntimeLimits.html),
[JerryScript](https://github.com/jerryscript-project/jerryscript), [Duktape](https://duktape.org/),
[Nova](https://github.com/trynova/nova), [Escargot](https://github.com/Samsung/escargot),
[Elk](https://github.com/cesanta/elk), [rusty_v8](https://github.com/denoland/rusty_v8).

The one worth weighing is **QuickJS-ng through rquickjs**:
- *For*: a clean budget (an interrupt handler the engine calls as it runs, and a memory limit, so a
  runaway allocation is stopped too); reference counting, so short-lived garbage is freed at once
  and no young-generation pause exists; a runtime made in under 300 µs **(D)**; MIT; a Rust binding.
- *Against*: a second dialect beside the app's V8 (no JIT, its own built-ins, its own errors and
  stack traces); a C library to build from source as an element of the image, and in the framework's
  Flatpak (D203); its cycle collection does stop the world, past a memory threshold **(D)**, small on
  a small heap **(B)**; interpreted code is many times slower than V8's for loops **(B)**, which
  matters only for heavy functions.
- The build step, captures, errors and rules are those of 6.1. **Cost**: about five to six weeks
  (6.1's work, plus the engine as an element, its binding, and its own tests). **Risk**: medium.

Not measured: a spike with QuickJS-ng would measure the same two numbers. It was not run, because
6.1 answered the question at lower cost.

### 6.3 A restricted subset compiled to something evaluated without an engine

The build plugin accepts only a subset of the language in a marked function and compiles it to an
expression tree (or a small bytecode) that Rust evaluates on the interface thread.
- *The subset*: numbers and booleans; arithmetic, comparisons, `Math`'s functions; `const` locals;
  `if` and the conditional operator; `for … of` over a captured array (bounded by its length);
  reading the state's fields and captured records; returning a place. No calls to other functions,
  no objects made, no strings, no unbounded loops.
- *What the developer loses*: everything else, at build time, with an error that names the line.
  It is a language that looks like JavaScript and is not, which is the complaint that ended
  Reanimated's first version **(D)**, though writing real syntax is kinder than its node-building
  calls were.
- *What it gains*: no engine, no collector, no pause; time bounded by construction; the same tree
  can be produced by a Rust macro; and a precedent here, the template list, whose rows are TSX the
  framework turns into a template the core evaluates without JavaScript (spec 13, section 4).
- *WebAssembly instead* (a TypeScript-like language compiled to Wasm, run in wasmi, which has fuel
  metering and is MIT or Apache-2.0 **(D)**: [wasmi](https://github.com/wasmi-labs/wasmi)): a
  heavier toolchain for the same subset; not recommended.
- **Cost**: about five weeks (the compiler from the TypeScript syntax tree, the checker and its
  messages, the evaluator, tests). **Risk**: low at run time, high in acceptance: every case that
  falls outside the subset is a fight with the compiler.

### 6.4 Rust only

A closure in the app's Rust code, `custom(move |s| …)`, `Send`, called on the interface thread.
- *Natural* once the Rust interface exists (D64): no build step, no engine, no copies beyond what
  the closure owns; nanoseconds a call.
- *Errors*: a panic is caught at the call and the function skipped for the gesture. *A runaway* cannot
  be stopped: Rust code on the interface thread is trusted to be bounded, as the renderer itself
  is; the busy watchdog notices and the window shows itself not answering (D72, D202).
- *Not available to TSX apps*, which are all apps for now (D203: TSX first, Rust later).
- **Cost**: days, once the Rust interface exists; nothing before. **Risk**: low.

### 6.5 Nothing: declared constraints and bindings only

- What the constraints cannot express stays one trip late (neighbors making room, rules over the
  app's data); a new named constraint is added when a case recurs.
- **Cost**: none. **Risk**: that a case the owner cares about waits on a new constraint each time.

## 7. Whichever way: the protocol keeps a place for a function now

The declared constraints are built with a `custom` kind in the protocol from the start
(`{ kind: "custom", fn, captures }`), evaluated by nothing until one of 6.1 to 6.4 is built. A
function and a declared constraint then have the same inputs and outputs, so nothing in the
protocol, the evaluator's order or the app's code changes shape when functions arrive, in either
language.

## 8. Options for the owner

1. **Declared constraints only, for now; a function later, when a case needs it** (6.5, with
   section 7's place kept). No cost now. Risk: low; some cases stay a trip late meanwhile.
2. **JavaScript functions on the main thread's own engine** (6.1), after the declared constraints.
   About four weeks of one agent. Risk: medium (V8's C++ interface; a heap exhausted by one function
   ends the window). Measured feasible.
3. **A small embedded engine, QuickJS-ng** (6.2). About five to six weeks. Risk: medium; a second
   dialect, and a C library in the image's build; a cleaner budget than 2.
4. **A restricted subset, compiled** (6.3). About five weeks. Risk: low at run time, high in
   acceptance by developers.

And in every case, Rust functions (6.4) when the Rust interface exists: days then.

**The agent's recommendation:** 1 now, then 2 when the first real case the constraints cannot
express arrives (list or dock reorder is the likely first), not 3 or 4. The measurement removed the
main fear (a second engine's collector pausing the interface thread): the engine already there is
idle, small and fast to call, and V8 itself can stop a runaway function.
