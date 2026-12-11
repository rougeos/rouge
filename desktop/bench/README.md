# Uniform benchmark of the UI framework candidates (Q67)

One measurement job, run the same way for every candidate, so that the four framework proofs can
be compared on start time, memory and runtime cost (D48). Background: sections 10.3 to 10.6 of
[02-desktop-environment.md](../../specs/02-desktop-environment.md).

Status: measured on 2026-12-10 on a machine under heavy, varying load. Nothing here is a decision.

## Headline

Task-list app, one instance unless noted. Memory is PSS in MB, 3 s after the first frame, in the
`single` configuration (one CPU, one malloc arena), which removes the thread-pool and arena effects
that made earlier comparisons unfair; the `default` figures are in the full tables below. Start-up
CPU is the median of 15 warm runs in each app's default configuration. GPUI runs on software
Vulkan and is not comparable with the CPU renderers.

| | Xilem | Dioxus | React, QuickJS-ng | React, Bun | React, Node | GPUI (lavapipe) | GTK 4 minimal (ref.) | GNOME Calculator (ref.) |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| PSS, 800x600 | 16 | 40 | 28 | 64 | 79 | 185 | 29 | 47 |
| PSS, 1920x1080 | 24 | 56 | 52 | 87 | 101 | 236 | 35 | 54 |
| Each further app, 800x600 (marginal PSS) | 6 | 15 to 16 | 10 | 15 to 17 | 22 | 90 | 10 to 11 | 16 to 18 |
| Each further app, 1920x1080 | 14 | 27 to 31 | 26 to 27 | 34 to 36 | 38 to 43 | 148 to 153 | 22 to 25 | 25 |
| Minimal app PSS, 800x600 / 1920x1080 | 14 / 19 | 28 / 50 | 24 / 46 | 50 / 74 | 69 / 93 | 167 / 213 | 29 / 35 | – |
| CPU to first frame, task list (ms) | 58 | 36 | 40 | 76 | 85 | 495 | – | 389 |
| CPU to first frame, minimal (ms) | 31 | 24 | 34 | 81 | 124 | 454 | 182 | – |
| CPU per one-row change, 1,000 rows (ms) | 99 to 102 | 13 to 24 | 34 to 43 | 22 to 30 | 19 to 27 | 16 to 45 (virtualised list) | – | – |
| Idle CPU / wake-ups per second | 0 / 2 | 0 / 2 | 0 / 0 | 0.1 to 0.3 % / 100 to 150 | 0 / 0 | 0 / 2 to 4 | 0 / 0 | 0 / 0 |
| Threads, default / single | 7 / 7 | 18 / 5 | 10 / 2 | 23 / 7 | 16 / 8 | 59 / 16 | 6 / 6 | 9 to 14 / 7 |
| Ships (stripped) | 20 MB binary | 35 MB binary | 26 MB binary, all in | 107 MB runtime + 22 MB addon + 0.2 MB JS | 153 MB runtime + 22 MB addon + 0.2 MB JS | 28 MB binary + Mesa | 0.07 MB + GTK | 0.9 MB + GTK |

## Plain reading

What the numbers say:

- **Xilem is the lightest by a wide margin** in memory: 16 MB for the task list at 800x600 and
  24 MB at 1080p, 6 to 14 MB for each further app, below the GTK 4 reference. Its renderer is
  single-threaded by default, but its other threads still take malloc arenas: on the quiet repeat
  run its default-configuration task list was 30 MB instead of 16.
- **Blitz (Dioxus and React) is about 2x Xilem with one thread, and grows with the window.**
  Pinned to one CPU with one arena, the Dioxus minimal app is 28 MB at 800x600 and 50 MB at
  1080p (Xilem: 14 and 19); each further Dioxus app costs 8 to 16 MB at 800x600 and 27 to 31 MB at
  1080p (Xilem: 4 to 6 and 14 to 18).
- **With the default thread pools, memory depends on how busy the machine is.** vello_cpu (Blitz)
  and lavapipe (GPUI) start one worker per CPU, and each worker that actually runs gets its own
  malloc arena. On a busy machine few workers run, so few arenas are created: the Dioxus minimal
  app measured 28 MB at 800x600 at load 16, and 61 MB when repeated at load 1 (anonymous memory
  5.6 against 39 MB, same 17 threads). The same effect moves every multi-threaded candidate (see
  the repeatability table): the default figures are a range, and the quiet-machine end is the
  realistic one for a desktop. Pinned figures repeat to within about 2 MB (GPUI excepted). Most of
  the earlier "Dioxus is twice Xilem" gap at default settings is this, as the Dioxus spike said.
- **React's cost is the JavaScript runtime, as the React spike found.** On QuickJS-ng it is at or
  below Dioxus (28 against 40 MB for the task list at 800x600 single; 52 against 56 at 1080p; 24 against 28 MB for the minimal apps). Over QuickJS-ng, Bun adds 27 to 36 MB per app and Node
  46 to 51 MB.
- **Start-up is fast for every Rust candidate and for React on QuickJS-ng**: 24 to 58 ms of CPU to
  the first frame, against 182 ms for a GTK 4 hello window and 389 ms for GNOME Calculator. Node
  needs about 85 to 125 ms and Bun 75 to 80 ms (default).
