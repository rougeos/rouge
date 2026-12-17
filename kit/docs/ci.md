# The framework's checks on GitHub Actions

The full checks of `kit/` run on GitHub Actions, on standard hosted runners, for every push to a
`kit/**` branch and to `main` (D79). Nobody waits for them: an agent pushes its branch, goes on
with its next piece of work, and reads the result when it is ready. The workflow is
`.github/workflows/kit.yml`; its scripts are in `kit/tests/ci/`.

## Pushing a branch and reading its result

1. Work on a branch named `kit/<task id>-<slug>` (for example `kit/t061-menu-keys`), in your own
   worktree, and push it to `origin`. Only pushes that change `kit/**`, `tools/**` or the
   workflow start a run. A new push cancels the run in progress on the same branch (never on
   `main`).
2. Read the result whenever it suits you, from the worktree:

   ```sh
   kit/tests/tools/ci status            # newest run of this branch: queued, running, passed, failed
   kit/tests/tools/ci status main       # of another branch
   kit/tests/tools/ci wait              # blocks until it ends; exits 1 if it failed
   kit/tests/tools/ci pictures shots    # pictures (arm64) of the newest finished run, into build/shots
   ```

   `status` lists every job with its result and time and, for a failed job, its FAIL lines
   pulled from the job's log. It polls GitHub no faster than every 30 seconds; the API's rate
   limit is shared by every agent, so do not loop on `status` yourself, use `wait`.
3. Every job also writes a short summary on the run's page (counts of PASS, FAIL, KNOWN and
   FIXED per stage, and every FAIL line verbatim) and uploads its logs as an artifact
   (`kit-logs-<job>-<arch>`): `gh run download <run id> --name kit-logs-behaviour-ARM64 --dir build/...`.

A red result is fixed forward on the branch, or the change is taken back. The coordinator lands a
branch when its run is green.

## What the jobs run

Five jobs per architecture, all in a Fedora 44 container (`registry.fedoraproject.org/fedora:44`)
set up like the local build machine (`kit/tests/ci/setup-fedora.sh`: sway 1.11, the software GL
and Vulkan stack of Mesa, AT-SPI, the same fonts, Python with Pillow, Node 26.15.0, the Rust
toolchain of `kit/rust-toolchain.toml`), as a user with the runner's uid.

| Job | What it runs |
| --- | --- |
| build | frees disk and adds a 24 GB swap file (`tests/ci/host-prepare.sh`); restores the renderer build of an earlier run; `crates/node-host/build-addon.sh`, `cargo build --release -p vinput`, `cargo build --release -p kit-backend-rune --example scroll_trace`; hands the three files to the other jobs |
| unit | `npm ci`, fonts, `npm run typecheck`, `cargo test -p kit-core -p kit-style-resolve -p kit-macros`, `npm test`, Cargo.lock unchanged |
| behaviour | `packages/components/test/behaviour.sh` (with the prototypes' behaviour and the settled checks), `apps/tasks/test/behaviour.sh`, `apps/canvas/test/worker.sh` (the app's thread does not stop behind a live window) |
| pictures | in one session at scale 2, `packages/components/test/snapshots.sh`; then `apps/canvas/test/restart.sh` and `apps/canvas/test/switches.sh`; the snapshot folders are uploaded as `kit-pictures-<arch>` |
| conformance | `tests/conformance/run.sh`, with the `scroll_trace` the build job made |

The test sessions run with no assistive client reading (`tests/lib/session.sh`: the AT-SPI bus
is there, IsEnabled false), as a desktop without a screen reader does, and timings are judged on
that. The conformance group `assistive` turns it on for its own windows: the accessibility checks,
`canvas.health-assistive.assistive`, and the canvas's switches measured again, printed as REPORT
lines named `.assistive` (`canvas.switch.assistive`, `canvas.first-visit.<entry>.assistive`; the
same first visits without the suffix come from `canvas.switch`). A REPORT line is a measurement
kept for comparison and judged by nobody; the job's summary lists them. What the difference is
made of: [accessibility-cost.md](accessibility-cost.md).

The four test jobs start together when the build ends. arm64 (`ubuntu-24.04-arm`) is the
reference. x86_64 (`ubuntu-24.04`) runs the same jobs and reports, but its failures do not fail
the run until it is proven.

The renderer's own test suite is never compiled or run here (nor anywhere: it is a 14 GB
compile). The renderer is only built as a dependency.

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
| behaviour | 6m52s to 7m04s |
| conformance | 8m55s to 9m06s |
| whole run, push to the last arm64 result | about 15 minutes warm, 21 cold |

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
- Nothing goes in the repository's Actions cache: the OS builds need all of it.

## What stays local

- Anything that needs macOS: the canvas natively, the macOS test VM, the Metal shaders.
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
- Counts on `main` at the time of writing (arm64 and x86_64 alike): components behaviour 248
  PASS and 3 KNOWN, Tasks behaviour 90 PASS, conformance 157 PASS, canvas restart and switches 8
  PASS each, snapshots 0 failed (67 component entries and 8 each for the prototypes and Tasks, at
  scales 1 and 2).
- Steadiness: three runs of one commit gave the same result for every check on both
  architectures (see T060's log); a check that measures frames may still be less steady on a
  busy shared runner than on a quiet machine. A check that turns out unsteady is reported, not
  loosened.
