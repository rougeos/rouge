# The framework's checks on GitHub Actions

The full checks of `kit/` run on GitHub Actions, on standard hosted runners, for every push to a
`kit/**` branch and to `main` (D79). Nobody waits for them: an agent pushes its branch, goes on
with its next piece of work, and reads the result when it is ready. The workflow is
`.github/workflows/kit.yml`; its scripts are in `kit/tests/ci/`.

## Pushing a branch and reading its result

1. Work on a branch named `kit/<task id>-<slug>` (for example `kit/t061-menu-keys`), in your own
   worktree, and push it to `origin`. Only pushes that change something under `kit/` other than
   its prose, `tools/task` or its tests, or the workflow start a run: a push that changes only
   Markdown under `kit/` (docs, READMEs, `AGENTS.md`) or the canvas README's pictures starts none,
   so it needs no `[skip ci]`; the Tasks app's fixtures (`apps/tasks/fixture/*.md`) are test data
   and do start one. A new push cancels the run in progress on the same branch (never on
   `main`).
2. Read the result whenever it suits you, from the worktree:

   ```sh
   kit/tests/tools/ci status            # newest run of this branch: queued, running, passed, failed
   kit/tests/tools/ci status main       # of another branch
   kit/tests/tools/ci wait              # blocks until the arm64 and macOS jobs have ended; exits 1 if one failed
   kit/tests/tools/ci wait --all        # blocks until the whole run has ended, x86_64 included
   kit/tests/tools/ci pictures shots    # pictures (arm64) of the newest finished run, into build/shots
   ```

   `status` lists every job with its result and time and, for a failed job, its FAIL lines
   pulled from the job's log. `wait` asks GitHub once every two minutes, no faster: the API allows 5,000 calls an hour
   for the one account every agent shares, and when they are spent every call fails for everyone
   (it happened on 2026-12-18). So do not loop on `status` yourself and never use `gh run watch`;
   use `wait`. When GitHub cannot be asked, the tool says `not known` and exits 3 (`wait` keeps
   waiting): a failed call is never a finished or a failed run.
3. Every job also writes a short summary on the run's page (counts of PASS, FAIL, KNOWN and
   FIXED per stage, and every FAIL line verbatim) and uploads its logs as an artifact
   (`kit-logs-<job>-<arch>`): `gh run download <run id> --name kit-logs-behaviour-1-ARM64 --dir build/...`.

A red result is fixed forward on the branch, or the change is taken back. The coordinator lands a
branch when its run is green.

## What the jobs run

Sixteen jobs per run: on each architecture the build and six test jobs, on arm64 the behaviour
check, and one macOS job (below). All but those two run in a Fedora 44 container (`registry.fedoraproject.org/fedora:44`)
set up like the local build machine (`kit/tests/ci/setup-fedora.sh`: sway 1.11, the software GL
and Vulkan stack of Mesa, AT-SPI, the same fonts, Python with Pillow, Node 26.15.0, the Rust
toolchain of `kit/rust-toolchain.toml`), as a user with the runner's uid.

