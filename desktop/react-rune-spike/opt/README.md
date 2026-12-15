# React on Rune: the optimisation round

How much memory, start-up time and per-interaction CPU the React and Tailwind layer on Rune
(this spike, `desktop/react-rune-spike/`) can save through another JavaScript runtime or a
different way of running the same one, a React replacement, and the React Compiler. Measured on
the proof's machine (Fedora 44 aarch64 in a Linux VM on a busy Apple Silicon Mac), CPU painter
(`RUNE_CPU_FIRST=only`), 800x600 unless stated. Every figure below comes from a file in
`opt/results/`; anything read from documentation or estimated is marked so.

## Verdict

- **The runtime is the cost, not React.** React's own start-up work is under 10 ms on V8 and its
  heap is 3 to 6 MB; replacing it (Preact, Solid) or compiling it (the React Compiler) saves at
  most 0.7 MB and a few milliseconds, and the compiler does not replace `memo` on list rows.
- **Keeping real React on Node or Bun, memory goes from 121 to 127 MB for one app to 83 MB, and
  from 65 to 85 MB per further app to 21 to 22 MB** (Bun; Node 94 and 25), at 800x600 with the
  CPU painter. Three changes do it, all cheap: **one malloc arena** (most of it: glibc's per-thread
  arenas, not JavaScript, were the bulk of the default figure, for pure Rune too), **Rune off the
  main thread so the app needs no second isolate** (a 7-line Rune patch, Linux only; 4 to 8 MB per
  app), and for Bun **JavaScriptCore's GC on one marker** (which also fixes the 100 idle wake-ups a
  second; no cost measured on interactions). Start-up stays about where it was: 45 to 60 ms of wall
  time and 70 to 100 ms of CPU to React's first frame; flags, a start-up snapshot, a code cache and
  Bun's bytecode executable do not move it measurably. That floor is V8's or JavaScriptCore's own
  boot and isolate set-up, and it cannot be removed while keeping those runtimes. Still 2 times pure
  Rune's memory per further app and 3 to 4 times its start-up CPU.
- **With a lighter engine, React unchanged reaches pure Rune's memory**: QuickJS-ng embedded in the
  Rust host is 40 MB for one app and 13 MB per further app (pure Rune: 40 and 12), and reaches its
  first frame in about half Node's time (33 to 37 ms of wall time against 53 to 73, interleaved).
  **The cost is runtime speed and the platform**: 3 to 6 times V8's JavaScript time per interaction
  (29 against 5 ms on a one-row change in a 1,000-row list, 53 against 25 to 27 ms on filtering
  1,000 rows; about twice the total CPU on small changes, the same on large ones, since Rune's
  share does not change), and the app loses Node's standard library, npm packages that need it,
  native addons, the inspector, and (until built) hot reload. The same app source runs on both;
  a two-tier design (QuickJS-ng by default, Node or Bun on request) is practical.
- **Other options measured do not beat these**: Deno is the heaviest; JavaScriptCore embedded
  matches Bun's memory but wakes 54 to 100 times a second at idle and is LGPL; a native launcher on
  Fedora's libnode removes the second isolate on macOS too but started 30 to 40 ms slower; a
  shared runtime would cut a further React app to an estimated 22 to 26 MB at the cost of process
  isolation.

## How to read the numbers

- **Two configurations**, as in `desktop/bench`: `default` (the process as it starts) and `single`
  (`taskset -c 3`, `MALLOC_ARENA_MAX=1`, `LP_NUM_THREADS=0`: one CPU and one malloc arena).
- **The machine's speed moves.** The Mac running the VM was busy with other work throughout (load
  average 0.2 to 6.5, recorded beside every run). The same work in Rune (its view pass for the
  one-row change, identical in every variant) took 0.8 ms in one run and 3.6 ms in another, so
  CPU figures from runs taken at different times differ by up to four times for reasons that
  have nothing to do with the variant. The single-run tables below are kept for completeness;
  **the comparisons that matter are from interleaved rounds** (`opt/dev/run-interleaved.sh`:
  every variant once per round, three rounds, the median over rounds), and they also show
  Rune's view time so the speed at the time can be judged.
- **PSS shares a file's pages among the processes that map it**, including other runs in the
  VM, so "PSS of one app" moves with what else is running. The by-owner tables give private and
  RSS figures, which do not.
- Start-up is CPU (all threads, `getrusage` at the first presented frame) and wall time from
  spawn; min and median of seven launches, the first discarded.

## Where the time and memory go (step 0)

### Re-running the proof

The proof's benchmark unchanged (`opt/results/s0-proof-node-cpu.json`, `s0-proof-bun-cpu.json`)
and the round's driver on the same app (`s0-*.json`) agree with the proof within the machine's
noise. One correction: **Bun's "five times Node's JavaScript per interaction" was mostly the
probe.** The probe read `bun:jsc`'s `heapStats()` inside every timed interaction, and that call
costs about 5 ms on Bun against 0.006 ms for Node's `memoryUsage()`. With the heap read only on
request, Bun's JavaScript thread does 0.7 to 3.8 ms per one-row change against Node's 2 to 5
(`s0-bun-*.json`, `s1-bun-arena1-default.json`, the interleaved table).

### Start-up

The app marks each step from the JavaScript side (`opt/app/marks.ts`: wall time, the JavaScript
thread's CPU and the process's CPU; `RR_MARKS=1`), the reconciler marks its first commit
(`commit-start`, `commit-end`), and Rune's own launch marks come back through a new `marks`
request. Median launch of `s0-node-default.json` (`opt/dev/breakdown.py` prints these):

| step reached | wall ms | JS thread CPU ms | process CPU ms | since the previous step |
| --- | --- | --- | --- | --- |
| JS thread ready (`worker-start`) | 44 | 15 | 73 | Node boot, launcher isolate, addon load, Rune start and its empty first frame, worker isolate boot, bundle parse |
| bundle evaluated | 50 | 20 | 78 | React, the reconciler, the app's modules |
| database ready | 51 | 22 | 80 | SQLite open, migrations, live queries |
| first render done | 55 | 26 | 86 | React's render phase |
| first commit done | 56 | 26 | 86 | commit and the bridge (0.5 ms) |
| React's first frame presented | 62 | – | 99 | Rune builds, lays out, paints and presents |

By thread at that frame: Rune's main thread 41 ms (which also boots Node and runs the launcher
isolate), the worker 28 ms, the CPU painter 7.5 ms, V8's platform threads 6 ms. With QuickJS-ng
embedded (`s12-qjs-default.json`) the same app reaches its first frame at 24 ms wall and 53 ms
CPU: Rune's main thread 14 ms, the JavaScript thread 16 ms (of which bundle parse and evaluation
and React's first render about 4 ms), the painter 6.5 ms.