- **Runtime cost of a one-row change is low for Blitz (13 to 24 ms of CPU per change with Dioxus,
  19 to 43 ms with React) and surprisingly high for Xilem (about 100 ms at both window sizes).**
  Xilem's task list lays out all 1,000 rows in a scrolling portal; Dioxus and React also render all
  1,000 rows; GPUI's list is virtualised, so its figure is not like for like. Why Xilem's change is
  so expensive was not investigated.
- **Animation:** Xilem's single-threaded vello_cpu takes 8 to 12 ms of CPU per frame for its
  effects scene; Dioxus 13 to 20 ms for its scene. The scenes differ, so this only shows that both
  hold about 50 to 60 frames per second at both sizes.
- **GPUI on software Vulkan** costs 167 to 355 MB per app, 80 to 270 MB per further app, 200 to
  500 ms of CPU to start and 34 to 157 ms per animated frame. That is lavapipe, not GPUI's
  design; a real GPU was not available, so GPUI's own cost is unmeasured.
- **Idle:** every candidate is idle at 0 % CPU. The Rust apps wake two (GPUI up to four) times a second; Bun's default
  configuration wakes 100 to 150 times a second.

What the numbers do not say:

- Nothing here is on a real GPU, and GPU-path memory (which adds the driver) was not measured.
- Start-up times are for a warm page cache and each app's own initial window size (first buffers
  ranged from 320x200 to 1280x800). A cold start was not measured.
- The task lists are four different apps with different amounts of UI; the minimal apps are the
  closest to like for like.
- Memory was read 3 s after start, not after long use; heap growth over time is not covered.
- The machine was loaded (load average up to about 18 on 9 vCPUs) and shared its kernel with
  other busy machines; pinned-configuration memory is stable between runs to a few MB (see the
  repeatability table), default-configuration memory is not, and single samples of the 2nd and 3rd instance sometimes differ by much more (noted below).

## What was measured

| Candidate | Source (branch, commit) | Minimal app | Task list |
| --- | --- | --- | --- |
| Xilem 0.5 on Masonry, own Wayland host, vello_cpu | `spike/kit-xilem` c1caa7b | `apps/xilem-min.rs`, added for this benchmark (label and button) | `kit-demo`, Tasks screen |
| GPUI 0.3.0 | `spike/kit-gpui` 3dfbb28 | the spike's `hello` (label and click counter) | `demo`, Tasks tab |
| Dioxus Native 0.8 alpha on Blitz | `spike/kit-dioxus` 8919226 | `apps/dioxus-min.rs`: the spike's `minimal` crate with a heading and a button added (the spike's own was one `div`) | `rouge-dx-demo --tab tasks` |
| React 19 in TypeScript on Blitz | `spike/react` 08ba502 | the spike's `hello` bundle (heading and button) | the spike's `app` bundle on the Tasks tab (`apps/react-rows.tsx` wraps it for the row test) |
| Reference: GTK 4.22 in C | `apps/gtk-min.c` | label and button, `GSK_RENDERER=cairo` | – |
| Reference: GNOME Calculator 50 | Fedora package | – | the app itself, `GSK_RENDERER=cairo` |

React was run on three hosts: Node 26.15, Bun 1.4.5 and the spike's embedded QuickJS-ng host
(`qjs-host`). Deno was not run.

Every binary is the spike's existing release build, stripped (`strip`), copied out of the machine
it was built in. The two new minimal apps were built as one extra binary each against the spike's
existing build cache (`build-extra.sh`); no spike was otherwise rebuilt.

## Method