| Job | What it runs |
| --- | --- |
| build | frees disk and adds a 24 GB swap file (`tests/ci/host-prepare.sh`); restores the renderer build of an earlier run; `crates/node-host/build-addon.sh`, `cargo build --release -p vinput`, `cargo build --release -p kit-backend-rune --example scroll_trace`; hands the three files to the other jobs |
| unit | `npm ci`, fonts, `npm run typecheck`, `cargo test -p kit-core -p kit-style-resolve -p kit-macros`, `npm test`, `tests/style-conformance/run.sh` (the two style resolvers give the same style for a class list and for components: two lines), `tools/task_test.py` (the task tool the Tasks app runs, one line per test, through `tests/ci/unittest-lines.py`), Cargo.lock unchanged |
| behaviour-1, -2, -3 | the behaviour checks in three shards (below): the parts of `packages/components/test/behaviour.sh` (the components, the prototypes' behaviour, the settled checks, the lists, the caret's height, blur), `apps/tasks/test/behaviour.sh`, `apps/canvas/test/worker.sh` (the app's thread does not stop behind a live window) |
| behaviour (arm64 only) | no container, about 10 s once the shards end: every part ran in exactly one shard and every shard passed (`tests/ci/shards.py check`); the shards' counts summed in one line, and every FAIL line |
| pictures | in one session at scale 2, `packages/components/test/snapshots.sh`; then `apps/canvas/test/restart.sh`, `apps/canvas/test/switches.sh` and `packages/components/test/cap-centring.mjs` (labels centered by their cap height, in a headless canvas of its own); the snapshot folders are uploaded as `kit-pictures-<arch>` |
| conformance | `tests/conformance/run.sh`, with the `scroll_trace` the build job made |
| macos (arm64) | on a hosted macOS runner, from the start of the run: `crates/node-host/build-addon.sh`, the native module for macOS (below) |

The test sessions run with no assistive client reading (`tests/lib/session.sh`: the AT-SPI bus
is there, IsEnabled false), as a desktop without a screen reader does, and timings are judged on
that. The conformance group `assistive` turns it on for its own windows: the accessibility checks,
`canvas.health-assistive.assistive`, and the canvas's switches measured again, printed as REPORT
lines named `.assistive` (`canvas.switch.assistive`, `canvas.first-visit.<entry>.assistive`; the
same first visits without the suffix come from `canvas.switch`). A REPORT line is a measurement
kept for comparison and judged by nobody; the job's summary lists them. What the difference is
made of: [records/accessibility-cost.md](records/accessibility-cost.md).

The six test jobs start together when the build ends. arm64 (`ubuntu-24.04-arm`) is the
reference. x86_64 (`ubuntu-24.04`) runs the same jobs and reports, but its failures do not fail
the run until it is proven.

The renderer's own test suite is never compiled or run here (nor anywhere: it is a 14 GB
compile). The renderer is only built as a dependency.

## The behaviour shards

The behaviour checks are limited by waiting (settles, sleeps, timeouts), not by processors: the
components suite took the same time alone or beside two other jobs on a faster machine (675 s
against 671 s). So they are split in shards that run in parallel, each its own job with its own
container and session, rather than run faster in one job. The table is
`tests/ci/behaviour-shards`: a shard's name and the parts it runs. The parts are those of
`packages/components/test/behaviour.sh --list` (`main`, `menus24`, `desktop`, `tables`,
`prototypes`, `settled`, `prototypes-settled`, `lists`, `caret`, `blur`) plus `tasks` and `worker`; each
belongs to exactly one shard, and the `behaviour` job fails the run when one is in no shard or
in two, when a shard did not run its parts, or when a shard's job has no entry in `kit.yml`.
Locally, any parts run alone with `behaviour.sh --only lists,blur` (or `KIT_ONLY=lists,blur`),
in the same order as a full run; with no `--only`, every part runs in one session as before.

A check added to an existing part needs nothing more. A new part is added to `behaviour.sh`'s
list and to one line of the table, and a new shard needs a line in the table and an entry in
the behaviour matrix of `kit.yml`.

Measured on 2026-12-17 (arm64; the unsplit job of runs on `main` before the split, and run
50174410524 after):