The runtime floor (`opt/dev/floor.py`, `floor-*.json`): an empty Node program costs 8 to 9 ms of
CPU, loading the 40 MB addon 1 to 3 ms more, and one worker 6 to 7 ms more (15 to 16 ms in all);
Bun is 1 to 3 ms, 3 to 4 ms, and 9 to 11 ms with a worker.

**So where do the 100 ms go?** In round figures for Node (default, median launch; the parts are
from different measurements and do not add exactly):

- Rune itself, about 20 to 25 ms: its main thread's start, first view, layout and paint (14 ms
  on the QuickJS host, where it does nothing else) and the painter thread (6 to 7 ms). The pure
  Rune demo's 25 ms (the Rune proof) is the same order.
- The JavaScript runtime and the second isolate, about 40 to 50 ms: Node's boot (8 to 9 ms), the
  launcher isolate and the worker isolate (6 to 7 ms of creation, plus each isolate's own heap and
  builtins set-up, which the main thread's 41 ms against QuickJS's 14 ms shows), V8's platform
  threads (6 ms) and the threads that compile in the background.
- The app's JavaScript, about 15 ms: parsing and evaluating the 183 KiB bundle (5 to 7 ms on
  V8), SQLite and live queries (1.5 ms), React's first render and commit (4 ms) and the bridge.
- Waiting: Rune's first (empty) frame is ready at 36 ms wall, React's tree arrives at 56 ms.

React's own work at start-up is under 10 ms on V8 and under 5 ms on QuickJS-ng. The runtime, not
React, is the cost, as the proof suspected.

### Memory

`opt/dev/smaps.py` sorts every mapping of the first app's `/proc/PID/smaps` by owner; the private
part is what a further app adds, the rest of RSS is file-backed code that further apps share.
Private / RSS in MB, `single` configuration (one arena), 800x600 (`opt/dev/memtable.py`):

| owner | Node, proof design | Bun, proof design | Node, no second isolate | Bun, no second isolate | QuickJS-ng embedded | pure Rune demo |
| --- | --- | --- | --- | --- | --- | --- |
| runtime binary (code, shared) | 1.5 / 41.6 | 0.6 / 35.7 | 1.5 / 41.2 | 0.7 / 34.9 | 1.1 / 28.6 (Rune and the engine in one binary) | 27.2 / 27.2 (counted as "other files": the binary) |
| the addon (Rune, shared) | 1.1 / 28.1 | 1.1 / 28.2 | 1.1 / 27.8 | 1.1 / 27.8 | – | – |
| JS heaps, V8/JSC code space, other anonymous maps | 15.2 | 16.1 | 10.8 | 12.5 | 1.2 | 0.6 |
| malloc heap (Rune's and the runtime's) | 9.1 | 4.4 | 7.3 | 5.4 | 6.4 | 4.5 |
| frame buffers and shared memory | 0.0 / 3.8 | 1.4 / 3.8 | 1.4 / 3.8 | 1.4 / 3.8 | 1.4 / 3.8 | 2.9 / 5.9 |
| shared libraries | 0.3 / 7.9 | 0.2 / 6.1 | 0.3 / 7.9 | 0.2 / 6.1 | 0.2 / 5.9 | 1.4 / 5.6 |
| **private / RSS in all** | **27.6 / 106.1** | **24.2 / 94.7** | **22.6 / 99.0** | **21.4 / 90.7** | **10.7 / 46.3** | **37.0 / 44.2** (of which 27 MB binary) |
| PSS one app / each further app | 79 / +34 to 37 | 89 / +26 to 27 | 72 / +29 to 31 | 83 / +21 to 22 | 40 / +11 to 12 | 40 / +12 |
| JavaScript heap in use | 6.3 | 2.9 | 6.2 | 2.5 | 1.4 | – |

Sources: `s0-node-single.json`, `s0-bun-single.json`, `s12-node-anythread-single.json`,
`s12-bun-anythread-single.json`, `s12-qjs-single.json`, `pure-rune-single.json` (the Rune proof's
`rune-demo` binary measured with the same tool, on its basics tab at its own default window
size). Fonts and glyph caches are not a line of their own: no font file is mapped in any variant,
so Rune reads fonts into its malloc heap (inferred from the maps, not traced).

**So where do the 40 to 50 MB beyond pure Rune go?**

- **In the `default` configuration most of it is malloc arenas.** glibc gives each thread that
  allocates its own arena; with Rune's threads, the runtime's threads and the worker, the
  anonymous memory of one app is 45 to 61 MB in every variant, QuickJS included (`s0-*-default`,
  `s12-qjs-default`), and 32 MB for pure Rune. One arena takes Node from 121 to 79 MB and
  QuickJS from 79 to 40 MB. This is the largest single saving in the round, no CPU cost showed
  within this machine's noise, and it applies to pure Rune too (71 to 40 MB). It can be set inside the
  binary (`mallopt(M_ARENA_MAX, 1)` at start, or a different allocator) rather than by the
  environment.
- **With one arena, the runtime is the rest.** V8 or JavaScriptCore with two isolates holds 15 to
  16 MB of private anonymous memory against 1.2 MB for QuickJS-ng; the JavaScript heap proper is
  only 3 to 6 MB of it. Removing the second isolate saves 4 to 5 MB of it. The runtime binary's
  code (36 to 42 MB RSS) is shared by every app that uses the same runtime, so it counts once.
- **Each further app** costs 21 to 37 MB on Node or Bun against 11 to 12 MB for QuickJS-ng and
  pure Rune, which is the figure that grows with the number of apps open.

## Step 1: the same runtimes, run better

### Flags and environment, each alone

Each setting alone on the proof's design, `default` configuration (`s1-*.json`; one run each, so
read the CPU columns with Rune's view time beside them, `opt/dev/summarize_opt.py "s1-*"`):

- **One malloc arena (`MALLOC_ARENA_MAX=1`) is the only setting that moves memory much**: Node 121
  to 78 MB, Bun 127 to 90 MB, each further app about 35 and 27 MB. Fedora's jemalloc preloaded with
  one arena does about the same (111, +40); mimalloc preloaded and glibc's trim thresholds do not
  help.
- **V8's flags do not reduce memory**: `--lite-mode`, `--jitless`, `--max-lazy`,
  `--single-threaded-gc`, `--v8-pool-size=0`, `--max-semi-space-size=1`, `UV_THREADPOOL_SIZE=1`
  all leave PSS within the noise (120 to 150 MB) and the JS heap at 6.2 to 6.6 MB. The heap is
  small already; what they could trim is not where the memory is.