**Machine.** One OrbStack Linux machine (Fedora 44, aarch64, 9 vCPUs, 16 GB, Apple Silicon host,
no GPU). The host was under heavy unrelated load throughout; the 1-minute load average inside the
machine is recorded beside every sample in the raw data, and ranged from about 1 to 18 on 9 vCPUs
(the host's own load average was far higher, about 170 at the start).

**Compositor.** One headless sway 1.11 session (`session.sh`) with the pixman renderer, output
`HEADLESS-1` at 1920x1080, scale 1, no borders, its own runtime directory and its own D-Bus
session bus. A rule makes every new window floating at a fixed size, at position 0,0:
`for_window [all] floating enable, resize set W H`. All runs were made twice, with the session
started for 800x600 windows and for 1920x1080 windows. The size each window actually reached is
read back from sway and recorded (all reached the target size).

**Renderer.** CPU rendering everywhere except GPUI, which has no CPU renderer and draws through
Mesa's lavapipe (software Vulkan). GPUI's numbers are therefore software-Vulkan numbers and are
not comparable to a CPU renderer; they are flagged in every table.

**Two configurations.**

- `default`: as shipped, with the CPU renderer selected (`KIT_RENDERER=cpu`,
  `ROUGE_RENDERER=cpu`, `GSK_RENDERER=cairo`). Xilem's vello_cpu is single-threaded by default;
  Dioxus and React on Blitz use vello_cpu's thread pool (available CPUs minus one, at most 8);
  lavapipe uses one thread per CPU.
- `single`: the whole process pinned to one CPU with `taskset -c 3`, `MALLOC_ARENA_MAX=1` and
  `LP_NUM_THREADS=0`. Pinning makes `available_parallelism()` return 1, so vello_cpu picks its
  single-threaded dispatcher; lavapipe renders on the calling thread; glibc keeps one malloc arena.
  Other threads (AT-SPI, tokio, Stylo, the JS runtime's own threads) still exist but share one CPU.

The thread count of each process is reported for both.

**First frame.** sway's IPC event `window` / `new` for the launched process. sway sends it when
the toplevel maps, which is on the first `wl_surface.commit` with a buffer attached. This is the
same, compositor-side definition for every candidate and needs no change to any app. Two limits:

- sway sends a 0x0 initial configure, so each app draws its first buffer at its own preferred
  size (recorded as "first buffer size"), and only then is resized to the fixed size. The
  start-up figures are therefore for each app's own initial size; the memory and "CPU to 3 s"
  figures are at the fixed size.
- That the first buffer already holds the finished content was not checked for every candidate
  (screenshots taken at the map event raced sway's own transaction and were not usable). For the
  React hosts, the app's own "first painted frame" log is shown beside the compositor figure.

**Start-up.** 16 launches per app and configuration, one at a time, each with a fresh copy of its
database; the first launch warms caches and is discarded. Wall time runs from just before
`fork`/`exec` to receipt of the map event. CPU time at first frame is the sum over the process's
threads of `/proc/<pid>/task/*/schedstat` run time, read on receipt of the event; the
`utime + stime` of `/proc/<pid>/stat` (clock ticks, includes exited threads) is in the raw data and
agrees to within a tick. CPU time is the primary figure: it does not grow much with load, while
wall time does. Minimum and median are given.

**Memory.** For each app, size and configuration: start instance 1, wait 3 s after its first
frame, read `/proc/<pid>/smaps_rollup` (RSS, PSS, USS = `Private_Clean + Private_Dirty`) and
`VmHWM` (peak RSS), then idle for 10 s; start instance 2 with all earlier instances still running,
wait 3 s, read again; then instance 3. The **marginal PSS** of instance k is the growth of the total
PSS of all running instances when it starts; this is the real cost of one more app. The USS of
instances 2 and 3 is also given. Windows are floating at the fixed size, so starting another
instance does not resize the earlier ones.

**Idle.** Over 10 s, 3 s after the first frame of instance 1: CPU time (schedstat, all threads)
and context switches (voluntary plus involuntary, summed over threads), which approximate
wake-ups.

**One-row change.** The task list with 1,000 tasks (each app's own schema, rows added to the
database it created). After 3 s idle, 100 changes, one every 100 ms, each renaming one of the
first ten (visible) tasks. For Xilem, GPUI and Dioxus the change is an `UPDATE` from another
process, which each spike's live queries detect; the React spike's live queries do not see other
processes' writes, so the same update is made inside the process through its own data layer
(`apps/react-rows.tsx`). The figure is the process's CPU time over the whole sequence divided by
the number of changes, so it includes noticing the change, re-running the query, re-rendering and
painting, however many frames that takes. Idle CPU is about zero, so it needs no correction.

**Animation.** Only the three Rust spikes have one, and they are different scenes (Xilem's Effects
screen with its spring loop, GPUI's Visuals tab with `SPIKE_ANIMATE=1`, Dioxus's Visual tab), so
this is a per-spike figure, not a like-for-like comparison. CPU time over 8 s divided by frames
presented, counted by each spike's own counter (`kitctl stats`, `SPIKE_BENCH`,
`ROUGE_FRAME_LOG`).

**Binary size.** Stripped executables, plus what must ship with them: the Node or Bun runtime,
the React addon (`react_blitz.node`) and the JS bundle. The shared libraries each process had
mapped are listed in `results/libs.txt`.

## How to run it

```sh
desktop/bench/fetch-sources.sh                    # host: extract the spike branches into build/bench/src
desktop/bench/build-extra.sh xilem                # in the Xilem build machine
desktop/bench/build-extra.sh dioxus               # in the Dioxus build machine
node desktop/bench/build-react.mjs <spike copy with node_modules> build/bench/react
# collect the release binaries into build/bench/bin/stripped (strip -o), then, in the bench machine:
desktop/bench/run-all.sh                          # all phases, both window sizes
python3 desktop/bench/summarize.py                # results/summary.md and results/libs.txt
```

The bench machine needs sway, grim, python3, gcc and `gtk4-devel`, `gnome-calculator`,
`mesa-vulkan-drivers`, and the Node and Bun runtimes.

## Results

Generated by `summarize.py` from the raw data. Columns are window size and configuration. All GPUI rows are on lavapipe (software Vulkan).

#### PSS, one instance, idle 3 s after first frame (MB)

| app | 800x600 default | 800x600 single | 1920x1080 default | 1920x1080 single |
|---|---|---|---|---|
| GTK 4 (C, Cairo) minimal: reference | 38.2 | 28.9 | 40.2 | 34.8 |
| GNOME Calculator: reference | 92.8 | 47.3 | 65.8 | 54.0 |
| Xilem minimal | 21.9 | 13.5 | 28.5 | 18.7 |
| Xilem task list | 16.4 | 16.3 | 36.6 | 23.9 |
| GPUI minimal (lavapipe) | 168.3 | 166.9 | 328.4 | 213.3 |
| GPUI task list (lavapipe) | 191.9 | 185.4 | 354.9 | 236.1 |
| Dioxus minimal | 28.2 | 27.5 | 81.8 | 50.2 |
| Dioxus task list | 42.1 | 39.9 | 91.9 | 55.7 |
| React on Node minimal | 71.7 | 69.2 | 120.8 | 92.5 |
| React on Node task list | 81.6 | 78.5 | 127.3 | 101.4 |
| React on Bun minimal | 55.1 | 50.4 | 92.3 | 73.5 |
| React on Bun task list | 65.6 | 63.8 | 104.0 | 87.0 |
| React on QuickJS-ng minimal | 24.7 | 23.5 | 64.2 | 46.0 |
| React on QuickJS-ng task list | 32.3 | 27.8 | 67.0 | 51.6 |

#### RSS, one instance (MB)

| app | 800x600 default | 800x600 single | 1920x1080 default | 1920x1080 single |
|---|---|---|---|---|
| GTK 4 (C, Cairo) minimal: reference | 49.1 | 39.6 | 50.1 | 44.5 |
| GNOME Calculator: reference | 105.6 | 60.1 | 84.8 | 73.0 |
| Xilem minimal | 27.5 | 19.1 | 32.0 | 22.2 |
| Xilem task list | 21.9 | 21.8 | 40.0 | 27.3 |
| GPUI minimal (lavapipe) | 172.8 | 171.4 | 330.4 | 215.4 |
| GPUI task list (lavapipe) | 196.5 | 189.9 | 357.0 | 238.3 |
| Dioxus minimal | 33.0 | 32.3 | 84.0 | 52.4 |
| Dioxus task list | 48.9 | 45.7 | 94.1 | 57.9 |
| React on Node minimal | 77.4 | 74.9 | 123.1 | 94.8 |
| React on Node task list | 87.4 | 84.3 | 129.6 | 103.7 |
| React on Bun minimal | 60.8 | 56.2 | 94.6 | 75.8 |
| React on Bun task list | 71.3 | 69.6 | 106.3 | 89.2 |
| React on QuickJS-ng minimal | 30.5 | 29.3 | 66.4 | 48.2 |
| React on QuickJS-ng task list | 38.0 | 33.5 | 69.2 | 53.8 |

#### USS (private memory), one instance (MB)

| app | 800x600 default | 800x600 single | 1920x1080 default | 1920x1080 single |
|---|---|---|---|---|
| GTK 4 (C, Cairo) minimal: reference | 31.9 | 22.7 | 34.8 | 29.4 |
| GNOME Calculator: reference | 85.4 | 39.9 | 52.1 | 40.4 |
| Xilem minimal | 18.8 | 10.4 | 27.1 | 17.3 |
| Xilem task list | 13.2 | 13.1 | 35.2 | 22.5 |
| GPUI minimal (lavapipe) | 165.7 | 164.4 | 327.8 | 212.7 |
| GPUI task list (lavapipe) | 189.4 | 182.8 | 354.3 | 235.5 |
| Dioxus minimal | 25.9 | 25.2 | 81.3 | 49.7 |
| Dioxus task list | 37.9 | 36.7 | 91.4 | 55.3 |
| React on Node minimal | 68.5 | 66.0 | 120.4 | 92.1 |
| React on Node task list | 78.5 | 75.4 | 126.9 | 101.0 |
| React on Bun minimal | 51.9 | 47.2 | 91.9 | 73.1 |
| React on Bun task list | 62.4 | 60.7 | 103.6 | 86.5 |
| React on QuickJS-ng minimal | 21.6 | 20.4 | 63.8 | 45.5 |
| React on QuickJS-ng task list | 29.1 | 24.6 | 66.5 | 51.2 |

#### Peak RSS (VmHWM), one instance (MB)

| app | 800x600 default | 800x600 single | 1920x1080 default | 1920x1080 single |
|---|---|---|---|---|
| GTK 4 (C, Cairo) minimal: reference | 49.1 | 39.6 | 51.2 | 46.1 |
| GNOME Calculator: reference | 105.6 | 60.1 | 84.8 | 73.0 |
| Xilem minimal | 27.5 | 19.1 | 32.0 | 22.2 |
| Xilem task list | 21.9 | 21.8 | 40.0 | 27.3 |
| GPUI minimal (lavapipe) | 172.8 | 171.4 | 330.4 | 215.4 |
| GPUI task list (lavapipe) | 199.1 | 192.1 | 357.0 | 238.3 |
| Dioxus minimal | 33.0 | 32.3 | 84.0 | 52.4 |
| Dioxus task list | 48.9 | 45.7 | 94.1 | 57.9 |
| React on Node minimal | 77.4 | 76.0 | 123.1 | 94.8 |
| React on Node task list | 87.4 | 84.3 | 129.6 | 103.7 |
| React on Bun minimal | 60.9 | 56.4 | 94.8 | 76.3 |
| React on Bun task list | 73.2 | 70.3 | 107.3 | 89.8 |
| React on QuickJS-ng minimal | 30.5 | 29.3 | 66.4 | 48.2 |
| React on QuickJS-ng task list | 38.0 | 33.5 | 69.2 | 53.8 |

#### Threads, one instance

| app | 800x600 default | 800x600 single | 1920x1080 default | 1920x1080 single |
|---|---|---|---|---|
| GTK 4 (C, Cairo) minimal: reference | 6 | 6 | 6 | 6 |
| GNOME Calculator: reference | 14 | 7 | 9 | 7 |
| Xilem minimal | 6 | 6 | 6 | 6 |
| Xilem task list | 7 | 7 | 7 | 7 |
| GPUI minimal (lavapipe) | 58 | 15 | 58 | 14 |
| GPUI task list (lavapipe) | 59 | 16 | 60 | 16 |
| Dioxus minimal | 17 | 4 | 17 | 4 |
| Dioxus task list | 18 | 5 | 18 | 5 |
| React on Node minimal | 16 | 8 | 16 | 8 |
| React on Node task list | 16 | 8 | 16 | 8 |
| React on Bun minimal | 20 | 4 | 19 | 4 |
| React on Bun task list | 23 | 7 | 22 | 7 |
| React on QuickJS-ng minimal | 10 | 2 | 10 | 2 |
| React on QuickJS-ng task list | 10 | 2 | 10 | 2 |

#### Window size actually reached (sway container), one instance

| app | 800x600 default | 800x600 single | 1920x1080 default | 1920x1080 single |
|---|---|---|---|---|
| GTK 4 (C, Cairo) minimal: reference | 800x600 | 800x600 | 1920x1080 | 1920x1080 |
| GNOME Calculator: reference | 800x616 | 800x616 | 1920x1080 | 1920x1080 |
| Xilem minimal | 800x600 | 800x600 | 1920x1080 | 1920x1080 |
| Xilem task list | 800x600 | 800x600 | 1920x1080 | 1920x1080 |
| GPUI minimal (lavapipe) | 800x600 | 800x600 | 1920x1080 | 1920x1080 |
| GPUI task list (lavapipe) | 800x600 | 800x600 | 1920x1080 | 1920x1080 |
| Dioxus minimal | 800x600 | 800x600 | 1920x1080 | 1920x1080 |
| Dioxus task list | 800x600 | 800x600 | 1920x1080 | 1920x1080 |
| React on Node minimal | 800x600 | 800x600 | 1920x1080 | 1920x1080 |
| React on Node task list | 800x600 | 800x600 | 1920x1080 | 1920x1080 |
| React on Bun minimal | 800x600 | 800x600 | 1920x1080 | 1920x1080 |
| React on Bun task list | 800x600 | 800x600 | 1920x1080 | 1920x1080 |
| React on QuickJS-ng minimal | 800x600 | 800x600 | 1920x1080 | 1920x1080 |
| React on QuickJS-ng task list | 800x600 | 800x600 | 1920x1080 | 1920x1080 |

#### Marginal PSS of the 2nd / 3rd instance (MB): growth of total PSS

| app | 800x600 default | 800x600 single | 1920x1080 default | 1920x1080 single |
|---|---|---|---|---|
| GTK 4 (C, Cairo) minimal: reference | 22.4 / 20.9 | 11.0 / 10.0 | 30.8 / 34.6 | 22.4 / 24.5 |
| GNOME Calculator: reference | 18.6 / 23.4 | 18.3 / 16.5 | 35.5 / 33.8 | 24.9 / 25.1 |
| Xilem minimal | 16.2 / 10.0 | 4.4 / 4.1 | 20.4 / 22.1 | 16.2 / 18.2 |
| Xilem task list | 5.8 / 5.7 | 5.8 / 5.7 | 22.0 / 18.5 | 13.9 / 13.7 |
| GPUI minimal (lavapipe) | 81.4 / 83.0 | 81.9 / 86.6 | 259.3 / 136.7 | 140.4 / 148.1 |
| GPUI task list (lavapipe) | 92.0 / 91.2 | 89.5 / 90.9 | 271.7 / 272.1 | 147.7 / 152.7 |
| Dioxus minimal | 11.0 / 8.8 | 8.1 / 7.9 | 55.2 / 59.1 | 26.6 / 28.7 |
| Dioxus task list | 17.2 / 17.2 | 15.5 / 15.2 | 61.9 / 65.5 | 27.2 / 30.9 |
| React on Node minimal | 19.9 / 20.6 | 20.2 / 19.7 | 61.9 / 68.1 | 35.6 / 38.6 |
| React on Node task list | 33.7 / 24.9 | 22.4 / 21.5 | 65.3 / 68.8 | 37.7 / 42.8 |
| React on Bun minimal | 12.9 / 6.2 | 13.1 / 11.9 | 47.3 / 51.8 | 29.5 / 33.7 |
| React on Bun task list | 19.9 / 21.2 | 17.3 / 15.1 | 52.8 / 55.0 | 33.8 / 36.0 |
| React on QuickJS-ng minimal | 9.4 / 9.2 | 8.2 / 7.9 | 23.4 / 45.9 | 25.9 / 29.5 |
| React on QuickJS-ng task list | 12.4 / 11.9 | 10.4 / 10.1 | 44.0 / 44.7 | 27.0 / 25.9 |

#### USS of the 2nd / 3rd instance (MB)

| app | 800x600 default | 800x600 single | 1920x1080 default | 1920x1080 single |
|---|---|---|---|---|
| GTK 4 (C, Cairo) minimal: reference | 17.5 / 16.8 | 6.1 / 6.1 | 25.2 / 25.5 | 14.3 / 15.2 |
| GNOME Calculator: reference | 14.9 / 20.3 | 14.4 / 13.5 | 25.6 / 25.0 | 15.1 / 16.1 |
| Xilem minimal | 13.8 / 7.8 | 1.9 / 1.9 | 19.8 / 21.7 | 11.6 / 9.9 |
| Xilem task list | 3.5 / 3.5 | 3.4 / 3.4 | 21.4 / 18.1 | 13.3 / 13.3 |
| GPUI minimal (lavapipe) | 94.5 / 80.4 | 76.0 / 81.5 | 247.2 / 120.9 | 132.2 / 132.1 |
| GPUI task list (lavapipe) | 89.4 / 87.8 | 85.8 / 85.2 | 259.9 / 256.1 | 135.8 / 136.7 |
| Dioxus minimal | 9.4 / 7.4 | 6.6 / 6.6 | 58.9 / 58.9 | 30.3 / 28.5 |
| Dioxus task list | 13.8 / 13.9 | 13.1 / 13.0 | 65.6 / 65.3 | 30.8 / 30.7 |
| React on Node minimal | 19.2 / 18.8 | 18.0 / 18.4 | 65.6 / 67.9 | 39.3 / 38.4 |
| React on Node task list | 35.5 / 22.7 | 19.9 / 19.3 | 69.0 / 68.7 | 41.4 / 42.6 |
| React on Bun minimal | 11.2 / 11.0 | 11.8 / 9.7 | 51.3 / 51.6 | 33.5 / 33.6 |
| React on Bun task list | 18.9 / 18.7 | 17.9 / 14.8 | 56.2 / 56.6 | 37.6 / 37.8 |
| React on QuickJS-ng minimal | 6.9 / 7.0 | 5.7 / 5.7 | 31.0 / 45.6 | 29.6 / 29.3 |
| React on QuickJS-ng task list | 9.8 / 9.4 | 7.9 / 7.9 | 47.6 / 44.5 | 30.7 / 29.7 |

#### Idle over 10 s: CPU % of one core (utime+stime ticks) / context switches per second (n/a: a thread exited during the window)

| app | 800x600 default | 800x600 single | 1920x1080 default | 1920x1080 single |
|---|---|---|---|---|
| GTK 4 (C, Cairo) minimal: reference | 0.00 / 0.0 | 0.00 / 0.1 | 0.00 / 0.0 | 0.00 / 0.1 |
| GNOME Calculator: reference | 0.40 / n/a | 0.00 / 0.0 | 0.00 / 0.0 | 0.00 / 0.0 |
| Xilem minimal | 0.00 / 2.0 | 0.10 / 2.0 | 0.00 / 2.0 | 0.00 / 2.0 |
| Xilem task list | 0.00 / 2.1 | 0.00 / 2.0 | 0.00 / 2.0 | 0.00 / 2.0 |
| GPUI minimal (lavapipe) | 0.00 / 4.0 | 0.00 / 4.0 | 0.00 / 4.0 | 0.00 / 2.0 |
| GPUI task list (lavapipe) | 0.00 / 2.0 | 0.00 / 2.0 | 0.00 / 4.0 | 0.00 / 2.0 |
| Dioxus minimal | 0.00 / 2.0 | 0.00 / 2.0 | 0.00 / 2.0 | 0.00 / 2.0 |
| Dioxus task list | 0.00 / 2.0 | 0.00 / 2.0 | 0.00 / 2.0 | 0.00 / 2.0 |
| React on Node minimal | 0.00 / 0.0 | 0.00 / 0.0 | 0.00 / 0.0 | 0.00 / 0.0 |
| React on Node task list | 0.00 / 0.0 | 0.00 / 0.0 | 0.00 / 0.0 | 0.00 / 0.0 |
| React on Bun minimal | 0.30 / 131.1 | 0.10 / 4.3 | 0.10 / 104.1 | 0.20 / 6.1 |
| React on Bun task list | 0.20 / 146.0 | 0.20 / 1.9 | 0.30 / 113.4 | 0.10 / 6.1 |
| React on QuickJS-ng minimal | 0.00 / 0.0 | 0.00 / 0.0 | 0.00 / 0.0 | 0.00 / 0.0 |
| React on QuickJS-ng task list | 0.00 / 0.0 | 0.00 / 0.0 | 0.00 / 0.0 | 0.00 / 0.0 |

Memory phase load average (1 min) ranged 1.7 to 17.8 on 9 vCPUs.

#### Start-up to first frame (warm, 15 runs)

| app | config | runs | CPU ms min | CPU ms median | wall ms min | wall ms median | app's own first-paint ms (median) | first buffer size | load (1 min) |
|---|---|---|---|---|---|---|---|---|---|
| GTK 4 (C, Cairo) minimal: reference | default | 15 | 93 | 182 | 94 | 167 | – | 800x600 | 8.4–8.8 |
| GTK 4 (C, Cairo) minimal: reference | single | 15 | 89 | 133 | 93 | 145 | – | 800x600 | 8.4–8.7 |
| GNOME Calculator: reference | default | 15 | 294 | 389 | 304 | 390 | – | 360x616 | 7.9–8.4 |
| GNOME Calculator: reference | single | 15 | 242 | 267 | 265 | 336 | – | 360x616 | 7.7–7.9 |
| Xilem minimal | default | 15 | 21 | 31 | 21 | 33 | – | 800x600 | 7.5–7.5 |
| Xilem minimal | single | 15 | 19 | 25 | 19 | 29 | – | 800x600 | 7.4–7.5 |
| Xilem task list | default | 15 | 25 | 58 | 22 | 38 | – | 1000x820 | 7.3–7.5 |
| Xilem task list | single | 15 | 21 | 34 | 22 | 36 | – | 1000x820 | 7.3–7.5 |
| GPUI minimal (lavapipe) | default | 15 | 231 | 454 | 217 | 426 | – | 640x400 | 7.4–8.1 |
| GPUI minimal (lavapipe) | single | 15 | 182 | 271 | 187 | 278 | – | 640x400 | 6.7–7.2 |
| GPUI task list (lavapipe) | default | 15 | 355 | 495 | 292 | 426 | – | 1280x800 | 5.8–6.7 |
| GPUI task list (lavapipe) | single | 15 | 152 | 207 | 155 | 211 | – | 1280x800 | 5.0–5.8 |
| Dioxus minimal | default | 15 | 19 | 24 | 16 | 21 | – | 800x600 | 4.5–4.7 |
| Dioxus minimal | single | 15 | 13 | 23 | 15 | 24 | – | 800x600 | 3.9–4.5 |
| Dioxus task list | default | 15 | 32 | 36 | 28 | 33 | – | 1280x800 | 3.8–3.9 |
| Dioxus task list | single | 15 | 25 | 29 | 26 | 33 | – | 1280x800 | 3.5–3.8 |
| React on Node minimal | default | 15 | 73 | 124 | 66 | 115 | 115 | 320x200 | 3.3–3.6 |
| React on Node minimal | single | 15 | 70 | 77 | 71 | 79 | 79 | 320x200 | 3.6–4.4 |
| React on Node task list | default | 15 | 76 | 85 | 61 | 70 | 69 | 460x620 | 4.2–4.4 |
| React on Node task list | single | 15 | 51 | 68 | 52 | 68 | 67 | 460x620 | 4.2–4.2 |
| React on Bun minimal | default | 15 | 46 | 81 | 34 | 72 | 73 | 320x200 | 4.1–4.7 |
| React on Bun minimal | single | 15 | 31 | 38 | 32 | 39 | 39 | 320x200 | 4.6–4.6 |
| React on Bun task list | default | 15 | 60 | 76 | 43 | 56 | 56 | 460x620 | 4.6–4.8 |
| React on Bun task list | single | 15 | 52 | 69 | 53 | 71 | 71 | 460x620 | 4.8–5.1 |
| React on QuickJS-ng minimal | default | 15 | 28 | 34 | 26 | 32 | 33 | 320x200 | 5.1–6.9 |
| React on QuickJS-ng minimal | single | 15 | 18 | 25 | 19 | 26 | 26 | 320x200 | 6.1–6.9 |
| React on QuickJS-ng task list | default | 15 | 26 | 40 | 22 | 37 | 36 | 460x620 | 5.4–6.1 |
| React on QuickJS-ng task list | single | 15 | 25 | 32 | 26 | 33 | 33 | 460x620 | 5.4–5.6 |

#### One-row change in a 1,000-row task list: CPU ms per change (100 changes, 10 per second)

| app | 800x600 default | 800x600 single | 1920x1080 default | 1920x1080 single |
|---|---|---|---|---|
| Xilem task list | 99.7 | 101.5 | 99.3 | 99.9 |
| GPUI task list (lavapipe) | 16.7 | 16.0 | 43.8 | 45.3 |
| Dioxus task list | 12.7 | 16.6 | 24.2 | 17.5 |
| React on Node task list | 18.5 | 18.6 | 24.4 | 27.0 |
| React on Bun task list | 22.8 | 21.6 | 30.0 | 27.4 |
| React on QuickJS-ng task list | 39.7 | 36.9 | 42.9 | 33.6 |

#### Continuous animation: CPU ms per frame (frames/s, CPU % of one core), 8 s

| app | 800x600 default | 800x600 single | 1920x1080 default | 1920x1080 single |
|---|---|---|---|---|
| Xilem task list | 8.724 (54.1 fps, 47.2 %) | 7.895 (54.7 fps, 43.2 %) | 8.414 (58.6 fps, 49.3 %) | 11.705 (57.1 fps, 66.9 %) |
| GPUI task list (lavapipe) | 48.014 (23.6 fps, 113.5 %) | 33.631 (26.0 fps, 87.4 %) | 139.901 (23.7 fps, 332.2 %) | 157.254 (6.3 fps, 99.0 %) |
| Dioxus task list | 13.032 (55.9 fps, 72.8 %) | 14.956 (48.1 fps, 71.9 %) | 19.881 (56.1 fps, 111.5 %) | 19.477 (48.5 fps, 94.4 %) |

#### Repeatability at 800x600: first run / repeat run (MB)

| app | PSS default | PSS single | marginal PSS 2nd, default | marginal PSS 2nd, single |
|---|---|---|---|---|
| GTK 4 (C, Cairo) minimal: reference | 38.2 / 38.8 | 28.9 / 27.8 | 22.4 / 22.1 | 11.0 / 13.0 |
| GNOME Calculator: reference | 92.8 / 59.6 | 47.3 / 46.4 | 18.6 / 31.8 | 18.3 / 18.2 |
| Xilem minimal | 21.9 / 22.2 | 13.5 / 12.3 | 16.2 / 15.8 | 4.4 / 4.4 |
| Xilem task list | 16.4 / 30.0 | 16.3 / 16.8 | 5.8 / 19.3 | 5.8 / 6.0 |
| GPUI minimal (lavapipe) | 168.3 / 310.6 | 166.9 / 192.4 | 81.4 / 230.7 | 81.9 / 115.3 |
| GPUI task list (lavapipe) | 191.9 / 333.5 | 185.4 / 212.7 | 92.0 / 240.8 | 89.5 / 123.0 |
| Dioxus minimal | 28.2 / 60.7 | 27.5 / 29.4 | 11.0 / 42.3 | 8.1 / 8.2 |
| Dioxus task list | 42.1 / 75.3 | 39.9 / 41.0 | 17.2 / 50.2 | 15.5 / 15.8 |
| React on Node minimal | 71.7 / 101.2 | 69.2 / 70.8 | 19.9 / 49.1 | 20.2 / 19.7 |
| React on Node task list | 81.6 / 105.2 | 78.5 / 78.9 | 33.7 / 24.0 | 22.4 / 22.5 |
| React on Bun minimal | 55.1 / 70.8 | 50.4 / 52.3 | 12.9 / 32.6 | 13.1 / 14.5 |
| React on Bun task list | 65.6 / 83.8 | 63.8 / 62.8 | 19.9 / 37.9 | 17.3 / 20.7 |
| React on QuickJS-ng minimal | 24.7 / 44.1 | 23.5 / 23.7 | 9.4 / 27.6 | 8.2 / 10.6 |
| React on QuickJS-ng task list | 32.3 / 46.7 | 27.8 / 29.0 | 12.4 / 28.0 | 10.4 / 10.5 |

Swapped-out memory in the repeat run, largest over all samples: 0.0 MB.


### Binary size and what ships with it

| App | Executable, stripped | Also ships | Shared objects mapped (task list, default) |
| --- | --- | --- | --- |
| Xilem | `kit-demo` 20.1 MB; minimal 17.0 MB | – | 20 |
| GPUI | `demo` 28.1 MB; `hello` 24.9 MB | Mesa Vulkan (lavapipe, LLVM) from the system | 42 |
| Dioxus | `rouge-dx-demo` 35.2 MB; minimal 32.5 MB | – | 23 |
| React on QuickJS-ng | `qjs-host` 25.7 MB, engine included | JS bundle 0.17 MB | 23 |
| React on Bun | `bun` 107.4 MB | addon `react_blitz.node` 21.5 MB, JS bundle 0.17 MB | 25 + addon |
| React on Node | `node` 153.2 MB (227 MB for the whole Node folder) | addon 21.5 MB, JS bundle 0.17 MB | 27 + addon |
| GTK 4 minimal | 0.07 MB | GTK 4 and its stack from the system | 113 |
| GNOME Calculator | 0.87 MB | GTK 4, libadwaita and more from the system | 146 |

The lists are in `results/libs.txt` (the React addon is a `.node` file and is not in them).

## Figures to treat with care

- **Default-configuration memory** depends on load (see "With the default thread pools" above):
  the first 800x600 memory run was taken at load 10 to 18, the repeat at 1 to 8 and the 1080p run
  at 2 to 11. Compare candidates on the `single` columns.
- **Wall-clock start-up** is secondary; the load average is given beside it. CPU time is the
  primary figure and its minimum and median are close for most apps.
- **First instance in a fresh configuration** sometimes costs more than later ones (GNOME
  Calculator default at 800x600: 92.8 MB against 65.8 MB at 1080p and 47.3 MB pinned). Its
  thread count varied (9 to 14) between runs.
- **Single samples of the 2nd and 3rd instance** occasionally jump: GPUI minimal at 1080p default
  259 then 137 MB, React on QuickJS-ng minimal at 1080p default 23 then 46 MB, React on Node task
  list at 800x600 default 34 then 25 MB. Read the marginal figures as ranges.
- **Xilem's minimal app at 800x600 default** (21.9 MB) is heavier than its task list (16.4 MB);
  pinned they are 13.5 and 16.3 MB. The difference is anonymous memory (11.9 against 3.2 MB), probably malloc arenas
  of its non-render threads (AT-SPI and others); not investigated.
- **One-row change**: GPUI's list is virtualised and the others are not; React's change is made
  inside the process (its live queries do not see other processes), the others' from outside.
- **Animation**: three different scenes, frames counted by each spike's own counter; GPUI's count
  is derived from its 2-second frames-per-second log, so it is approximate.
- **Xilem minimal app**: its label is drawn in Masonry's default light text colour on the light
  background chosen here, so it is invisible in screenshots. It is laid out and painted, so the
  cost is unaffected, but the screen is not quite the same as the others'.
- **CPU time from exec to 3 s after the first frame** was recorded (`cpu_3s_ms_*` in the raw data)
  but varied too much between configurations (for example GTK 765 ms against 113 ms) to be
  trusted, and it misses threads that had already exited; it is not used.
- **Context switches** are summed over live threads only; where a thread exited during the 10 s
  window the figure is marked n/a.

## Raw data

`results/<phase>-<size>.jsonl`, one JSON object per sample, each with the load average and time.
Phases: `prep` (template databases), `memory` (also idle and shared libraries), `startup`, `rows`,
`anim`; `repeat-memory-800x600.jsonl` is a second memory run at 800x600, taken later at lower load
(it also records swapped-out memory, which was zero). `results/summary.md` is generated from them by `summarize.py`.