| Part | Time in one job | Shard |
| --- | --- | --- |
| `main` (the main test app: controls, menus, rings) | about 150 s | 1 |
| `menus24`, `desktop` | about 33 s and 35 s | 1 |
| `tables` | about 30 s | 3 |
| `prototypes` | 92 to 96 s | 3 |
| `settled`, `prototypes-settled` | 33 s and 40 s | 3 |
| `lists` (54 of its 111 checks glide, about 4.3 s each) | 259 to 290 s; 308 s on 2026-12-18 | 2 |
| `caret` (the caret's height, from T048) | 24 s | 1 |
| `blur` | 24 to 28 s | 1 (2 until `caret` came: `lists` grew, so `lists` is alone) |
| `tasks`, `worker` | 57 s and 42 s | 3 |

Each of those times held 10 s per app started, the whole timeout of a wait for a socket that
only the demo app opens (`tests/lib/kitapp.py`, `wait_sockets`): 140 s of the components suite.
That wait now ends as soon as the app's own sockets are there. After the split, the shards'
suites take 3m02s, 4m25s (lists alone is most of it) and 3m33s, and their jobs 3m46s to 6m04s
with the container's setup (five runs); the check 5 to 11 s. With `caret` added and the shards
re-evened (run 50192056839, 2026-12-18): suites 3m28s (shard 1), 5m06s (shard 2, `lists`
alone) and 3m42s (shard 3), jobs 4m11s to 5m50s on arm64.

Splitting further does not shorten a run today: the conformance job (9m15s to 10m16s) is the
longest one, and a run is bounded by the build plus conformance. In conformance,
`canvas.sidebar-scroll` alone takes about 83 s in nearly every run, most of it waiting up to a
minute for the canvas to show its entry count; that is the next place to look.

A run is 16 jobs and the organization runs 60 at once, shared with the OS workflows, so three
or four runs in flight fill it: at a busy moment on 2026-12-17 test jobs waited up to 4 minutes
for a runner after their build.

## The macOS job

Agents may not build on the owner's Mac, so before this job a change to the macOS branches of
the backend was first compiled when the coordinator rebuilt the owner's canvas. The job builds
the native module for macOS on a GitHub-hosted runner (`macos-15`, Apple Silicon: 3 CPUs, 7 GB,
Xcode 16.4) the way `apps/canvas/dev/build-mac` builds it on a Mac: `crates/node-host/build-addon.sh`,
a release build with the default features, against the pinned renderer, with the toolchain of
`kit/rust-toolchain.toml`. It fails the run when the module does not compile or link, and then
prints the compiler's `error` lines as FAIL lines (`ci status` shows them); otherwise it prints
one PASS line with the time and the kind of file made (a Mach-O arm64 library).

What it covers: everything of ours that is compiled for macOS into the native module (the
`#[cfg(target_os = "macos")]` code of the backend and the node host, and the renderer's macOS
code at the pin), and the link against the system frameworks. What it does not: nothing is run
or drawn there, no window, no test, no snapshot; the canvas's macOS scripts, the JavaScript
workspace and the fonts are not exercised; the Metal shaders are compiled by the renderer when
it runs, so they are not checked; x86_64 Macs are not built for. A patched renderer
(`KIT_RUNE_PATCH` in `build-mac`) is a local matter and is not built here.

It needs no other job, so it runs beside the Linux builds and does not delay them. Measured on
2026-12-17: 9m17s cold (10m52s at the next pin, on 2026-12-18; the build 8m24s, the renderer's main crate included; packing the
renderer 10 s, its upload 21 s) and 3m27s to 4m28s warm (the renderer's download 12 s and
unpacking 9 s, the toolchain 9 s, our three crates 2m43s), while a run's last arm64 Linux job
ends about 14 minutes after the push. A deliberate macOS-only type error in the backend failed
it with the compiler's error as FAIL lines while the Linux jobs of the same commit passed (run
50182099566). Hosted macOS minutes are not billed for a public repository.

## The renderer's compile on a 16 GB runner