- **Their start-up effect is small and mostly lost in the noise.** Several single runs reached the
  first frame in 53 to 56 ms of CPU, but in a period when the machine was fast. The interleaved
  rounds compare `--lite-mode` (with one arena and no second isolate) properly (below). All the
  lean flags together (`node-lean`) made start-up slower (124 to 139 ms in a fast period), most
  likely because compilation moves onto the starting threads; not traced.
- **Node's compile cache** (`NODE_COMPILE_CACHE`) gives nothing visible: parsing this bundle costs
  5 to 7 ms, and the cache only saves part of that.
- **Bun's `--smol`** does not reduce memory here (131 MB); **Bun without its JIT** saves no memory
  and starts slower.

### A start-up snapshot, a code cache, single-file executables

- **Node's user-land snapshot** (`opt/snapshot/`, React, the reconciler, Tailwind's runtime and
  the app evaluated at build time, 8 MB blob, any-thread design since snapshots are for the main
  isolate): it works, but **no consistent saving**. In the interleaved rounds it was ahead of the
  same design without it by 5 to 15 ms of CPU and 4 to 5 ms of wall time; in its own runs it was
  behind (85 against 71 ms). Deserialising the blob costs about as much as evaluating the bundle
  did (the app's main runs at 38 ms of CPU, against 29 to 37 ms at the same point without it), and
  Rune can only start once it has run. PSS is the same or higher (`s2-node-snapshot-*.json`). A
  build step per app for at best 10 ms. Node also warns that `node:module` is not verified
  in snapshots.
- **Bun's bytecode** needs its single-file executable for ES modules; `bin/rr-bun-app` (112 MB:
  Bun, the bytecode and the launcher; the addon stays a separate file) starts in 78 to 84 ms of CPU
  in a slow period when Bun measured 90 to 97, and uses 118 MB (`s2-bun-exe-default.json`): a
  small gain, mostly from the any-thread design it uses.
- **Node's single executable application** was not built: it would add nothing to what the
  snapshot shows (it can embed the same kind of snapshot, read from Node's documentation), and it is a packaging choice rather than a
  speed one.

### Removing the second isolate

The proof runs two JavaScript isolates because Rune's event loop takes the main thread: a
launcher on the main thread that waits in `run`, and the app in a worker. Three ways out:

- **(ii) Rune off the main thread, Linux only** (`opt/anythread/`): winit already supports an event
  loop on another thread on X11 and Wayland (`with_any_thread`); Rune just does not ask for it.
  `rune-any-thread.patch` adds 7 lines, opt-in through `RUNE_ANY_THREAD=1`. The host gains
  `runOnThread`, and plain `node launch-main.mjs` or `bun launch-main.mjs` runs the app on the main
  thread with no worker. Saves 4 to 7 MB for the first app and 5 to 8 MB for each further one
  (one arena: Node 79 to 72 MB and +34 to 37 to +29 to 31; Bun 89 to 83 and +26 to 27 to +21 to
  22), and the worker's boot (6 to 7 ms of CPU, `floor-*.json`); start-up below. **It cannot work
  on macOS**, where AppKit requires the window on the main thread; there the app would need the
  worker design or a native launcher.
- **(i) A native launcher embedding the runtime** (`opt/libnode/`): a 68 KB C++ binary that keeps
  the main thread for Rune (through the host's new C entry point) and runs Node, embedded through
  Fedora's `libnode` (Node 24, the version Fedora 44 packages as a library), on a second thread, one
  isolate. It works and saves memory against the same Node 24 run the proof's way (one arena: 92
  against 104 MB, +25 against +33 per further app; `s12-libnode-*.json`, `s12-node24-*.json`), but
  **started slower** (136 to 169 ms of CPU against 73 to 115), for a reason not traced (time). This
  is the design that also works on macOS, at the cost of shipping and building against libnode
  (which Node's own releases do not provide; Fedora builds it). **Bun cannot be embedded** (no
  embedding API).
- **(iii) A smaller launcher isolate**: not pursued. The launcher already does nothing but load the
  addon and start the worker; Node has no lighter kind of isolate, and (i) and (ii) remove it.

### The two Bun mysteries

- **Five times Node's JavaScript per interaction: a measurement artefact.** The proof's probe
  read `bun:jsc`'s `heapStats()` inside the timed window; it costs about 5 ms a call. Without it,
  Bun's JavaScript per one-row change is comparable to Node's (interleaved table).
- **100 wake-ups a second at idle: JavaScriptCore's parallel GC helpers, fixable by us.**
  `opt/dev/wakeups.py` counts each thread's context switches over 10 idle seconds
  (`wakeups.jsonl`, two passes): of Bun's 87 to 90 a second, `HeapHelper` threads make 65 to 69
  and the JavaScript thread 15. With `BUN_JSC_numberOfGCMarkers=1` and `BUN_JSC_useConcurrentGC=0`
  Bun wakes 7 to 8 times a second (Node 2, QuickJS-ng 2 to 4); pinned to one CPU it wakes 9 to 10.
  Turning the JIT off, mimalloc's purge off, or the GC level down does not help, and the any-thread
  design does not change it. The quiet settings' cost on interactions is measured in step 4.

### The interleaved comparison

Every variant once per round, three rounds, `default` configuration, 800x600; the median over
rounds of each round's figure (`opt/results/il/`, `interleaved-default.json`,
`opt/dev/interleaved.py`). "Speed-adjusted" divides by Rune's view time in that run and multiplies
by the median view time of all runs (2.9 ms). Load average in the VM 0.0 to 0.8 throughout; the
host was busy.