Measured on 2026-12-17 (runs on branch `kit/t060-ci`), the renderer's compile fits a standard
runner (4 vCPU, 16 GB) without help: the largest single process (the renderer's main crate)
peaked at 5.5 GB and the whole runner at 7.0 GB, with no swap used. That is well under the about
14 GB measured on the local build machine; the cause of the difference was not looked into. The
build job still adds a 24 GB swap file (a few seconds) so that a heavier renderer degrades
instead of failing, and frees disk only if a runner image ever comes with less than 40 GB free
(the runners had 89 GB free on x86_64 and 106 GB on arm64).

| Job (arm64) | Time |
| --- | --- |
| build, cold (no renderer artifact) | 11m39s: native module 6m16s, `scroll_trace` 3m35s, packing and uploading the renderer under a minute |
| build, warm | 5m33s to 5m56s: artifact download 75 s, unpack 6 s, container 70 s, our own crates 2m45s |
| unit | 1m33s to 2m48s |
| pictures | 2m29s to 3m08s |
| behaviour shards (before the split: one job, 14m20s to 16m07s) | 3m46s to 6m04s |
| conformance | 9m15s to 10m16s |
| whole run, push to the last arm64 result, warm | 14m02s to 14m55s, median 14m47s (five runs); before the split 19m12s to 28m04s, median 20m48s (eleven runs, two on `main` that waited 4 and 9 minutes for the previous `main` run) |

Only the build differs between a cold and a warm run; the test jobs do the same work either way.
x86_64 is about the same (build 14m12s cold, 4m54s to 8m42s warm; conformance 8m43s to 9m43s).
Setting up the container takes 40 to 70 s per job, most of it `dnf` (once 211 s, when a mirror
was slow). `scroll_trace` costs minutes because cargo compiles the renderer's crates a second
time under the example's features; the same happens locally.

## What is carried, and where

- Within a run: the native module, `vinput` and `scroll_trace` go from the build job to the test
  jobs as the artifact `kit-bin-<arch>` (kept 7 days).
- Between runs: the compiled renderer (`kit/target/release` and cargo's downloaded sources) as
  the artifact `kit-renderer-<arch>-<renderer commit>-rust<toolchain>` (kept 30 days). A build
  uses the newest one from `main` or from its own branch, and makes a new one only when none
  exists, so it is rebuilt when the pin or the toolchain moves. Cargo still rebuilds whatever is
  stale in it, which is always our own crates. A run started by hand with `fresh` ignores it.
  The macOS job carries its own the same way, as `kit-renderer-macos-arm64-<renderer
  commit>-rust<toolchain>` (737 MB).
- Nothing goes in the repository's Actions cache: the OS builds need all of it.

## What stays local

- Anything that runs on macOS: the canvas natively, the macOS test VM, the Metal shaders. Only
  the native module's compile for macOS is in CI (the macOS job).
- The agents' own edit, build and test loop (until the dedicated build machine comes).
- Benchmarks (`kit/tests/bench`): a shared 4-vCPU runner is no place to measure speed.

## Known differences from the local machine

- The machine is a container on the runner, not an OrbStack machine: Fedora 44 with the same
  packages and versions (sway 1.11, Mesa's software renderers, Node 26.15.0 from nodejs.org,
  Rust 1.99.1), 4 vCPU and 16 GB, no GPU. The container needs the `SYS_NICE` capability, because
  Fedora's sway binary carries it as a file capability.
- Fonts: the same Fedora font packages as the build machine plus the fetched Inter and Fira Code.
- The session's `stop` prints "Permission denied" for the container's own processes, which run
  as another user; it is harmless.
- `npm ci` warns that esbuild's install script is not allowed; the suites pass without it, as
  they do locally.
- Counts on `main` at the time of writing (arm64 and x86_64 alike; run 50185720021, and the
  same in the shards of run 50192056839): components behaviour 468 PASS (225, 111 and 132 in the
  three shards), Tasks behaviour 90 PASS, worker 11 PASS, conformance 188 PASS and 1 KNOWN, canvas restart and switches 8
  PASS each, snapshots 0 failed (67 component entries and 8 each for the prototypes and Tasks, at
  scales 1 and 2).
- Steadiness: three runs of one commit gave the same result for every check on both
  architectures (see T060's log); a check that measures frames may still be less steady on a
  busy shared runner than on a quiet machine. A check that turns out unsteady is reported, not
  loosened.