| variant | CPU to first frame, min per round (ms) | wall to first frame, median per round (ms) | one-row change: all threads / JS thread, speed-adjusted (ms) | filter 1,000 rows, narrow / widen: all threads (JS thread on widen) | 300-component mount / unmount (JS thread on mount) |
| --- | --- | --- | --- | --- | --- |
| Node, proof design | 73, 103, 105 | 53 to 73 | 16.5 / 4.8 | 42 / 73 (27) | 38 / 22 (8.6) |
| Node, no second isolate | 70, 96, 97 | 47 to 63 | 16.8 / 4.8 | 41 / 69 (25) | 39 / 25 (7.4) |
| the same with `--lite-mode` | 70, 97, 99 | 52 to 71 | 20.1 / **9.3** | 37 / 72 (33) | 37 / 20 (13.8) |
| Node, start-up snapshot | 57, 67, 82 | 43 to 59 | 16.1 / 4.7 | 43 / 74 (27) | 39 / 24 (9.0) |
| libnode launcher (Node 24) | 97, 127, 131 | 95 to 98 | 18.5 / 5.5 | 44 / 77 (28) | 41 / 20 (10.1) |
| Bun, proof design | 75, 80, 102 | 47 to 60 | 17.2 / 3.3 | 41 / 76 (19) | 35 / 24 (5.9) |
| Bun, no second isolate | 74, 92, 94 | 39 to 53 | 18.6 / 3.4 | 39 / 64 (16) | 34 / 20 (4.9) |
| the same with one arena | 65, 83, 87 | 41 to 54 | 16.4 / 3.3 | 40 / 73 (20) | 36 / 20 (6.8) |
| JavaScriptCore embedded | 90, 91, 91 | 49 | 21.0 / 5.2 | timed out | timed out |
| **QuickJS-ng embedded** | 47, 67, 70 | **33 to 37** | 38.2 / **28.6** | 32 / 73 (**53**) | 36 / 24 (**24**) |
| QuickJS-ng with Preact | 61, 68, 69 | 31 to 32 | 36.0 / 33.7 | 35 / 82 (65) | 37 / 24 (29) |
| Node, no second isolate, Preact, `--lite-mode` | 57, 88, 89 | 44 to 60 | 20.6 / 9.1 | 34 / 89 (51) | 44 / 21 (18) |

Reading it:

- **Among Node and Bun variants, start-up differences are within the noise** except where they
  are large: removing the second isolate saves 5 to 10 ms of wall time; the libnode launcher is
  30 to 40 ms slower; QuickJS-ng reaches the first frame in about half Node's wall time.
- **Per interaction, Node and Bun are the same in every design** (Rune's main thread dominates:
  12 to 14 ms of the 16 to 18). Bun's JavaScript thread does a little less than Node's.
- **`--lite-mode` doubles the JavaScript per interaction and saves no start-up**: rejected.
- **QuickJS-ng pays on every interaction**: about 6 times V8's JavaScript time on the one-row change
  (29 against 5 ms; of it 5 ms is SQLite rows crossing as JSON, against 2.7 ms on Node, and the
  rest is React reconciling the 1,000-row list in an interpreter), twice on widening the filter
  (53 against 25 to 27 ms of JavaScript) and three times on mounting 300 components (24 against
  7 to 9 ms). The total CPU per interaction is closer (Rune's share does not change): 36 to 38
  against 16 to 18 ms for the one-row change, the same for the filter, and the time from the
  write to the new frame was 21 to 24 ms against 14 to 20 (`write_to_frame_ms` in the files).
- **Preact does not help on QuickJS-ng** (its diff in an interpreter costs as much as React's), and
  the Preact row on Node is confounded by `--lite-mode`, which was in that variant; step 3 measured
  Preact on Node properly.

## Step 2: other runtimes

What each runtime needs to run this layer: a way to call the Rust host (Node-API, an FFI, or being
embedded in it), a second thread or being embedded (Rune takes the main thread), a synchronous
SQLite (or one the host provides), timers, and a file watcher (or one the host provides).

### QuickJS-ng embedded in the Rust host (measured)

`opt/qjs/`: one binary, `qjs-rune` (40.6 MB, of which Rune is nearly all: the addon alone is
40.2 MB). Rune runs on the main thread through the host crate's new `embed` module (the same code
the addon wraps; `host/` builds without Node-API when its `napi` feature is off); QuickJS-ng 0.18
through `rquickjs` 0.15 runs on a second thread with a small event loop (Rune's events, timers,
promise jobs, a watch thread, the probe socket). What Node gave the app comes from `__host`
functions in Rust: SQLite (`rusqlite`, bundled SQLite, rows as JSON), an inotify watch, file reads,
process figures, and a Unix socket for the probe. The **same app source** runs: the bundle is built
with `--target qjs`, which swaps `platform.ts` (the runtime seam) for `opt/qjs/platform-qjs.ts` and
resolves `node:path`, `node:fs`, `node:net`, `node:module` and `node:url` to small shims
(`opt/qjs/shims/`, only what the app and live-query use). Every benchmark interaction runs on it through the
probe and reaches a presented frame (the proof's own functional checks, `dev/checks.py`, were not run on
this host); the app's code and React are unchanged.

Results (`s12-qjs-*.json`, the interleaved table):

- **Memory: the same as pure Rune.** With one arena, 40 MB for one app and +11 to 12 per further
  app (pure Rune: 40 and +12); 54 MB at 1920x1080. With the default allocator 79 MB and +50
  (arenas, as for everything else). The JavaScript heap with React and the app is 1.4 MB.
- **Start-up: about half Node's.** 14 to 24 ms of wall time and 38 to 53 ms of CPU in a quiet
  period (`s12-qjs-default.json`), 31 to 37 ms of wall in the interleaved rounds against 53 to 73
  for Node. The bundle's parse and evaluation take about 1 ms of the JavaScript thread's 16.
- **Per interaction: slower JavaScript**, as above: 6 times V8 on the one-row change, 2 to 3 times
  on the heavier ones; in total CPU about twice for the one-row change and the same for the
  filter, because Rune's share is unchanged.
- **Idle**: 2 to 4 wake-ups a second, no CPU (the host's own, as for Node).
- **Ships**: one 40.6 MB binary (Rune and the engine) and the 183 KiB bundle, against Node's 153
  MB runtime and 40 MB addon.
- **Lost**: everything in Node's standard library that the shims do not provide (see the
  two-tier design below), npm packages that need it, Node-API addons, the JIT, and Node's
  inspector (QuickJS-ng ships no debugger protocol, as far as we read; a debugger would have to be built).
  Hot reload was not ported (the proof's uses Vite's module runner on Node); on this host it would
  be a reload of the bundle with React Refresh's runtime, which QuickJS-ng can run, but it is
  not built.

### JavaScriptCore embedded in the Rust host (measured, with a caveat)

`opt/jsc/`: the same design with Fedora's `javascriptcoregtk-6.0` (2.54, with its JIT). Its public
API on Fedora is the GObject one (`jsc/jsc.h`), which evaluates classic scripts only, so the bundle
is an IIFE and the opt entry avoids top-level await. A 70-line C glue exposes three natives
(`__hostCall(name, argsJson)`, `__hostApply`, `__hostNow`); the rest is the QuickJS host's code
(`opt/qjs/src/common.rs`) and prelude. It runs the app: start-up 100 ms CPU default and 71 ms one
arena, PSS 115 MB default and **47 MB with one arena, +25 to 31 per further app**
(`s2-jsc-*.json`), JavaScript per one-row change about the same as Node. Two problems not traced
(time box): at idle the process wakes 54 to 100 times a second and uses 2 to 5 % CPU (our event loop
logs nothing and its thread is mostly idle; the activity is in Rune's main thread and
JavaScriptCore's own threads, cause not found), and the heavier tests timed out. It also brings 33 MB of
`libjavascriptcoregtk` and 32 MB of ICU data, and it is **LGPL-2.1** (linked dynamically here; no
code copied). Not a candidate as it stands; listed because it bounds what a JIT engine embedded
directly costs.

### Deno (measured)

Deno 2.9 runs the proof's launcher, addon and bundle **unchanged** (Node-API and `worker_threads`
compatibility, `node:sqlite`). It is the heaviest: PSS 147 MB, +83 to 86 per further app,
CPU to first frame 120 ms in a period when Node measured 92 (`s2-deno-default.json`; compare by
Rune's view time: 3.7 ms against Node's 3.6). MIT. Its update check was turned off
(`DENO_NO_UPDATE_CHECK=1`); it has no telemetry that we found.

### Fedora's libnode with a native launcher (measured)

See step 1 (removing the second isolate).

### Not measured, read only

- **LLRT** (Apache-2.0; read from its documentation and its module list): no Node-API or `dlopen`,
  no `worker_threads`, no `node:sqlite`. It can only run the layer if the host embeds it, and it is
  not built to be embedded (it is a Lambda runtime binary on QuickJS). Embedding QuickJS-ng
  directly, as above, is the same engine without LLRT's Lambda-oriented modules.
- **txiki.js** (MIT; read): QuickJS-ng with libuv; it has an FFI (`tjs:ffi`) and workers, so it
  could load the host as a C library (the host now exports `rune_react_run_main`) and receive
  events through a callback, and it has SQLite built in. It would give an app developer a
  libuv event loop and more of a standard library than our host; the JavaScript engine and so the
  per-interaction cost would be the QuickJS figures above. Not built (time).
- **Hermes** (MIT; read): an embedding through JSI in C++ with precompiled bytecode. Static
  Hermes compiles typed JavaScript ahead of time. It would need a C++ shim between the Rust host
  and JSI and a Hermes build for aarch64 Fedora (from source; no Fedora package). Bytecode would
  remove the parse cost, which on QuickJS-ng is already about 1 ms for this bundle. Not built
  (time).
- **Bun cannot be embedded** (read): it has no embedding API; the only ways in are the `bun`
  binary and its single-file executables. JavaScriptCore, which Bun uses, can be embedded (above).

### A two-tier design

A light embedded engine by default and Node or Bun for apps that ask for full system APIs, both
speaking the same patch protocol, already works in this round: **the same app source runs on
Node, Bun, Deno, QuickJS-ng and JavaScriptCore**, with only the build target changing. For one
**bundle** (not just one source) to run on both, these would have to hold:

- The app imports nothing from Node directly; it uses a small platform module (here
  `rune-react/platform` and the shims: path, a few fs calls, SQLite, a watch, timers) that each
  tier provides. Today the bundle for Node imports `node:*` modules natively, and the QuickJS
  bundle compiles the shims in, so they are two bundles from one source.
- The bundle is one format both load: an ES module without top-level await works on Node, Bun
  and QuickJS-ng; JavaScriptCore's GObject API would need a classic script.
- Synchronous SQLite with the same API on both (here `node:sqlite`'s shape over rusqlite).
- The developer is told which tier an app runs on, because the other Node APIs (child processes,
  sockets, `fs` beyond reads, npm packages that use them, native addons) exist only on the
  full tier.

What an app developer loses on the light tier, in this host: every Node module other than the
shims (`child_process`, `net` servers and clients, `http`, `crypto`, `stream`, `worker_threads`,
most of `fs`), npm packages that depend on them, Node-API addons, the inspector protocol, and the
JIT (see the heavier interactions). The host can add any of these as `__host` functions; each is
work and API surface we would own.

### A shared runtime

`opt/shared/`: N copies of the app as workers of one Node or Bun process, each rendering into a
stub host (ops accepted and dropped), against N separate processes of the same harness. The
JavaScript side of each further app (`shared-*.json`):

| | each further app, one process | each further app, own process |
| --- | --- | --- |
| Node, default | 10 to 16 MB | 33 to 34 MB |
| Node, one arena | 10 to 14 MB | 22 to 24 MB |
| Bun, default | 13 to 15 MB | 27 to 32 MB |
| Bun, one arena | 10 to 13 MB | 16 to 19 MB |

To that add Rune's own cost per window, about 11 to 12 MB with one arena (the QuickJS and pure Rune
figures; an estimate for this case, since our host has one window per process and was not changed
to have several). So a shared Node runtime would bring a further React app from about 30 to about
22 to 26 MB (estimate), still twice QuickJS-ng's or pure Rune's 11 to 12 MB, and it costs:

- **Crashes**: a crash in native code (Rune, the addon, the runtime) or the process running out
  of memory ends every app in it. A JavaScript exception or a stuck loop stays in its worker.
- **Isolation**: all apps share one process, one user and one set of OS permissions, so the
  per-app sandboxes and containers the OS plans would not separate them; isolates separate
  JavaScript heaps, not system access.
- **Host work**: Rune's host would need several windows in one process, each bound to a worker.
- Scheduling: apps share the runtime's GC and platform threads.

## Step 3: the React Compiler and React replacements

Done by a second agent in this round; the method, the full table and every detail are in
[`opt/renderers/README.md`](renderers/README.md), results in `opt/results/s3-*.json` (Node 26, the
proof's design, three passes). In short:

| | React (proof) | React + compiler | React, no `memo` | compiler, no `memo` | Preact (compat) | Solid (universal) |
| --- | --- | --- | --- | --- | --- | --- |
| bundle / renderer's share (KiB) | 183 / 147 | 194 / 148 | 182 / 147 | 194 / 148 | 57 / 26 | 52 / 27 |
| JS heap after GC (MB) | 6.6 | 6.6 | 6.6 | 6.6 | 6.0 | 5.9 |
| CPU to first frame, median over passes (ms) | 61 to 111 | 71 to 110 | 89 to 118 | 61 to 107 | **50 to 77** | 67 to 96 |
| one-row change: JS thread (ms) / components run | 1.4 to 2.2 / 1 | 1.9 to 5.5 / 1 | 4.3 to 9.5 / **1,000** | 2.5 to 6.9 / **1,000** | 1.9 to 3.2 / 1 | 2.8 to 4.5 / 0 |
| ops and bytes per interaction | reference | same | same | same | **same** | same but 2 cases (+6 %, +2 ops) |
| hot reload, save to frame, state kept | 13 to 23 ms, yes | 37 to 61 ms, yes | – | – | 18 to 31 ms, yes | 28 to 76 ms, **no** in the edited component |
| what a React developer unlearns | – | nothing; side effects in render silently turn it off | – | – | nothing in this app | components run once, signals, `props.x`, `<For>`/`<Show>` |

- **The React Compiler does not replace `memo` on list rows.** It memoises inside a component, not
  at its boundary: when one row changes, the result array is new, so all 1,000 row components run
  (each returns its cached element and the patch is still one op). With `memo` one runs. The
  compiler costs 11 KiB of bundle, slows dev start-up from 335 to 856 ms and hot reload from about
  20 to about 50 ms (Babel in the pipeline). It also silently skipped four components that write a
  global during render until the build rewrote those lines. For this app it buys nothing measurable;
  for apps written without hand memoisation it would cut re-render work inside components.
- **Preact runs the proof's app unchanged**, sending exactly React's ops (18,122 over the check
  script), with a 52-line adapter over a shared 370-line bridge (`bridge.ts`, which Solid also uses) (a DOM-shaped fake `document`).
  It saves 125 KiB of bundle, 0.6 MB of JS heap and the most start-up CPU of the three, and its
  hot reload keeps state. On Node that saving is lost in a 100 MB process; on QuickJS-ng it
  matters more (step 4).
- **Solid is not faster here**: no component runs on a one-row change, but reconciling a 1,000-row
  store costs more JavaScript than React's diff of one memoised row, and filtering through store
  proxies is the slowest. Its hot reload loses the edited component's state, and its JSX types
  clash with ours (the port has its own JSX namespace).
- All six variants have the same idle behaviour (the host's 2 to 4 wake-ups a second).

## The comparison table

800x600, CPU painter. Memory is PSS in MB, `default` configuration / one arena (`single`). CPU to
first frame and the interactions are from the interleaved rounds (median over rounds of each
round's minimum, and speed-adjusted medians) where the variant was in them, otherwise from its own
run and marked (\*), which is only comparable within about a factor of two. JS: the JavaScript
thread alone.

| variant | one app | each further app | CPU / wall to first frame (ms) | one-row change, all / JS (ms) | filter widen, all / JS (ms) | 300-component mount JS (ms) | idle wake-ups/s | ships | lost against the proof |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| **pure Rune demo** (the Rune proof's `rune-demo`) | 71 / 40 | 44 / 12 | 25 CPU (from the Rune proof's README, not re-measured) | 5 to 17 all (Rune proof) | – | – | 2 to 4 (Rune proof) | 39 MB binary | React, TypeScript, hot reload |
| Node, the proof's design (baseline) | 121 / 79 | 79 to 85 / 34 to 37 | 103 / 53 to 73 | 16.5 / 4.8 | 73 / 27 | 8.6 | 4 | 153 MB runtime + 40 MB addon + 183 KiB | – |
| Bun, the proof's design | 127 / 89 | 65 / 26 to 27 | 80 / 47 to 60 | 17.2 / 3.3 | 76 / 19 | 5.9 | 87 | 107 MB + 40 MB + 183 KiB | – |
| Node, no second isolate (Linux) | 134 / 72 | 66 to 67 / 29 to 31 | 96 / 47 to 63 | 16.8 / 4.8 | 69 / 25 | 7.4 | 2 | as Node, addon with patched Rune | macOS (window off the main thread) |
| Bun, no second isolate (Linux) | 119 / 83 | 58 to 63 / 21 to 22 | 92 / 39 to 53 | 18.6 / 3.4 | 64 / 16 | 4.9 | 76 | as Bun | macOS |
| **Bun, no second isolate, one arena, quiet GC** (`bun-at-quiet`) | 83 (arena set) | 21 to 22 | 90 / 50 to 51\* | 20.2 / 3.8 (its own rounds against the same without quiet GC, 19.3 / 3.8, `interleaved-step4b.json`) | 79 / 21 | 6.6 | **6.5** | as Bun | macOS |
| **Node, no second isolate, one arena** (`node-at-arena1`) | 94 (arena set) | 25 | 70 / 45 to 48\* | 21.3 / 5.7\* | 76\* | – | 2.6 | as Node | macOS |
| Node, start-up snapshot (no second isolate) | 131 / 89 | 71 to 74 / 30 to 31 | 67 / 43 to 59 | 16.1 / 4.7 | 74 / 27 | 9.0 | 2 | + 8 MB blob | macOS; build step per app |
| libnode launcher (Node 24, one isolate) | 133 / 92 | 67 to 68 / 25 | 127 / 95 to 98 | 18.5 / 5.5 | 77 / 28 | 10.1 | 3 | 87 MB libnode + 68 KB launcher + 40 MB | nothing on Linux or macOS, but start-up is slower (untraced) |
| Bun single-file executable, bytecode (no second isolate) | 118 / – | 56 to 57 / – | 78\* / 39 to 41\* | 23\* / 4\* | 82\* | – | 91 | 112 MB executable + 40 MB addon | macOS |
| Deno (proof's design, unchanged) | 147 / – | 83 to 86 / – | 120\* / 87 to 88\* | 25\* | 82\* | – | 2 | 88 MB + 40 MB | – (heavier) |
| JavaScriptCore embedded | 115 / 47 | 64 to 71 / 25 to 31 | 91 / 49 | 21.0 / 5.2 | timed out | timed out | 54 to 100 (untraced) | 39 MB binary + 33 MB libjsc + 32 MB ICU | Node's APIs; LGPL dependency |
| **QuickJS-ng embedded** | 79 / **40** | 50 to 51 / **11 to 12** | **67 / 33 to 37** | 38.2 / 28.6 | 73 / 53 | 24 | 2 to 4 | **40.6 MB binary** + 183 KiB | Node's APIs beyond the shims, npm packages that need them, addons, the JIT, the inspector; hot reload not built |
| QuickJS-ng with Preact | 77 / – | 49 to 50 / – | 68 / 31 to 32 | 36.0 / 33.7 | 82 / 65 | 29 | 2 | 40.6 MB + 57 KiB | as above, and React itself (compat) |

Sources: `pure-rune-*.json`, `s0-*.json`, `s12-*.json`, `s2-*.json`, `s4-*.json`, the
interleaved files in `opt/results/il/` and `il4/`. The proof's own figures for comparison: Node
141 / 101 MB, Bun 129 / 92 MB, CPU to first frame 152 and 131 ms.

## Step 4: the two final combinations

The best combination keeping real React on Node or Bun, and the best overall, each measured in
full (`s4-*-default.json`, `s4-*-shipped.json`, `il4/`; `default` configuration with the settings
in the variant's environment):

- **React on Bun: `bun-at-quiet`**: Rune off the main thread (Linux patch), the app on Bun's main
  thread with no worker, one malloc arena, JavaScriptCore's GC on one marker and not concurrent.
  (The Node equivalent, `node-at-arena1`, is 10 MB larger per process and 3 to 4 MB per further
  app, with more JavaScript per interaction and fewer idle wake-ups.)
- **Overall: `qjs-arena1`**: React unchanged on QuickJS-ng embedded in the Rust host, one arena.

| | proof, Node | proof, Bun | **React on Bun, best** | React on Node, best | **QuickJS-ng, best** | pure Rune |
| --- | --- | --- | --- | --- | --- | --- |
| one app, 800x600 (MB) | 121 | 127 | **83** | 94 | **40** | 40 (one arena) |
| each further app, 800x600 | 79 to 85 | 65 | **21 to 22** | 25 | **13** | 12 |
| one app / each further, 1920x1080 | 127 / 89 to 111 | 141 / 79 | **98 / 36 to 37** | 107 / 38 to 39 | **55 / 26 to 27** | – |
| one app / each further, shipped painter, 800x600 | – | – | 163 / 58 to 59 | 171 / 60 to 61 | 122 / 49 to 50 | – |
| one app / each further, shipped painter, 1920x1080 | – | – | 175 / 71 to 72 | 184 / 74 to 75 | 135 / 63 | – |
| CPU / wall to first frame, own run (ms, min) | 92 / 60 | 90 / 50 | 91 / 50 | 70 / 45 | 67 / 33 | 25 CPU (Rune proof) |
| CPU to first frame, shipped painter (ms, min) | – | – | 104 | 128 | 89 | – |
| one-row change: all / JS (ms, own run) | 20.5 / 5.4 | 18.3 / 3.5 | 16.7 / 3.2 | 21.3 / 5.7 | 31.8 / 19.8 | 5 to 17 (Rune proof) |
| filter 1,000 rows, narrow / widen (ms) | 34 / 53 | 33 / 76 | 30 / 50 | 41 / 76 | 37 / 90 | – |
| 300-component mount (ms) | 36 | 34 | 38 | 42 | 44 | – |
| idle wake-ups per second | 4.1 | 87 | **6.5** | 2.6 | 2.2 | 2 to 4 |
| JavaScript heap (MB) | 6.6 | 3.1 | 2.7 | 6.5 | 1.4 | – |
| threads | 25 | 33 | 27 | 26 | 22 | 17 |

Notes:

- The shipped painter in this VM is Rune's GPU path on a software Vulkan driver; its libraries
  (54 MB RSS, mostly shared) and the driver's allocations (about 35 MB of malloc heap) dominate
  every variant's memory there, and the order between variants stays the same.
- The "own run" CPU rows are single runs at different times; the interleaved rounds (above) are
  the fair comparison of start-up and interactions, and they agree with the order here: QuickJS-ng
  starts faster, the two React-on-V8/JSC combinations start alike, and QuickJS-ng does 3 to 6 times
  the JavaScript work per interaction.
- With one arena, QuickJS-ng's process measures the same as the pure Rune demo's (different apps
  on the same tab: within 1 to 2 MB).

## Recommendation

The choice is the owner's; this is what the measurements suggest, with the trade-offs.

**Whatever the runtime, take the free wins now:**

- One malloc arena for every app process, pure Rune apps included (`mallopt(M_ARENA_MAX, 1)` in
  the host at start, or the environment the session manager sets). It is the largest saving in
  this round (40 to 50 % of an app's memory) and no CPU cost showed within this machine's noise.
  Not measured: workloads with many allocating threads, where contention could appear.
- If Bun is used: `BUN_JSC_numberOfGCMarkers=1` and `BUN_JSC_useConcurrentGC=0`.
- On Linux, Rune's event loop off the main thread (the 7-line patch, opt-in), so an app is a
  plain `node app.mjs` or `bun app.mjs` with one isolate. On macOS the window must stay on the main
  thread: keep the worker design there, or a native launcher on libnode (Node only).

**For the runtime, three stacks, in order of how much they give up:**

1. **React on Bun (or Node) with the wins above.** 83 MB for one app, 21 to 22 MB per further
   app, 45 to 60 ms to the first frame; full Node APIs and npm, the proof's hot reload and
   tooling, fastest JavaScript per interaction. Bun is lighter per app than Node (21 against 25
   MB) and does a little less JavaScript per interaction; Node idles quieter without settings,
   can be embedded (libnode) and is the reference implementation of the APIs. Gives up: twice pure
   Rune's memory per app and 3 to 4 times its start-up CPU, permanently.
2. **Two tiers on one source: QuickJS-ng embedded by default, Node or Bun for apps that ask for
   full system APIs.** Default apps cost what pure Rune apps cost in memory (13 MB per further
   app) and start in about half the time. Gives up, for default-tier apps: 3 to 6 times slower
   JavaScript (noticeable only for JavaScript-heavy work: the one-row change's frame came 21 to 24 ms
   after the write against 14 to 20 on Node; filtering 1,000 rows took the same total CPU), Node's library and npm packages that need
   it, a debugger, and hot reload until it is built for the embedded host. It also means owning a
   second platform layer (the host functions and shims) and keeping both tiers' APIs in step.
3. **QuickJS-ng only.** As 2 without the full tier: simplest, lightest, and it contradicts the
   owner's earlier wish (D44) that apps run in an ordinary Node or Bun process with full system
   APIs.

If the default apps of the desktop (settings, files, panels, small utilities) are mostly UI over
host APIs, **option 2** gives the start-up time and memory the owner asked for (D47, D48) without
taking Node away from apps that need it. If most apps will need npm and system APIs, **option 1
with Bun** is the measured best while keeping one runtime. What would change this: a JIT-less
interpreter is the wrong trade for apps with heavy JavaScript (large lists rebuilt in JavaScript,
data processing); such apps belong on the full tier in option 2.

Not recommended from this round: the React Compiler for performance (no gain here; keep `memo` on
list rows), Solid (not faster, a different model, state lost on hot reload), the start-up snapshot,
V8's lite or jitless modes, Deno, JavaScriptCore embedded, a shared runtime (process isolation lost for
little or nothing once the wins above are taken: an estimated 22 to 26 MB per further app against 21 to 25). Preact is a reasonable size saving (125 KiB, 0.6 MB heap, some start-up on
Node) with no code change, but its gain is small next to the runtime's, and it is not React (no
concurrent features, different internals); not worth it on QuickJS-ng, where it was no faster.

## What could not be done

- **A quiet machine.** The host was busy throughout and its load changed the VM's speed by up to
  four times; single-run CPU figures are only comparable within about a factor of two, and
  start-up differences under about 15 ms between Node and Bun variants could not be resolved.
  The interleaved rounds and the speed adjustment are the mitigation, not a cure.
- **Not traced (time box):** why the libnode launcher starts 30 to 40 ms slower; why all the lean
  V8 flags together slow start-up; JavaScriptCore's idle wake-ups and its heavier tests timing out.
- **Not built:** txiki.js, Hermes, LLRT as a host (read only); hot reload on the QuickJS-ng host;
  Node's single executable application; a smaller launcher isolate (removed instead).
- **Estimated, not measured:** the shared runtime's per-app cost with real Rune windows (our host
  has one window per process; only the JavaScript side was measured, Rune's per-window share is
  taken from the QuickJS and pure Rune figures).
- **Not measured:** step 3's renderers on Bun and in the `single` configuration; Preact on Node
  without the second isolate and without `--lite-mode`; the runtime floor's PSS with a Node worker
  alive (the measurement failed; CPU is measured); anything on macOS; the CPU of pure Rune
  re-measured in this round (its memory was).
- **Not separated:** inside Node's main thread at start-up, Node's own boot, the launcher isolate,
  the addon's load and Rune's start are one 41 ms figure; the floor measurements and the QuickJS
  host bound each part, they do not measure it in place.
- The QuickJS-ng bridge returns SQLite rows as JSON text, which costs about 2 ms more than
  `node:sqlite` per one-row change; building rows as QuickJS objects in Rust would remove most of
  it. Not done.

## Files

Existing files changed (the original behaviour stays the default):

- `host/Cargo.toml`, `host/src/lib.rs`: Node-API made an optional, default feature (`napi`), so
  the host also builds as a plain Rust library; a new `embed` module (`run`, `set_sink`,
  `wait_ready`, `apply`, `request`, `quit`) that the Node-API functions now wrap; `runOnThread`
  (Rune on a new thread, Linux, with the patched Rune); a C entry point `rune_react_run_main` for
  native launchers; a `marks` request returning Rune's launch marks.
- `packages/rune-react/src/reconciler.ts`: three optional start-up marks (`globalThis.__rrMark`,
  a no-op unless the opt entry sets it).
- `dev/dev-worker.mjs`: an optional React Compiler pass in dev mode (`RR_REACT_COMPILER=1`).
- `.gitignore`: this round's build outputs (`dist-opt/`, `bin/`, `addons/`, `sess*/`,
  `__pycache__/`).

New, under `opt/`:

- `app/`: the round's entry (`main.tsx`, `start.tsx`: the proof's app unchanged plus two heavier
  screens in `Heavy.tsx`: filtering 1,000 rows, and a 300-component screen), start-up marks
  (`marks.ts`), and the probe with three more ops (`probe.ts`; it reads the JS heap only on request).
- `dev/`: the driver (`bench_opt.py`, reusing `dev/bench.py`), the variants (`variants.py`), the
  queues (`run-*.sh`), the summaries (`summarize_opt.py`, `interleaved.py`, `breakdown.py`,
  `memtable.py`), `smaps.py`, `floor.py`, `wakeups.py`, `pure_rune.py`, `threadcpu.sh` (a debug
  aid), the build (`build-opt.mjs`) and the machine helpers (`sync.sh`, `m.sh`, `with-session.sh`,
  `try.sh`).
- `anythread/`: Rune off the main thread on Linux: `rune-any-thread.patch` (7 lines on Rune,
  applied to a copy, never to the shared checkout), `build.sh`, `launch-main.mjs` (plain
  `node`/`bun` with no worker), `bun-entry.mjs` (the Bun single-file executable).
- `libnode/`: the native launcher embedding Fedora's libnode (`launcher.cc`, `build.sh`).
- `snapshot/`: Node's start-up snapshot (`entry.ts`, `build.mjs`, `run.sh`).
- `qjs/`: the QuickJS-ng host (`src/main.rs`, `src/common.rs`, `src/prelude.js`), its platform
  module and shims, `build.sh`.
- `jsc/`: the JavaScriptCore host (`src/glue.c`, `src/main.rs`, `build.rs`, `build.sh`).
- `shared/`: the shared-runtime measurement.
- `renderers/`: step 3 (the React Compiler, Preact, Solid); see its README.
- `results/`: every result file quoted here.

To run any of it: `opt/dev/m.sh` syncs the worktree into the machine's copy (`~/rr-opt`) and runs a
command there; builds: `opt/anythread/build.sh`, `opt/libnode/build.sh`, `opt/qjs/build.sh`,
`opt/jsc/build.sh`, `opt/renderers/build-all.sh`; one variant:
`opt/dev/with-session.sh python3 opt/dev/bench_opt.py --variant qjs --config single`.

## Licences and telemetry

| What | Licence | Telemetry or update check |
| --- | --- | --- |
| QuickJS-ng (through `rquickjs` 0.15) | MIT | none |
| `rusqlite` (SQLite bundled: public domain), `inotify` | MIT; ISC | none |
| JavaScriptCore (Fedora `javascriptcoregtk6.0`) | **LGPL-2.1** with BSD parts: copyleft; linked dynamically, no code copied | none |
| Fedora `nodejs24` and its libnode | MIT (Node) | none |
| Deno 2.9 | MIT | update check: turned off (`DENO_NO_UPDATE_CHECK=1`) |
| Bun 1.4 (already installed) | MIT; it links JavaScriptCore (LGPL-2.1) | crash reports and some telemetry: `DO_NOT_TRACK=1` set for every run |
| LLRT 0.10 beta (downloaded, read, not used) | Apache-2.0 | none found |
| mimalloc, jemalloc (Fedora packages) | MIT; BSD-2-Clause | none |
| Preact, Solid, the React Compiler, Babel and the rest of step 3 | MIT (see `renderers/README.md`) | none |

## What is left in the machine

In the Linux machine only; nothing was installed on the Mac.

- `~/rr-opt` (4.6 GB): this round's copy of the spike with `node_modules`, the built hosts
  (`bin/qjs-rune`, `bin/jsc-rune`, `bin/rr-node`, `bin/rr-bun-app`), the addons
  (`addons/anythread.node`, `addons/main.node`), bundles (`dist-opt/`), and `at/`, a patched copy
  of the Rune checkout with its own build cache (most of the size).
- `~/rr-r` (169 MB): the step 3 copy with its `node_modules`.
- `~/rune-spike/target` (5.7 GB in all) gained this round's host and binary builds.
- `/opt/deno-v2.9.9` and `/opt/llrt-v0.10.0-beta`: downloaded runtimes.
- Fedora packages: `mimalloc`, `jemalloc`, `patch`, `nodejs24`, `nodejs24-libs`,
  `nodejs24-devel`, `gcc-c++`, `javascriptcoregtk6.0-devel` (and what they pulled in).
- No process of this round is left running.
