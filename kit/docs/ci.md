# The framework's checks on GitHub Actions

The full checks of `kit/` run on GitHub Actions, on standard hosted runners, for every push to a
`kit/**` branch and to `main` (D79). Nobody waits for them: an agent pushes its branch, goes on
with its next piece of work, and reads the result when it is ready. The workflow is
`.github/workflows/kit.yml`; its scripts are in `kit/tests/ci/`.

## Pushing a branch and reading its result

1. Work on a branch named `kit/<task id>-<slug>` (for example `kit/t061-menu-keys`), in your own
   worktree, and push it to `origin`. Only pushes that change something under `kit/` other than
   its prose, the repository's `package.json` or `package-lock.json`, an app under `apps/` other
   than its prose, the portal service (`desktop/portal`, its prose aside), `tools/task` or its tests, or
   the workflow start a run: a push that changes only
   Markdown under `kit/` (docs, READMEs, `AGENTS.md`) or the canvas README's pictures starts none,
   so it needs no `[skip ci]`; the Tasks app's fixtures (`apps/tasks/fixture/*.md`) are test data
   and do start one. A new push cancels the run in progress on the same branch (never on
   `main`). A merge of `main` into your branch does change files under `kit/`, so pushed
   as the head with git's own message it starts a run nobody asked for: give the merge commit
   `[skip ci]` in its message unless a run is wanted (three such runs were cancelled on
   2026-12-22, while eight runs waited for a runner).
2. Read the result whenever it suits you, from the worktree:

   ```sh
   kit/tests/tools/ci status            # newest run of this branch: queued, running, passed, failed
   kit/tests/tools/ci status main       # of another branch
   kit/tests/tools/ci wait              # blocks until the arm64 and macOS jobs have ended, or the first is red; exits 1 if one failed
   kit/tests/tools/ci wait --rest       # blocks until they have all ended, red or not
   kit/tests/tools/ci wait --all        # blocks until the whole run has ended, x86_64 included
   kit/tests/tools/ci x86               # a new run of the branch with the x86_64 jobs (below)
   kit/tests/tools/ci macos             # ... with the macOS job, and its checks on macOS 27 too; `ci all` with both
   kit/tests/tools/ci pictures shots    # pictures (arm64) of the newest finished run, into build/shots
   ```

   A `wait` ends at the first red job and says what still runs, so that you can begin with what is
   red (T1127: over three days the first red job had ended 8 minutes before the last one, at the
   median). A push cancels the run, and 51 of 176 red runs had two red jobs or more: read the rest
   with `wait --rest` before you push.

   `status` lists every job with its result and time and, for a failed job, its FAIL lines
   pulled from the job's log. The API allows 5,000 calls an hour for the one account every agent shares, and when
   they are spent every call fails for everyone (it happened on 2026-12-18 and 2026-12-23). So the
   runs' states come from one answer that all waits share, at most a minute old
   (`kit/tests/tools/github_runs.py`, T918), and a run's jobs are asked for once it has ended, or on
   `status`. Do not loop on `status` yourself and never use `gh run watch`; use `wait`. Straight
   after a push `status` may still show the run before it, and says as of when; `wait` takes only an
   answer asked for after it began. When GitHub cannot be asked, `status` says `not known` and
   exits 3, and `wait` says so once and goes on: a failed call is never a finished or a failed run.
3. Every job also writes a short summary on the run's page (counts of PASS, FAIL, KNOWN and
   FIXED per stage, and every FAIL line verbatim) and uploads its logs as an artifact
   (`kit-logs-<job>-<arch>`): `gh run download <run id> --name kit-logs-behaviour-1-ARM64 --dir build/...`.

A red result is fixed forward on the branch, or the change is taken back. The coordinator lands a
branch when its run is green.

Several branches that go to `main` as one build are put together on a branch of their own. That tree
is compiled first, on a hosted runner (`remote start --hosted`, [remote.md](remote.md)), with
clippy, the unit tests and the steps the branches touch, and only then gets its whole runs: branches
that merge without a conflict can still not fit. (On 2026-12-26 one read a field where another had
moved it, and both whole runs were spent on a tree that did not compile.)

## Which checks a change must have run

A whole run takes everything. Before it, and for a hand-in that has had no whole run, these are the
checks that a change can break without looking near to it. Each line is a red that was met late.

| The change touches | And these must have run on its last head |
| --- | --- |
| menus and popovers: `popups.rs`, `overlay.rs`, `menuList.tsx` | the parts `shell-menus`, `menu-blink`, `menu-exit`, `menu-key`, `edit-menu`, `overlay-surfaces` and `surfaces`, all of them (T2217: six green, and Copy from a menu was lost in the seventh) |
| the compositor, also where nothing of `kit/` changes | kit's parts that run under it too: `apps-again`, `desktop-program`, `painter`, `launcher`, `column`, `notices`, `several-windows`. The `desktop` workflow does not run them (T2165) |
| a window's title or frame, ours or another maker's | the compositor's steps `shapes`, `scale_ways`, `scale_follow`, `scale_follow_review` and `server_frames`, and the part `assistive` |
| motion, or a line of a style sheet | the parts `flick` and `prototypes`: one compares distances, the other reads the line itself |
| what an app does or loads as it starts | the part `drawn-on` |
| an event, a request or a prop of the core | `cargo test -p kit-core --test interface`; `core.json` is written by it (`KIT_INTERFACE=write`), never by hand, and again after each merge |
| what a package exports | `node kit/packages/cli/interface/interface.mjs write`, and a look at what it changed |
| a text | `kit-react intl check` in the package: an entry in all seven catalogs |
| a new lock file or license text | `python3 kit/tests/ci/notices.py --files` |
| a new package of the workspace | its line in `package-lock.json` and in `include` of `kit/tsconfig.json` |
| Rust | clippy in `kit` and in `kit/system`: two workspaces, two calls |

And what a trial of your own does not say by itself:

- **A job that ends "success" can hold FAIL lines.** The end is the command's exit status. Read the lines.
- **A part under our compositor needs the compositor built in the job**, with `--features test-hooks` and
  the libraries that [remote.md](remote.md) fetches. Without the feature its test options do nothing, and
  the check passes or fails for no reason of yours.
- **The job's Rust has no clippy** until `rustup component add clippy`.
- **A new branch over commits that GitHub knows starts no run.** Push one commit of your own on top.
- **Two props of one row's element that depend on a field** pass the types and stop the build of the row:
  draw a new row once before you push it.
- **`test_click` sends the press and the release together.** For what happens between them use
  `test_button`.
- **A picture right after an action shows the frame before it.** Wait for the clients (`caught_up` in
  `headless-check.py`) and not for a time.
- **A repeat is of the very commit that was red.** A green repeat of another says nothing about it.

## What the jobs run

On `main`, thirty-eight jobs per run: on each architecture the build, fifteen test jobs (unit, unit-rust,
pictures, conformance in two, ten behaviour shards) and our compositor's build (below, "Our
compositor"), on arm64 the behaviour check and the debug check, and two macOS jobs (below). On a `kit/` branch, nineteen:
the arm64 ones, the compositor's build and a few seconds of `plan`, plus the macOS job and the
x86_64 ones when the branch needs them or asks for them (below, "What runs where"). And, only in a run whose set-up has no prepared image yet, a
`box image` job per architecture (below). All but the behaviour check and the macOS job run in a
Fedora 44 container set up like the local build machine (`kit/tests/ci/setup-fedora.sh`: sway
1.11, the software GL and Vulkan stack of Mesa, AT-SPI, the same fonts, Python with Pillow, Node
26.15.0, the Rust toolchain of `kit/rust-toolchain.toml`), as a user with the runner's uid,
started from the prepared image when there is one.

| Job | What it runs |
| --- | --- |
| build | frees disk and adds a 24 GB swap file (`tests/ci/host-prepare.sh`); restores the renderer build of an earlier run; `crates/node-host/build-addon.sh` with the checks' hooks (`KIT_ADDON_FEATURES='test-hooks kit-node-host/web'`, the hooks never in the image's build), `vinput` and the stand-in web engine, `kit-web-stand-in` (for the `web-view` part, T2054), `cargo build --release -p kit-backend-rune --example scroll_trace` with the optimizer off for that crate; the backend crate's own tests (stage `backend-tests`, both below); the system helper, beside all of these (stage `system-helper`, below: `cargo build --release --locked` in its own workspace, `kit/system`, with network, put beside the native module as `target/addon/kit-system`, where the package's lookup finds it; for the `menubar` part, T555), with the helper's three stand-ins installed beside it (`kit-system-fake-helper`, `-units`, `-power`, for the `notices` part, T1781; the same cargo build makes them, and the image installs none), 32 s on arm64 and 29 s on x86_64 from an empty cargo home (hosted run 51231011661, 2026-12-23); hands the seven files to the other jobs |
| unit | what needs no cargo: `npm ci`, `npm run typecheck`, `npm test`, `kit-react intl check --all` (no translation file of the library or an app is broken; under a second), the Python tests of the checks' own tools (`tests/ci/*_test.py`; `run_folder_test.py`: importing the checks' library makes no folder on the machine; T1171), then the image's own package resolver on a clean copy of the commit's tree (`tests/ci/image-resolver.sh`: `os/files/kit-launcher/node-modules.mjs` run with a stand-in for the build tools made from `package-lock.json`; 0.2 to 0.4 s, Node only, no network). The fast check in `npm test` (`tests/tools/lock-check.mjs`) and the image resolver both require a `package.json` in every visible folder under `apps/` (T257, T2114) |
| unit-rust | what needs cargo (the unit tests are two jobs side by side; T2140): `npm ci`, `cargo test -p kit-core -p kit-style-resolve -p kit-macros -p kit-autocorrect -p kit-intl -p kit-web` (offline, below), the autocorrect lists' hashes (`sha256sum -c`), `tests/style-conformance/run.sh` (the two style resolvers give the same style for a class list and for components: two lines), `tools/task_test.py` (the task tool the Tasks app runs, one line per test, through `tests/ci/unittest-lines.py`), Cargo.lock unchanged and the three Cargo workspaces apart (`tests/ci/locks.py`: kit's, the compositor's and the system helper's share no path dependency, and zbus and Tokio are not in kit's), the system helper's crates against their list of record (`system/tests/licences.py`, from the lock alone, 26 ms with locks.py), the list of notices against the repository and every lock file that ships (`tests/ci/notices.py`, [notices.md](notices.md); about 30 s, most of it fetching crates), the system helper's own check (`system/tests/run.sh`, with network: its build, its unit tests, the power family against a stand-in power service on a private bus, an app's side with 10 s at rest, opened once every process has been still for 3 s, the sound family against stand-ins of its tools with 10 s at rest, the player family against stand-in players on a private session bus with 10 s at rest, the licences as cargo reads them; 84 lines, 2 m 01 s in the workflow's arm64 unit job (one job then) and 2 m 02 s in its x86_64 one, from an empty cargo home with the helper's build (36 s and 34 s; run 51225879831), and 76 s on the remote build machine with a warm cargo home; T570, T587). Then the two steps on the runner below |
| behaviour-1 to -10 | the behaviour checks in ten shards (below): the parts of `packages/components/test/behaviour.sh` (the components, the prototypes' behaviour, the settled checks, the lists, the caret's height, blur), `apps/tasks/test/behaviour.sh`, `apps/canvas/test/worker.sh` (the app's thread does not stop behind a live window) |
| behaviour (arm64 only) | no container, about 10 s once the shards end: every part ran in exactly one shard and every shard passed (`tests/ci/shards.py check`); the shards' counts summed in one line, and every FAIL line |
| pictures | in one session at scale 2, `packages/components/test/snapshots.sh`; then `apps/canvas/test/restart.sh`, `apps/canvas/test/switches.sh` and `packages/components/test/cap-centring.mjs` (labels centered by their cap height, in a headless canvas of its own); the snapshot folders are uploaded as `kit-pictures-<arch>` |
| unit-rust: volumes | on the runner itself, after the suite (`tests/ci/fs-volumes.sh`): images of btrfs, ext4, exFAT and FAT mounted as root, for what a file operation answers after a remount; then `kit_core::fs`'s own checks on btrfs and on ext4, and that of a new name chosen in a dialog on all four |
| unit: small state | on the runner itself, after the suite (`tests/ci/state-room.sh`): a privileged container of the suite's image mounts a small btrfs volume, makes the app's `reserved` folder as the system does, and fills the volume while an app writes through `LiveDb.openState` (`packages/live-query/trial/full-volume.mjs`; T2063) |
| conformance, conformance-frames | `tests/conformance/run.sh --job NAME`, with the `scroll_trace` the build job made. Two jobs side by side, each with its own session (T2140): `conformance-frames` runs the groups that `FRAMES` in `tests/conformance/run.py` names (the first frames, the lists, `clean-install` and others, about half of the time), `conformance` every other one. Each group's line says how long it took |
| macos (arm64) | on a hosted macOS runner, from the start of the run (on a branch, only when needed, below): `crates/node-host/build-addon.sh`, the native module for macOS (below) |
| macos-27 (arm64) | on `main` and with `ci macos`, after the macOS job: its checks once more on macOS 27, with the module it built; decides no run (below) |

The test sessions run with no assistive client reading (`tests/lib/session.sh`: the AT-SPI bus
is there, IsEnabled false), as a desktop without a screen reader does, and timings are judged on
that. The conformance group `assistive` turns it on for its own windows: the accessibility checks,
`canvas.health-assistive.assistive`, and the canvas's switches measured again, printed as REPORT
lines named `.assistive` (`canvas.switch.assistive`, `canvas.first-visit.<entry>.assistive`; the
same first visits without the suffix come from `canvas.switch`). A REPORT line is a measurement
kept for comparison and judged by nobody; the job's summary lists them. What the difference is
made of: [records/accessibility-cost.md](records/accessibility-cost.md).

The test jobs start together when the build ends. arm64 (`ubuntu-24.04-arm`) is the
reference. x86_64 (`ubuntu-24.04`) runs the same jobs and reports, but its failures do not fail
the run until it is proven.

## Unjudged by speed

A check that counts frames (`canvas.switch`; its assistive variant is a REPORT line already)
cannot tell slow code from a slow machine. On 2026-12-19 the same code's React render of the
canvas's slowest entry (Panning) took 25 to 27 ms on the morning's runners and 31 to 53 ms on
later ones, `others_cores` (the load guard) read 0.01 throughout, and one conformance job in four
failed `canvas.switch` on code that had not changed in that respect (T252). So the conformance job
first times a fixed workload of ours (`tests/lib/speed.mjs`: a JavaScript loop and one React render
of a fixed tree, each the median of fifteen runs after sixteen to warm up, and the render's cold
figure beside it, T438) and prints it as `REPORT runner.speed`, with `ratio`:
its React render time over the figure stored for that architecture's runners in
`tests/conformance/speed-reference.json`. Every frame-count check prints the ratio beside its
figures (`speed_ratio`). The check is judged first: a pass prints `PASS`, whatever the ratio (a
slower machine only makes it a stronger pass). A result that would fail prints `UNJUDGED`, with
the figures and why, when the ratio is over 1.3 (`tests/conformance/speed.py`) or the machine was
loaded by others (the older guards, `others_cores` and the wait for a core, follow the same order);
at a normal ratio on an unloaded machine it is `FAIL`. The assistive variant and the first-visit
lines are REPORT lines and carry the ratio beside their figures.

- **One entry has a budget of its own.** Panning, a stress fixture whose size is the fixture's,
  not the framework's (about 1,700 elements, half of every switch to it React's render), took up
  to 6.9 frames on a judged runner with nothing wrong; it is held to 8 frames on both visits, its
  figures printed as `own_budgets` in the line, and every other entry keeps 6 (T356;
  `OWN_BUDGET_FRAMES` in `tests/conformance/switch_checks.py`).
- **UNJUDGED is not a pass.** It is a result that would have failed, on a machine too slow or too
  loaded to say whether the code did; the figures are in the line, and nobody judged them.
  The limit is never scaled by the ratio: a scaled limit would hide what a slow machine did.
- **A change that touches the canvas's switching or an entry's first frames**, landing on a run
  where these checks were unjudged by speed, is judged on the remote machine before it lands
  (`kit/tests/tools/remote`: `tests/conformance/run.py --only switch` in a session, or the A/B of
  `tests/bench/images_ab.py`, as T252 did), and the numbers go in the task's log.
- **The margin** comes from the day's runs replayed with Panning's own render as the gauge (the
  morning's job on each architecture as 1.0): judged and passing at 1.00 (worst switch 4.06 and
  3.87), 1.24 (4.72) and 1.26 (4.02); at 1.41 to 2.11 the same code passed (4.61 to 5.55) and
  failed (6.15, 6.56). With the rule, nine of that day's eleven conformance jobs are judged, all
  passes, from 1.00 to 1.78; the two that would have failed (2.11 on x86_64 and 1.45 on arm64, both
  on 4e4231d0) print UNJUDGED. Main's run 50490891602 (ratios 1.33 and 1.48, worst switches 3.91
  and 5.12) passes on both.
- **The reference figures** are each architecture's runners at the fixed workload on a normal
  day: 12.2 ms on arm64 and 10.2 ms on x86_64, derived from run 50484093883 (its workload figures,
  19.89 and 13.36 ms, scaled by Panning's render that morning over its render in that run: 27.09
  against 44.09 ms, 25.02 against 32.74 ms). One run each, so they are refined at the weekly
  performance review. Without a figure for an architecture, `ratio` is null and the checks are
  judged as before.
- **Re-derived on 2026-12-22** (T389, T418) by the same method, from seven arm64 and four x86_64
  conformance jobs of that day (runs 50938803430 to 50971817578): arm64 8.5 to 13.1 ms, median
  12.0; x86_64 8.2 to 11.8, median 10.3. So the figures barely moved (12.2 and 10.2 before).
  What the same jobs also show, and the method does not fix: on arm64 the workload figure came
  in two groups, 12.3 to 13.4 ms (three jobs) and 18.0 to 19.9 (four), while Panning's render
  stayed at 38.4 to 41.0 ms in all seven, and the worst switch at 5.2 to 6.5 frames in both
  groups. The four jobs of the second group printed UNJUDGED for switches that would have been
  judged the same as the first group's. The gauge, not the reference, is what misreads those
  runners; that is a question for its own task, not a new figure here. Panning's render has
  also grown from 27.09 ms (2026-12-19) to about 39 on a runner of the first group: the
  fixture's own cost, not the runner's.
  `KIT_SLOW_RATIO` and `KIT_SPEED_REFERENCE` change the margin and the file, for testing.
- **The gauge warmed up again, 2026-12-22** (T438). The figure that read in two groups on arm64
  was the gauge's, not the runners': its render takes about twelve runs to reach its steady time,
  each faster as the engine compiles it (on the remote build machine 14, 8, 7.5, 7, 6.3, 4.6, 3.3
  ms, then about 2.7), and the gauge timed runs 3 to 9, on that slope, so its median was wherever
  the compiler had got to. The JavaScript loop, steady from its second run, read 3.17 to 3.25 ms
  in all seven arm64 jobs while the render read 12.3 to 13.4 or 18.0 to 19.9. The gauge now
  takes two figures of the render in one series (about 0.3 s more): the steady one (`reactMs`,
  the median of fifteen runs after sixteen) and the cold one (`reactColdMs`, runs 3 to 9, as
  before). On the remote machine twelve processes read 2.45 to 3.12 ms steady, against 4.03 to
  5.91 for the cold figure. Each has its reference in `speed-reference.json` (steady 5.9 and 6.0,
  from run 50995637932 by the method above; cold 12.0 and 10.3, as re-derived the same day), and
  `runner.speed` prints both ratios (`ratios`), `canvas.switch` both beside Panning's own ratio
  to its morning render (`panning_ratio`).
- **Which figure judges.** The steady ratio against Panning's, in the six jobs of T438's runs:

  | Run | arm64, steady / Panning | x86_64, steady / Panning |
  | --- | --- | --- |
  | 50995637932 | 0.97 / 0.97 | 1.14 / 1.15 |
  | 50998090101 | 1.45 / 1.59 | 1.08 / 1.24 |
  | 51007787226 | 1.65 / 1.69 | 1.60 / 1.89 |

  arm64 is judged by the steady ratio: it follows the real render there, within 9%, and arm64
  decides a branch's run. x86_64 is judged by the larger of the two ratios: the steady one read
  its slow runners as faster than their first visits found them (15% under on the slowest), which
  is the direction that hurts, a slow runner judged and a speed check failing for nothing; the
  larger errs toward UNJUDGED, which costs nothing there, as x86_64 decides no branch's run. Ten
  jobs of each architecture on `main`, read from their `canvas.switch` lines, say whether one
  figure follows x86_64 within 15%; then one line in `speed.py` picks it.
- **A slow ratio alone prints nothing.** At a ratio over 1.3 a check that passes still prints
  `PASS`: `UNJUDGED` is printed only for a result that would otherwise have failed. So a job at
  1.65 with every speed check passing has no `UNJUDGED` line, and the ratio is read from its
  `runner.speed` and `canvas.switch` lines.
- `first-frame.entries` shares part of the weakness (it judges what the frames of a time window
  show, and a slow runner can leave one sample changing late, as one did on arm64 that day); it
  is not under this rule yet.

## A wait that runs out says so

A poll that gives up and goes on without a word keeps every check green while something is wrong:
the canvas's stage did not take its size for a day, and the only sign was 33 s more a run (T410;
the review that found it: [perf-review/2026-12-22.md](perf-review/2026-12-22.md)). So a wait in a
check or in the canvas's control server that runs out does one of two things (T419):

- **It fails**, where nothing that follows could be right: the stage's window at its size and its
  device scale (an error in the request's answer), an app's sockets (`App.wait_sockets`).
- **It prints `WAIT <name> <ms> ms: <why>`** at the start of a line and goes on. The job's summary
  has a WAIT column and lists the lines, the behaviour shards' sum too. **On `main` the count is
  zero**: a line there is a fault to look into, though nothing failed.

A new wait uses the helper there is:

| Where | Helper |
| --- | --- |
| a check in Python | `tests/lib/waits.py`: `wait_until(name, holds, timeout, every, why)`, and `at_rest(name, idle)` for the inspect interface's `idle` |
| the control server | `packages/canvas/node/control/waits.mjs`, on the server's context: `waitUntil(name, holds, { ms, every, why, isFault })` and `atRest(name, ins, seconds)` |
| a check in JavaScript | the same two: `const { waitUntil, atRest } = waits()`, from `@rouge-kit/canvas/control` |

The control server's lines go to the canvas's log and into the request's answer (`waits`), and the
client prints them on stderr, so an agent at the command line sees them too. A check that keeps a
program's stderr to itself passes the `WAIT` lines on (`tests/conformance/canvas_checks.py`).

A wait whose outcome the next line judges needs none of this (`wait_for` in `tests/lib/driving.py`),
and one that may run out with nothing wrong says so in a comment and prints nothing (the bench that
switches through every entry, some of which move for ever: `tests/bench/switch.py`).

## What runs where

| Run | arm64 | macOS | x86_64 |
| --- | --- | --- | --- |
| push to `main` | always | always | always; the coordinator reads it as before |
| push to a `kit/` branch | when the branch changes, against `main`, a file of the workflow's own paths, or its head commit holds one of the words below (otherwise nothing runs: below) | when the branch changes, against `main`, a file of the macOS list below, or the head commit's message holds `[macos]` | when the branch changes a file of the x86_64 list below, or the head commit's message holds `[x86_64]`; then only after every arm64 test job has passed (below), or at once with `[x86_64-now]` |
| started by hand (`ci x86`, `ci macos`, `ci all`, or the Actions page with the boxes ticked) | always | when ticked | when ticked, after the arm64 tests have passed |

A run on a branch that changes nothing of kit against `main` builds and checks nothing (T375). A
push's path filter reads the files of the push, and a merge of `main` into a branch brings
`main`'s files: on 2026-12-22 at 00:21 UTC, with the organization at its limit of 60 jobs and 34
more waiting, three of the desktop's runs in flight tested nothing their branch had changed (the
kit run of two compositor-only branches that had merged `main`, 8 jobs each, and the desktop run
of a framework-only one). So `plan` first compares the branch with `main` (three dots: from the
merge base, the same call as for the lists below) against the workflow's own paths (`on.push.paths`,
which its `kit()` repeats in the same order; the unit job compares the two,
`tests/ci/plan_test.py`); when nothing there changed, and the run was not started by hand, and the head commit holds none of `[x86_64]`, `[x86_64-now]` or `[macos]`, it says
so in one line and every other job is skipped: the run is green in a few seconds, and `ci status`
says "nothing built". When the comparison cannot be read, or 300 files or more changed, it runs.
The desktop workflow (`desktop.yml`) has the same first job for its own paths. `main` is
unchanged: a push there runs what its files touch.

Why: on 2026-12-18 at 06:27 UTC eight kit runs were in flight at once (three running, five
queued, `main`'s among them) beside two OS runs, about 130 jobs against the organization's limit
of 60 at a time; one branch's builds were done at 12 minutes and then every test job waited more
than 15 minutes for a runner. Over the 49 runs that ended between 05:10 and 06:26 that morning,
the x86_64 jobs took 1016 of the 2144 job-minutes (47%), and they decide no run; the macOS job
took 157 (7%), and only a change to Rust or its build can break it. A branch now asks for about
a third of the runners it did, a change likely to break x86_64 or macOS still sees them before it
lands, and `main` checks everything after every landing.

The `plan` job in `kit.yml` decides, from one call that compares the branch with `main` (with the
workflow's own token, not the agents' shared budget). Its lists:

- **x86_64** (what differs between architectures): `tests/ci/box-base`, `setup-fedora.sh`,
  `box.sh`, `host-prepare.sh` and `renderer.sh`; `rust-toolchain.toml`, `Cargo.toml`,
  `Cargo.lock` and `.cargo/`; the repository's `package.json` and `package-lock.json` (at its
  root since T244);
  `crates/node-host/build-addon.sh` and every crate's `build.rs`; `.github/workflows/kit.yml`.
- **macOS** (what the native module for macOS is compiled from): every `.rs` file and every
  `Cargo.toml` under `kit/`, `Cargo.lock`, `rust-toolchain.toml`, `.cargo/`,
  `crates/node-host/build-addon.sh`, `tests/ci/renderer.sh`, `.github/workflows/kit.yml`;
  `tests/ci/node-mac` (its Node, T465); and the files of its menus check (T535): `packages/components/test/overlay_surfaces*.py`,
  `packages/components/test/app/overlaySurfaces.tsx`, `apps/tasks/test/macpointer.swift`; and of
  its `scroll-into-view` (T779): `packages/components/test/scroll_into_view.py`, `app/scrollIntoView.tsx`;
  of its `blur-layers` (T1123): `packages/components/test/blur_layers.py`, `app/blurLayers.tsx`, `tests/lib/png.py`;
  and of its `back-forward` (T548): `packages/components/test/back_forward.py`, `app/backForward.tsx`;
  and of its `os.mac.script-fonts` (T1364): `packages/components/test/script_fonts_mac.py`, `app/scriptFonts.tsx`,
  `kit/fonts/files/RougeSystem*`.

- **autocorrect** (T343; the job `autocorrect floors (arm64)`, which needs no other job: it starts
  the container, fetches LibreOffice's `en_US` and `de_DE_frami` at a pinned commit and hash, and
  holds the rule to its floors, `crates/autocorrect/tests/floors.sh`; a fetch that fails fails it):
  anything under `crates/autocorrect/`, and `.github/workflows/kit.yml`. Not on `main`'s pushes:
  the floors move only with the rule or its lists, which a branch has already shown. `[autocorrect]`
  in a commit message, or the Actions page with `autocorrect` ticked (on `main` too: the weekly
  performance review runs it so), asks for it.
- **debug** (T480; the job `debug check (arm64)`, which needs no other job: it starts the
  container and runs `cargo check --locked -p kit-node-host` in the dev profile,
  `tests/ci/suite.sh debug-check`): the macOS list above but its menus check, since it is what
  the native module is compiled from; and the system helper's `.rs` and `Cargo` files and its
  toolchain, for the clippy below (T1374). On `main` always. `[debug]` in a commit message asks for it. Every other job
  builds with the release profile, so code compiled only with debug assertions (the renderer's
  verify code, `debug_assert!`, `cfg(debug_assertions)`) is checked nowhere else: a move of the
  renderer on 2026-12-22 left it uncompilable, unseen for a day. 2m17s a job, the check 85 s
  with an empty cargo home (run 51118089540; where it failed at that pin, as it should, it
  stopped at 43 s, 1m27s a job, run 51070372088): beside the build, so no time to a verdict,
  about 2.3 runner-minutes a run.
  After it, in the same job, **clippy** (T1089): every crate of the workspace with its tests and
  tools, a warning as an error, 22 s more on the dependencies just checked (hosted job
  51460858366). A finding is repaired, or gets an `allow` with its reason beside it. Two things it
  does not see: `kit-web-cef` and `web-probe`, which would download the web engine and compile a
  TLS library (330 s), and the code that only macOS compiles.
  Last, **clippy on the system helper's workspace** (`kit/system`, T1374), the same rule. Its
  dependencies are not shared with the build before it, so it downloads and checks them each time:
  17 s with nothing fetched, 2 s when only our own crates are checked again (hosted job
  51654109384). Each finding is a line that begins `FAIL clippy kit/system/`, so that `ci status`
  shows it.

If the comparison cannot be read, or lists 300 files or more, all of them run. The run's summary page
says which reason applied to each.

**Our compositor** is built in every run of kit's jobs, on `main` and on a branch (T437). The job
`compositor (arm64)` builds `desktop/compositor` on the hosted image beside the build (1m38s
against the build's 4m17s on `main`'s run 50978377463, so no time to a verdict, and about 1.6
runner-minutes a run). It hands the binary (14 MB) to every shard, so that a part that runs under
it may be in any (T1127; until then only shard 2 had it, and a part put elsewhere failed). The job
`compositor (x86_64)` does the same for the x86_64 jobs, in every run that has them (T990; until then
those parts were UNJUDGED there). Every test job leaves
`required` beside it, so a part that needs it and finds none fails, on both. A branch that changes
only the compositor starts no kit run (the `desktop` workflow checks it); those parts run under
the changed compositor on `main`.

The compositor's job also builds `rouge-touchpad-trace` and `rouge-touchpad-replay` (the touchpad
workspace, `desktop/touchpad`) and hands them over beside it, for the part `probe-log` (T510), which
replays a made trace into the compositor. A change to `desktop/touchpad` alone starts no kit run.

It builds the portal service (`desktop/portal`) too, and hands `rouge-portal` over in the same
artifact, for the part `portal-dialogs` (T1747): the two steps of the file dialogs' check that run
the service against the framework's Files, with no display. So a change to `desktop/portal` alone,
its prose aside, starts a kit run as well as the `desktop` one, which says `UNJUDGED` for those two.
The part takes 25 s of its shard (arm64 and x86_64, hosted runs 52012178699 and 52012189956), most of
it the step that waits for a Files that stands still.

So `behaviour-2 (x86_64)` takes about 25 minutes since T990 and not 15, and that is no slow day: 24m48s
in run 51421014369, 14m58s in `main`'s run 51407223912, whose parts under our compositor were
skipped. The 25 parts take 653 s there: `lifetime` 129 s, `compositor-gone` 86, `material` 76,
`content-size` 72, `shape` 35, `overlay-surfaces` 33, `shell-menus` 26, the other eighteen 196. No
landing waits for it: x86_64 decides no run.

Until T437 it was built on a branch only when a hand-kept list of the painter's and the shape's
files changed. On 2026-12-22 the scroll fix (T404) landed on a branch run where its new `flick`
part had printed UNJUDGED, and the run was green: the list missed that part, the window size's
part and the renderer's pin. `[painter]` and `ci painter` are gone with the list.

**x86_64 after arm64, on a branch** (T417). When a branch's run has the x86_64 jobs, they start
only once every arm64 test job (conformance, unit, unit-rust, pictures and the behaviour shards) has
passed: the job `build (x86_64, after arm64)` needs them, and its own test jobs follow it. A red
arm64 run starts no x86_64 job. `[x86_64-now]` in the head commit's message asks for x86_64 at
once, beside arm64, as before (the job `build (x86_64)` and its tests); it also counts as asking
for x86_64. On `main` nothing changes: `build (x86_64)` starts at once, and the branch's jobs are
skipped. Why: in the three hours the weekly review read (T389, 2026-12-22), kit used 2,397
job-minutes, x86_64 1,067 of them; on branches x86_64 was 791, and 331 of those were in five red
runs where every x86_64 job failed exactly as arm64 had, while holding five or six runners
each at the hours when jobs waited 10 to 17 minutes for one. What it costs: a branch that
changes the lock files sees x86_64 about 15 to 18 minutes later than before (after the arm64
verdict, then its own build and tests). The two x86_64 paths have separate test jobs, with the
same names, because a job that needed both builds would wait on `main` for the second one's
condition, which GitHub reads only when the arm64 tests have ended.

To ask for them on a branch whose change matters in a way the lists miss (code under
`#[cfg(target_arch)]`, an `unsafe` layout, a native dependency, something only macOS's linker
sees), either put `[x86_64]` (after arm64), `[x86_64-now]` (at once) or `[macos]` in the commit message before pushing (no second run), or
run `kit/tests/tools/ci x86` (or `macos`, or `all`) after the push: it starts a run of the branch
with those jobs, which replaces the run in progress on the branch (the two share its
concurrency group). On `main` nothing changes: a run in progress is never cancelled, and only one
waits behind it.

`ci status` and `ci wait` read a run without x86_64 jobs or without the macOS job as complete:
they count the arm64 and macOS jobs, as before (a skipped job has ended), and say in one line
what was not run (and, for x86_64, when the reason is a failed arm64 test). A skipped x86_64 job
is not listed: of the two x86_64 paths, one is always skipped. The shard guard (`behaviour
(arm64)`) checks the arm64 shards, which run in every run; each x86_64 shard, when it runs,
reports its own counts. The task tool does not read runs.

The renderer's own test suite is never compiled or run here (nor anywhere: it is a 14 GB
compile). The renderer is only built as a dependency.

## A change to our apps alone

**The short path** (T2287). A `kit/` branch whose diff against `main` holds files under `apps/` and
otherwise only prose (Markdown outside the workflow's paths: the Tasks app's fixture is not prose) is
judged by the jobs that read `apps/`, and nothing is built:

| Job, on arm64 and on x86_64 at once | What reads `apps/` there |
| --- | --- |
| `apps unit` | the whole `unit` suite: the apps' own tests (`npm test`), their types against the framework (`npm run typecheck`, `tsc -p kit`, whose list holds `../apps/*/src`), their translations, the structure rules |
| `apps apps-screens` | the behaviour part `files-home`, and the conformance group `clean-install` (a fresh copy of the repository, installed, every canvas entry under `kit/` and `apps/` drawn) |

`kit/tests/ci/apps-readers` is the list of what reads `apps/`, and `tests/ci/plan_test.py` is red when
a file under `kit/` or `tools/` begins to read it and is not there. `apps/` is the repository's
folder; `kit/apps/` is the framework's and goes the whole way.

**What it runs on.** The native module, the system helper, the checks' tools and our compositor
come from a run of `main` (`kit/tests/ci/built.sh`, which `kit-job.yml` uses too). The run is taken
only when its key is the commit's: `kit/crates`, `kit/system`, the Cargo manifests, lock and
settings, every file a crate reads from outside its folder (`plan_test.py` holds the list to them:
the theme, the fonts, the style's utilities, the declaration script, the compositor's protocols), the
checks' own programs (`vinput`, `web-probe`, the refusing driver), the toolchain, the container
(`box-base`, `setup-fedora.sh`, `box.sh`, `renderer.sh`), the workflow, and the commands of the build
stage in `suite.sh`; for the compositor also `desktop/compositor`, `portal` and `touchpad`. The
runner's own image is not in it. Without such a run for both processor types, among the last twenty
of `main` (the files are kept 7 days), **the whole run starts**, and the plan job says so in one
line.

The whole run is also what starts by hand, on a word in the message (`[x86_64]`), and on `main`.
On the short path x86_64 counts as arm64 does. Who may land by it: [agents/ci.md](../../agents/ci.md).

**Measured** (2026-12-27, one run of each, runners free; push to verdict):

| | Short path | Whole run, x86_64 at once |
| --- | --- | --- |
| Push to verdict | 6 min 25 s | 18 min 20 s |
| Of it, waiting for a runner | about 20 s | about 10 s |
| Jobs | the plan and 4 | the plan and about 35 |
| Longest job | `apps unit`, 5 min 50 s (`apps-screens` 2 min 30 s) | the builds, 4 to 6 min, then the tests after them, up to 12 min |

The short one was red, on a test of the Files app broken on purpose; a green one runs the same
steps. When runners are busy, the waiting is what grows, and 4 jobs find room sooner than 35.

## The behaviour shards

The behaviour checks are limited by waiting (settles, sleeps, timeouts), not by processors: the
components suite took the same time alone or beside two other jobs on a faster machine (675 s
against 671 s). So they are split in shards that run in parallel, each its own job with its own
container and session, rather than run faster in one job. Each part is a file of its own in
`packages/components/test/parts/`, `NNN-NAME.sh`, which declares its name and its shard and says
how it runs (T436):

```bash
# One click that writes two rows in one transaction is drawn whole in the next frame (T396).
part live-query 3
build() { (cd "$kit/packages/live-query/test/app" && timeout 120 node "$cli" build --entry oneRender.tsx ...); }
run() { timeout 300 python3 packages/live-query/test/one_render.py; }
```

`build` is optional and runs before the session starts, for the parts that run; `run`'s exit
status is the part's number of failures. A file may declare several parts that one process runs
(`010-components.sh`: `main`, `menus`, `desktop`, `tables`). The files run in their names'
order; `990-blur.sh` runs last, because it takes the session's keyboard away. So two branches
that each add a part add a file each, and touch no line in common: before, every new part
edited the one line that listed the parts and the one line of its shard, and two landings of
2026-12-21 and four of 2026-12-22 each paid a merge and a full run or a resolution by hand for it.

The parts are those of `packages/components/test/behaviour.sh --list`, plus `tasks` and `worker`
(stages of their own in `tests/ci/suite.sh`, whose shards are in `tests/ci/shards.py`);
`shards.py parts N` gives a shard's parts in the order they run. Each part belongs to exactly
one shard, and the `behaviour` job fails the run when one is in no shard or declared twice,
when a shard did not run its parts, or when a shard's job has no entry in `kit.yml`.
Locally, any parts run alone with `behaviour.sh --only lists,blur` (or `KIT_ONLY=lists,blur`),
in the same order as a full run; with no `--only`, every part runs in one session as before.

A check added to an existing part needs nothing more. A new part is a new file: a free number
below 990, its `part NAME SHARD` line in the shard that the newest run on `main` shows as the
shortest, and its `run`. A new shard needs an entry in the behaviour matrix of `kit.yml`.

### Evening the shards

A part's weight is the time it took: `behaviour.sh` prints `part NAME took N s` for each file, and
nobody writes it down. The longest shard holds back every verdict, and on 2026-12-22 the four were
within 1.12 times their median; a day of new parts later shard 2 took 1.5 times the median, 19 and
then 25 minutes, and nothing had said so.

So the `behaviour` job names a shard that took over 1.25 times the median of all (`UNEVEN
shards.even`, a warning on the run and a line in its summary). It fails nothing. It would have
named none of the 39 runs made while the shards were even, 17 of the 27 in the hours they drifted,
and all of the 188 of the day after.

To even them, take the shards' logs of a run or three and let the tool move the parts:

```sh
gh run download RUN --pattern 'kit-logs-behaviour-*-ARM64' --dir build/even/RUN
kit/tests/ci/shards.py times build/even/*           # the parts by their seconds, the longest first
kit/tests/ci/shards.py even 10 build/even/*          # what it would move, and each shard's seconds
kit/tests/ci/shards.py even 10 build/even/* --write  # puts the new numbers in the parts' files
```

The number of shards is the highest a part's file names (and `STANDALONE` in `shards.py`, for
`tasks` and `worker`). `kit.yml` names them again in its three behaviour matrices, and
`shards_test.py` fails when the two differ. With more shards than the parts name, the new ones
take parts from the longest.

It takes the median of the runs, and moves one file's parts at a time from the longest shard to the
shortest for as long as that helps, so that few parts move. `tasks` and `worker` count and stay.

Last done on 2026-12-24 (T1127), with the times of runs 51480052907 and 51486420154, when the fifth
shard was made and the unit tests left the pictures' job. Nine moves: `prototypes`, `lists`,
`lifetime`, `launches` and `scroll-place` to shard 5, `compositor-gone` and `radio-tab` to 1,
`images` to 2, `overlay-surfaces` to 3. The parts' seconds went from 744, 1536, 1050 and 851 to 836
in each of the five. The first run with them (51495845202) took 15.0 to 15.6 minutes a shard and gave
its verdict after 19.1, against 31.6 and 32.0 in the two runs before. A sixth shard would make a
shard about 700 seconds, but the unit job takes 15.3 minutes and would then be the last.

The sixth shard came with T1247, which shortened the unit job, with the times of runs 51534947132
and 51538600126. Eight moves: `prototypes`, `caret`, `canvas-zoom`, `held-typing` and `launcher` to
shard 6, `windows` to 5, `painter` to 3, `menu-exit` to 4. The parts' seconds go from 910, 933, 921,
980 and 953 to 765 to 802 in each of the six.

The first run with both (51544244243, arm64): the shards took 13.9 to 14.5 minutes a job and the unit
job 11.9 (its stage `system` 218 s, 223 on x86_64). The behaviour check ended 885 s after the build,
against 1054 and 1078 s in the two runs before, and 18m08s after the run started, with a build of
3 minutes.

Seven and eight came with T2140 (the framework's verdict in half the time), with the times of runs
52132717139 and 52139055034: the parts' seconds went from 895 to 1218 in each of six shards to 765
to 768 in each of eight. More would make a shard shorter still, but the organization runs 60 jobs at
once, and every run takes them from everyone else.

Nine and ten followed, on the eight's first warm run on `main` (52166184257): there the build and
then the longest shard bound the verdict, at 20 minutes. The parts' seconds went from 742 to 764 in
each of eight to 597 to 609 in each of ten; a job adds one to two minutes of set-up.

The numbers of shards in what follows are those of the day it was written; a part's shard is the
one its file names.

### How the shards came about

Measured on 2026-12-17 (arm64; the unsplit job of runs on `main` before the split, and run
50174410524 after):

| Part | Time in one job | Shard |
| --- | --- | --- |
| `main` (the main test app: controls, menus, rings) | about 150 s | 1 |
| `menus` (until T125 `menus24`, the menus again at 24 pt rows; now the menu bar, the select, the one row size and the tooltip), `desktop` | about 33 s and 35 s (`menus24`) | 1 (`menus`), 2 (`desktop`) |
| `tables` | about 30 s | 1 |
| `prototypes` | 92 to 96 s; 278 to 299 s on 2026-12-26 (hosted), 226 s since T1640 the same day; its limit 420 | 1; 6 now |
| `settled`, `prototypes-settled` | 33 s and 40 s | 2 (`settled`, since T418), 1 |
| `lists` (54 of its 111 checks glide, about 4.3 s each) | 259 to 290 s; 308 s on 2026-12-18 | 2 |
| `caret` (the caret's height, from T048) | 24 s | 2 |
| `switch` (the switch thumb's curve, frame by frame, from T147) | about 35 s, estimated; 28 s on 2026-12-22 | 3 (since T418) |
| `fade` (the scroll fade's length and edges, from T149 and T167) | not measured yet | 2 |
| `min-prop` (the smallest size a window gives itself, T439) | 11 (hosted, arm64) | 4 |
| `kept-size` (a window opens at the size the person left it, T565) | 21 (hosted, arm64) | 2 |
| `list-ends` (a list keeps its end when its window's width and height change in one step, T307; needs the renderer patch) | 21 to 26 (hosted, arm64) | 1 |
| `canvas-pan` (a content-sized entry pans, from T159) | not measured yet | 2 |
| `blur` | 24 to 28 s | 2 |
| `pinch` (a touchpad's pinch reaches `onZoom`, T1025) | not measured yet | 2 |
| `dialogs` (a dialog's control sizes and its one-line title, T286) | not measured yet | 2 |
| `patches` (checks that prove a renderer patch nothing else sees, T042: `patches.present-confirmed`, and `patches.layer-only` with our compositor) | not measured yet | 2 |
| `range` (a list at rest tells its app no range, T471) | 32 s on arm64, 2026-12-22 | 3 |
| `bar-center` (the bar's middle as one system: the overlay's pill and the now-playing panel, the title change frame by frame, T194) | 12 s on the remote machine, 2026-12-22, its test app built with the prototypes' | 1 |
| `tasks`, `worker` | 57 s and 42 s | 1 |

Each of those times held 10 s per app started, the whole timeout of a wait for a socket that
only the demo app opens (`tests/lib/kitapp.py`, `wait_sockets`): 140 s of the components suite.
That wait now ends as soon as the app's own sockets are there. After the split, the shards'
suites take 3m02s, 4m25s (lists alone is most of it) and 3m33s, and their jobs 3m46s to 6m04s
with the container's setup (five runs); the check 5 to 11 s. With `caret` added and the shards
re-evened (run 50192056839, 2026-12-18): suites 3m28s (shard 1), 5m06s (shard 2, `lists`
alone) and 3m42s (shard 3), jobs 4m11s to 5m50s on arm64.

Two shards since T152 (2026-12-18), to free a runner per architecture while runners were the
limit: `menus` and the rest of shard 1 above with the old shard 3 in one job (shard 1), and
`lists` with `desktop`, `caret` and `blur` (shard 2). Merging shards 1 and 3 as they were made a
job of 9m30s against conformance's 8m21s, a run 1.1 minutes longer (run 50242687364); moving
`desktop`, `caret` and `blur` to the lists shard evened it: shard 1 8m12s, shard 2 6m00s,
conformance 7m48s, and the run's last arm64 result was still conformance's (run 50244709457).
Shard 1 is within seconds of conformance, so a part that grows there lengthens the run.

Four shards since T436 (2026-12-22), below; three from T359 (2026-12-21) until then. Shard 2 had grown to 29 parts and a job of about 21
minutes, against conformance's 12. That made it the last arm64 result of every run, by about 9
minutes. Its parts' times, from behaviour-2 (arm64) of `main`'s run 50842047245 (stage 1225 s;
a part's time is from the last line of the part before it to its own last line, so a few
seconds either way; x86_64 gives the same order):

| Part | Seconds | Shard since T359 |
| --- | --- | --- |
| `lists` | 280 | 2 |
| `caret` (the caret's height and the selection's shape) | 272; about 155 after T359 (below) | 3 |
| `windows` (window motion, in a headless canvas) | 131 | 2 |
| `motion-set` | 117 | 2 |
| `desktop` (with the builds and the session's start) | 71 | 3 |
| `fade` | 56 | 3 |
| `animated-number` | 50 | 3 |
| `canvas-reload` | 46 | 3 |
| `cross-fade`, `canvas-pan`, `table-columns` | 28, 26, 25 | 3 |
| `focus-at-start`, `switch` | 19, 18 | 2 |
| `shell-appearance`, `painter`, `shape`, `min-size`, `shell` | 13, 12, 11, 11, 10 | 3, 2, 2, 3, 3 |
| `prototype-windows`, `blur`, `inline-text`, `truncate-fade`, `edge-fade` | 8, 8, 4, 4, 2 | 3 |
| `assistive`, `images`, `pictures`, `dialogs`, `spelling`, `patches` | 1 or 2 each | 3, except `patches` (2) |
| `template` (the template app, then an app made from it by `kit-react create`, built and checked; T244, added after the measure) | about 15 on the remote machine | 3 |
| `launcher-pools` (the two scripts that start an installed app limit its memory pools to two, and no program it starts is handed the limit; T522, added after the measure) | about 30, most of it one build of its own app | 4 |
| `start-failures` (a start that cannot load its app ends at once, and the launcher bundled into one file as the image has it starts an app; T384, added after the measure; an app that fails around its first frame, T306) | about 12 on the remote machine (5 of them working starts left running); 15 on a hosted arm64 runner with T306's cases (6 of them one that must go on) | 4 |
| `initial-selection` (a text field that opens with part of its text selected, typed into; T639, added after the measure) | 9 on the remote machine | 3 |
| `given-selection` (the arrows in a list whose selection its app gives; T763, added after the measure) | 9 on the remote machine | 3 |
| `field-caret` (where a field's caret is, told and asked, and a long text opened where it was; T791, added after the measure) | 10 | 3 |
| `shorter-field` (a field that gets shorter keeps its caret's line in view, on both painters; T900, added after the measure) | 22 on a hosted runner | 3 |
| `text-foot` (a press and a drag in the empty foot of a text area; T901, added after the measure) | 17 on a hosted runner | 3 |
| `soft-hyphens` (a line that ends at a soft hyphen shows a hyphen; T958, added after the measure) | 8 on a hosted runner | 3 |
| `menu-ring` (no focus ring around a menu or a web view's surface after a key press, by pictures; T697, added after the measure) | about 25, by its waits | 3 |
| `unseen-exit` (what a stalled frame carried past its blank start still leaves, and what has no ink goes at once; T442, added after the measure) | 37 on a hosted runner, its session's start and its app's build included | 2 |
| `menu-exit` (how a closed menu leaves, and what the next press and key reach; T760, added after the measure) | about 40 in the workflow's arm64 job | 5 |
| `live-query` (one click drawn whole in the next frame by every live query that reads it, T396, added after the measure) | 14 on the remote machine, the suite's builds of the test apps included | 3 |
| `truncate-middle` (a name cut in its middle against every cut that could have been made, and the tooltip that shows it whole; T861, added after the measure) | 13 (run 51375305570) | 3 |
| `cut-text-layout` (the control that shows a cut name whole changes nothing in the layout around it, in boxes and in popovers; T957, added after the measure) | 8 (job gh-51408042647) | 4 |
| `new-emoji` (the characters new in Emoji 18.0 drawn from an emoji font the check makes; T652, added after the measure) | under 1 (job gh-51395286688) | 4 |
| `emoji-layers` (an emoji of colored layers keeps its colors at soft edges, on white and on black; T945, added after the measure) | 1 (job gh-51398234970) | 4 |
| `emoji-size` (emoji larger than small text, as the Mac draws them, with the line, the caret and the selection unchanged; T131, added after the measure) | 3 (job gh-52045525758) | 4 |
| `older-bundle` (an app built as its interface was first published, on today's framework, and four copies spoiled on purpose; T427, added after the measure) | 28 (job gh-51419972221) | 4 |
| `canvas-focus` (the window of a task's preview: a menu for more than three pages, and which page it opens on; T1616, added after the measure) | 21 on a hosted runner | 5 |

Shard 2 then held about 590 s of parts and shard 3 about 520 s. Both came in under conformance once
each job's set-up (about a minute) was added.

Evened again on 2026-12-22 (T418), when the cuts to conformance and the pictures had made the
shards the last jobs of a run: shard 1 was 12m04s and ended runs, against 10m10s and 10m34s
(run 50971817578). `switch` (28 s) went to shard 3 and `settled` (33 s) to shard 2; moving
`tasks` (1m29s) to shard 2 instead overshot (shard 2 12m16s, run 50975446325). After it: 12m20s,
10m56s and 10m54s (run 50980006574), on a runner about 1.2 times slower than the first; shard 1
stays the longest by about a minute. Of its parts only `worker` (23 s) moves without
overshooting another shard, for about 20 s; the rest is `main`, `menus` and `tables` in one
process (behaviour.py), `prototypes`, `prototypes-settled` and `tasks` (1m29s). A new part then
went in shard 3, or in 2 if it needed the compositor. The parts that came to `main` meanwhile were
placed by their times in `main`'s run 50980107498: `flick` (12 s) and `window-size` (4 s), which
need the compositor, in shard 2; `start-failures` (6 s) and `live-query` (3 s) in shard 3.
`back-to-back` (T440: two presses back to back, by the inspect interface and by real input) took
36 s in behaviour-3 (arm64) of run 51002286077, from the last line of `live-query` to its own
last line, and is in shard 3.
`closing` (T432: what runs as an app's process ends, 14 short app starts) needs the compositor
too and is in shard 2: about 2 s in run 50991951164.
`see-through-start` (T766: a see-through window's first frame, 16 short app starts) needs the
compositor too and is in shard 2; it takes 1 s on the remote machine.
`image-fonts` (T371: the fallback for each script drawn against the image's own fonts) is in
shard 2 since T436 (it was in 3), and the workflow's fonts step goes with it: the step reads the
shard from the part's own file, `parts/225-image-fonts.sh`. It takes 16 s on the remote machine. Its job also fetches the fonts before the container starts
(see "What is carried, and where"). Reading them from the registry, the first time a digest is
seen, took 90 s on arm64 (run 51010311369), when behaviour-3 took 12m44s.

Four shards since T436 (2026-12-22). With the cuts of T418 to conformance and the pictures, the
three shards had become the last jobs of a run: 12m32s, 10m59s and 10m43s (run 50982065061),
about 33 minutes of work against a build of about 4. `behaviour.sh` now prints each part's own
time (`behaviour.sh: part NAME took N s`), and the shards are evened by those lines. The first
split, from estimates, left shard 3 at 12m13s (`prototypes` took 259 s, not the 95 s of
2026-12-17) and shard 1 at 6m46s (run 50985413477); `windows` then went to shard 1 and
`animated-number` to shard 4. The parts' times in that run (arm64, seconds):

| Shard | Parts and their times | Sum |
| --- | --- | --- |
| 1 | `main`, `menus`, `tables` (one process) 291, `windows` 142, `prototypes-settled` 21, `shell` 14, then `worker` 24 | 492 |
| 2 | `lists` 310, `canvas-pan` 27, `focus-at-start` 20, `switch` 19, `cross-fade` 18, `settled` 17, `painter` 14, `window-size` 12, `flick` 12, `shape` 10, `scroll-points` 6, `session-start` 3, `patches` 1 | 469 |
| 3 | `prototypes` 259, `motion-set` 118, `shell-appearance` 15, then `tasks` 88 | 480 |
| 4 | `caret` 156, `animated-number` 63, `desktop` 56, `fade` 53, `canvas-reload` 50, `assistive` 26, `table-columns` 22, `pseudo-entries` 21, `fallback-fonts` 15, `min-size` 10, `template` 9, `blur` 9 (last), and twelve parts of 1 to 7 s | 520 |

`caret` is longer since T909 by its run between the whole scales: 39 s on a hosted arm64 runner
(gh-51393706331), so shard 4 comes to about 560 s until the parts are evened again.

Four parts came after that run, each in the shard with room for it: `shell-feed` (T431, 5 s) in
shard 1, `closing` (T432, under our compositor, 3 s) and `image-fonts` (T371, 16 s on the remote
machine, with the fonts' fetch) in shard 2, `back-to-back` (T440, 36 s) in shard 3.
`commands` (T094: two panels, each a focus scope, driven with real keys and the menu bar) took
about 5 s in behaviour-3 (arm64) of run 51022116794, from the last line of `live-query` to its
own last line, with its test app built before the session; it is in shard 1, the shortest
without the compositor (9m27s, against 2's 9m09s plus `image-fonts` and the fonts' fetch).
`input-at-once` (T908: keys and clicks while something moves, and what is typed fast in a long text)
took 28 s on a hosted arm64 runner (run gh-51399800080); it needs no compositor and is in shard 3.
`lifetime` (T486: an app that runs without a window, 15 short app starts, on sway and under our
compositor) needs the compositor and is in shard 2: 8 to 9 s in the workflow's container on the
remote machine (arm64), where `closing` took 2 s; 25 s there with T561's declared-size starts,
60 s (four runs, 20261222-194834-5665 and 20261222-195941-a21a) with T569's twenty-four early
closes, on sway and ours, each start holding its first render 1.5 s, and 85 to 86 s (two runs,
20261222-205837-e218) with main's memory checks and the start window's three checks (a first
render of nothing, a close while it loads, a start that wants no window). Its memory bound, 48 MB of private memory for
the kept process with no window, is set from that container's figures: 32.9 to 34.7 MB in three
runs (the test app, a window of 40 rows). The room, about 40 %, is for the x86_64 runner, whose
figure the first workflow run gives, and for the framework's own growth; what the bound is there
to catch is the allocator's pools coming back, which put the same process at about 88 MB.
Two cases of T541 open and close a heavier window many times, kept between, and read the memory
after two forced collections and the backend's release of free memory to the system.
`cycles`, a page of 1,000 buttons opened and closed 60 times, is judged where it has levelled
off (by the 20th close): what is in use grows within 2 MB from close 40 to 60, and the private
memory at the 60th close is within 34 MB of the windowless start's. Ten runs sat 20.1 to 24.1 MB
over the start; the reconciler keeping removed descendants (a leak at each close), 170 MB; the
core's node map kept (a fault that is bounded, so no growth), 47.1 to 50.8 MB. That last figure is from
before T581: the map's slots now hold a pointer and not the node, so a map kept empty is by its size
about 0.1 MB, and this case no longer sees it. `list-cycles`, a
list of 1,000 template rows opened and closed 30 times: what is in use at the 30th close within
2 MB of the tenth.

What is in use is the native allocations' bytes, by the allocator's own count, and the worker's
script heap (T696). Both cases judged the growth of private memory at first, and `list-cycles`
failed on 2026-12-23 at 4.3 MB over a room of 4 with nothing kept (run 51287451091): private memory
also counts free pages, held at one reading and given back at the other. The figures, in MB over
the 20 closes each case is judged on:

| | Private memory | In use |
| --- | --- | --- |
| `list-cycles`, 49 readings on the workflow's runners | 0.3 to 4.3 | 0.2 to 0.8 |
| `list-cycles`, ten runs on 2 processors and ten on 4 (20261223-090201-dc59) | 0.2 to 0.8 | 0.2 to 0.3 |
| `list-cycles`, each list's scratch tree kept, three runs | 17.8 to 19.8 | 17.9 to 18.0 |
| the same fault since a row's elements are small (T566), one run | 4.2 | 3.7 |
| `cycles`, 49 readings on the workflow's runners | -1.5 to 7.6 | -0.7 to 0.3 |
| `cycles`, ten runs on 2 processors and ten on 4 | -1.5 to 1.6 | -0.7 to 0.2 |
| `cycles`, the reconciler keeping removed descendants, three runs | 51.5 to 53.2 | 23.5 to 24.4 |

The room of 2 MB, 100 KB a close, is 2.5 times the worst good reading and 1.8 times under the smaller
fault (9 times before T566). So `list-cycles` also counts the scratch trees left, and there may be
none.

The private memory keeps a wide room of its own over the same 20 closes, 16 MB: twice the
most seen with nothing kept, it is there for memory mapped outside the allocator and the script
heap (a buffer a window, for one), which the count of what is in use does not see, from 0.8 MB a
close. `cycles`' bound over the start and `rest` are still on private memory alone. Both have the
room for the swing: over the start 10.8 to 21.3 MB of 34 in the same 49 readings, and `rest` -0.1
to 4.6 MB of 16. `rest` is there to judge what the machine holds, so in-use bytes would not do.

The cycles of the two cases take about 8 s and 3 s on the remote machine's container (4.0 s for 30
of the buttons' in T541's runs), and each settled read about 1 s more. `rest`, the buttons' page opened and closed 60
times read with no collection of the check's own, needs a collection at rest before each read and
the 60th close within 16 MB of the tenth: fourteen runs gave +2.4 to +9.2 MB; with the collection
off, +30.9 to +62.3 MB (ten runs), and with a full collection in its place, +25.5 to +61.2 MB
(seven).
`launches` (T486: launches that reach a running app, on the session bus of the shard's session)
took 8 s on the remote build machine's container, with its 22 checks (13 s before its waits were
cut; three pauses of 1.1 s remain, past the rate a caller is held to), and 13 s with T579's
`handoff` (20261222-220124-6333, 27 checks), 20 s with its signal and drain checks and main's
memory release at rest (20261222-222241-e04c, 31 checks), and 45 s with T558's 78
(20261222-233849-d2c8, its held ending's 1.5 s included; 52 s with 67 before the checks' hook shortened the quiet times of the
starts by the bus that refused, from 30 s to 2 s and 300 ms: KIT_QUIET_FOR_MS, the `test-hooks`
feature of the checks' build of the native module), and 71 s with T584's 94
(20261223-024038-fbce: its `serving` checks, 3 s of a root's look held by a hook, and the five
starts with no launch that wait their quiet time of 2 s), and 85 s with step 3's 101
(20261223-034546-1bc5: three more starts of the app, and opens whose paths a hook makes 1.5 s
slow to read), and 94 s with its review's 109 (20261223-041608-a460, 93 s with 4 processors:
four more starts by the bus, two of them waiting 1.5 s on such a path). It is in shard 2 beside `lifetime`, and needs no compositor: the bus is
the same under ours. The session sets `KIT_NEW_INSTANCE=test` (tests/lib/session.sh), so that
every other check's starts of one app are processes of their own; `launches` unsets it.

`scroll-into-view` (T779: an element brought into view, and the focus given to the first thing in one;
T1628: a padded area's padding kept in sight, `reveal_padding.py`)
takes 2 s on the remote machine (20261223-120712-8acf), beside its app's bundle, and is in shard 1.

`back-forward` (T548: the mouse's back and forward buttons as the app's Back and Forward) needs our
compositor and is in shard 2; without the binary it is UNJUDGED. Its script runs on macOS too (below).

`list-top` (T874: a list shown with one row first in view), `long-press` (T872: a press held still,
by a real pointer) and `scroll-place` (T549: scroll views that open where they were left; 3 s on a
hosted runner) are in shard 1.
`answering` (T662: an app whose code is stuck, loading, slow or ended, as our compositor finds it; its ping
waits 1.5 s there, not 3) took 28 s on a hosted arm64 runner (gh-51466206654), its two apps built. It
needs the compositor.

`description` (T544: an element's name and description, read from outside the app) takes 1 s on a hosted
runner (arm64, gh-51395234365), beside its app's bundle, and is in shard 4.
`blur-layers` (T1123: a blurred panel stays blurred in a group that fades, tilts or stretches) takes
4 to 6 s on a hosted runner (gh-51488955998), beside its app's bundle, and is in shard 4. It is drawn by the GPU painter
over the software driver.

`launch-token` (T511: a press in a bar brings an open app's window forward, and the same start without
the press's token does not; T773: so does a start by the app's id, `startApp`, running or not) took 7 s on the remote machine (20261223-085312-84dc), its own build of
the app included. It needs our compositor and is in shard 2; without the binary it is UNJUDGED.

`menubar` (T430: the menu bar as it ships, under sway, read from the display's pixels) took 14 s
in behaviour-1 (arm64) of run 51116298447, and 4 s on the remote machine; it is in shard 1
beside `shell` and `shell-feed`, for the same reason as `commands`. Since T555 it also checks the
volume over the system helper, which it takes from the build job (the shards' container has no
Rust); where cargo is and no helper was handed over (the remote machine, a developer's), its
build makes one, 10 to 11 s on the remote machine with the crates fetched; with neither, one FAIL
line, `menubar.system-helper`, says so.

`table-in-view`, `table-pictures` and `decoded-pixels` (T642: the rows in view a table reports, the
pictures in its rows, and pixels decoded elsewhere with what they cost) took 26 s, 6 s and 15 s on
the remote machine (20261223-065715-26d9 and 20261223-064723-66dd); they are in shard 1.

`overlay-surfaces` (T535: a menu at a small window's edge, in the window and in a popup of its
own, under our compositor on the CPU painter, 5 opens a path and the behaviors of each) took
30 s on the remote machine's container at 2 CPUs and at 4, with the compositor of T583 (run
20261223-021644-4db8; 61 s before it, when a dismissing press could need a second), and 39 s on a
hosted arm64 runner with its menus read over the accessibility bus (gh-51408385395); it needs the
compositor and is in shard 2. The backend's `overlay-surfaces` feature is built in by default,
its switch off but for this part's popup path; a module built without it makes both paths
UNJUDGED.

`shell-menus` (T879: menus out of a bar of the shell that never takes the keyboard, each way one can
end, from title to title, and the bar taken away and at another scale with one open; T535: the same
menu read over the accessibility bus, and no work done for a reader when there is none, counted) took
53 s on a hosted arm64 runner (gh-51408385395; 24 and 26 s before the reader's checks), before the cases
of a second surface (T808); it needs the compositor and is in shard 2.

`several-surfaces` (T808: two and five shell surfaces of one program, on sway and under our
compositor) took 26 s on a hosted arm64 runner (gh-51405107778). It is in shard 2, for the
compositor. `surface-gap` (T808: what the launcher and the lock screen do to the
bar's animation in the same program) took 19 s there; it needs no compositor and is in shard 3.

`launcher` (T972: the desktop's program with the bar and the launcher under our compositor, then the same
with a launcher that fails) took 63 s on a hosted arm64 runner (gh-51488872368). It is in shard 2, for
the compositor.

`surface-material` (T1068: the material of a shell surface, at scale 1 and 2: its corners, its shadow,
its opaque form, on a curve, closed and opened again, and shown by another surface) took 45 s on a
hosted arm64 runner (gh-51488872368). It needs the compositor.

`several-windows` (T820: an app of several windows, each with a size, a title, the keyboard, menus and
frames of its own, the app's first closed before the others; what a window tells of itself, one that
makes way for another, the window a launch goes to, and what a further one costs; on sway and under our
compositor, there also the material of two, T1068) took 45 s on a hosted arm64 runner (gh-51488872368).
In an earlier run (gh-51480080273) a second and a third window had their first frame 23 ms after they
were asked for, and took 1 and 3 MB of private memory (37 MB with the first). It needs the compositor.
What a further window does to the frames of the first is
`tests/bench/several_windows.sh`'s to say.

`may-confirm` (T949: a press or a key that came too early in its window confirms nothing, by the keyboard, the
pointer and assistive technology, and the second press of a double press that closes one window over another;
on sway and under our compositor) took 64 s on a hosted arm64 runner (gh-51510429254). It needs the
compositor and is in shard 2. `CONFIRM_MEASURE=1` measures how late the app reads a key.

`active-look` (T593: a window opened in front and behind, and its menu's keyboard taken by another
app's window, on sway and under our compositor) took 3 s in the workflow (run 51314909495); it needs
the compositor and is in shard 2.

`canvas-zoom` (T674: a zoomed page of each kind swiped to its four edges, and swiped while the zoom
still glides) took 120 s on the remote machine (20261223-080356-20c4; 153 s before it looked only
once at what the kinds of page share). Most of it is real swipes and the waits for the page to come
to rest. It needs no compositor and is in shard 3: shard 2, where `canvas-pan` is, already holds
`lifetime` and `launches`.

`desktop-look` (T810: our compositor with the wallpaper it draws, the menu bar, the windows' painter
and an app's window, light and dark, at scale 1 and 2) leaves its four pictures in the job's logs,
`desktop-look/<look>-<scale>.png`, to look at. It needs the compositor.

`dialog-height` and `checkbox-label` (T860, T870: dialogs in a window 360 points high, with real keys
through every choice, and labels too long for their row) took 35 s and 2 s on a hosted arm64 runner
(job gh-51377483246). They need no compositor and are in shard 4, the shortest.

`radio-tab` (T915: where Tab enters a radio group and a segmented control, and arrow keys pressed
faster than an app answers) took 13 s on a hosted arm64 runner (job gh-51385072108). It needs no
compositor and is in shard 4.

`lock-screen` (T310: the lock screen as the owner settled it: its one bar, the clock's roll frame by
frame, the field's dots until the answer, and signing in and locking again in the canvas's live
entry) took 35 s in behaviour-3 (arm64) of run 51369085283, its three test apps built with it. It
needs no compositor and is in shard 3. There is no GPU there, so it sees the gold's plain form.

`window-parent` (T1070: a window over another program's, on both painters under our compositor: its
first frame, a stuck app, an app or a window that goes, a desktop without the protocol, a second and a
third window of one app, and a file dialog used with real keys) took 71 s with a session of its own on a
hosted arm64 runner (job gh-51479750640), and 109 s on another one (gh-51481543624). On the first
machine it took 59 s without the app of several windows. In about 25 s of it an app answers nothing for
6 s, four times. It needs the compositor.

Each shard also builds the test apps and starts its session, about 25 s, before its first part.

What the fourth shard costs, measured on the shards of those runs: a job takes 19 to 21 s from
its start to the suite (the runner, the checkout, the artifacts, the container), and about 25 s
more for the test apps' builds and the session before its first check: about 45 s of runner
time a run on each architecture, two more jobs at once against the organization's limit of 60
(T424), and the wait for those runners when the limit is reached. What it saves: the longest
shard goes from about 12.5 minutes to about 9.5 (sums of 469 to 520 s, a job of about 9 to 10
minutes), so about 3 minutes off every verdict.

T359 also cut the caret checks' time without changing what they check. They had sent their
keys one call a key, each followed by a fixed 0.25 s: 408 keys in the selection's shape alone.
They now send each list of keys in one call, 30 ms apart, in the same order. On the remote
machine the part took 291.1 s before and 172.8 s after, with the same 84 PASS and no FAIL.

T1640 cut the prototypes' part the same way: of its 299 s, 229 were fixed waits, and starting all
its windows took 5. An input whose effect the check reads next now waits for the app instead
(`Answered` in `apps/prototypes/test/behaviour.py`):

- A frame asked for after the input is on the screen. The display system sends the app its input
  and the word that a frame was shown in order, so the input has been read by then.
- The app has answered it, nothing moves, and a second frame holds nothing newer.

An input after which something must not happen keeps the fixed wait, as only time can say that. So
does every recording of frames.

On a hosted runner (arm64) it took 299.8 s before and 225.5 to 226.0 s in three rounds after, with
the same 303 names, 298 PASS and 5 UNJUDGED in each. On the remote machine it took 270.8 s before
and 191 s after, with 303 PASS each time. On the hosted runner with every processor kept busy it
took 390.9 s before and 329.7 s after; there the fixed waits failed once (a key read before it had
arrived), and the new ones did not.

With eleven faults put into the apps, the same 34 checks fail in the old form and in the new one.

Measured and left as they are:

- `lists` waits 1.2 s after the app reports idle at the end of each glide, and that wait is
  needed. The inspect's idle returns before a glide has ended: in 46 of its 54 glide cases,
  frames were still drawn after it, up to about 830 ms later (remote machine, T359).
- `motion-set` sleeps a fixed 1.2 to 1.6 s after each change of set (about 27 s in all) so that
  the next motion starts from rest. Polling for rest instead would change how that start is
  judged, so it is not clearly the same check.
- `windows` spends about 50 s measuring its labels, one canvas edit a row, light and dark.
  Measuring every row in one edit would lay them out together, which is not the same
  measurement.

Splitting further does not shorten a run today: the conformance job (7m48s to 10m16s) is the
longest one, and a run is bounded by the build plus conformance. In conformance,
`canvas.sidebar-scroll` alone takes about 83 s in nearly every run, most of it waiting up to a
minute for the canvas to show its entry count; that is the next place to look.

A run on `main` is 25 jobs (a branch's 13 to 24, "What runs where"; 23 before T1247, 19 before T1127, 15 before the fourth shard, T436) and the organization runs 60 at once, shared with the OS workflows, so three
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

Its checks, here and on macOS 27, run on the Node we ship, 26.15.0 (T465): `tests/ci/node-mac` fetches
it from nodejs.org right after the checkout, holds it to its sha256 and puts it first on PATH, in 5 s.
The images' own are Node 22 on macOS 15 and 24 on macOS 27. The checks take as long as with those
(runs 51484563128 and 51486172687, 2026-12-24).

What it covers: everything of ours that is compiled for macOS into the native module (the
`#[cfg(target_os = "macos")]` code of the backend and the node host, and the renderer's macOS
code at the pin), and the link against the system frameworks. Then one check runs a window
there: `scroll.mac-flick.glides` (T457; `tests/conformance/mac_flick.py`, its window
`crates/backend-rune/examples/mac_flick.rs`), a flick posted through the system's event tap with
the system's momentum after the lift, which must glide on our physics. It needs the runner's
session to take posted input with its times, and Reduce Motion off: GitHub's macOS runners
have it on, under which a lift makes no glide by design, so the step turns it off first (and the
check reads it again). The renderer draws this window on the CPU there. (Asked with
`RUNE_CPU_FIRST=off`, it draws on the runner's own GPU too, a paravirtual one: T1123.) The runner
merges posted movements, so the check judges against the launch the window measured from the
events it took. Where the session does not let it judge, it says UNJUDGED with the
reason, as a warning on the run and in its summary, and the job stays green: UNJUDGED is not a
pass, and the fork's gate then runs the check in the macOS test VM (`patches/rune/README.md`,
step 5). It adds about 3 minutes to the job (its window's build, 140 s on a fresh runner, and
about 25 s of check).

A second check runs the menus of T535 there: `os.mac`
(`packages/components/test/overlay_surfaces_mac.py`), the app of
`packages/components/test/app/overlaySurfaces.tsx` in a 360 by 240 window without its title bar,
with the module above: its menus in the window (`KIT_SYSTEM_MENUS=0`), then in child panels of
their own (`KIT_OVERLAY_SURFACES=1` as well), then the system's own, as an app shows them with
neither set (T624), input posted through the system (`apps/tasks/test/macpointer.swift`,
compiled by the check with the runner's Xcode). The step runs the workspace's `npm ci`, installs
nothing else, and builds the app's bundle. It presses no point of
the window's own buttons, which lie over the content's top left. Each group of lines runs in an
app of its own, and one that is UNJUDGED does not stop the others; the press on the desktop comes
last, since macOS may answer it by moving every window aside. Pictures of the three looks, of our
own app's windows only, go into the job's logs (`overlay-mac/*.png`); `os.system.look` judges from
two of them that the system's menu is dark in a dark app and light in a light one. UNJUDGED (exit 2) is a warning
with its reason, as for the flick. Its time, with the window's path alone (run 51227565212):
34 s, of which `npm ci` 5 s and the bundle under 1 s.

A third, `os.mac.display-scale` (T762; `packages/components/test/display_scale_mac.py`), reads the
scale a component is given (`useDisplayScale`) in an open window, then switches the runner's
display to a mode of another scale (`macscale.swift`; the system puts the mode back as the check
ends) and reads it again. UNJUDGED where the display offers one scale only. It refuses to run
anywhere but in the workflow.

A fourth, `view-size` (T865; `packages/components/test/view_size.py`), is the Linux part's own script:
the size a component reads of an element (`useViewSize`) as the window is resized and the element is
moved, hidden and left alone. It goes through the inspect interface, so none of it is UNJUDGED.
After it, `first-size` (T865; `packages/components/test/first_size.py`; UNJUDGED where the runner is too
slow for the 150 ms such a window waits, in three starts, T1111): a window that is loading until
a picture is made at the size of its box has that picture in its first drawn frame.

A fifth, `os.mac.window-stays` (T858; `packages/components/test/window_controls_mac.py`), opens the
app of `packages/components/test/app/lifetime.tsx` with its window said to stay, reads which of the
window's three buttons take a press, and presses close and minimize through the system. UNJUDGED
where the session takes no posted input.

`back-forward.mac` (T548; `packages/components/test/back_forward.py`), the Linux part's own script and
app, presses the mouse's back and forward buttons through the system. UNJUDGED where the session
takes no posted input.

Another, `os.mac.present` (T843; `packages/components/test/present_mac.py`), asks a window that
stands still for one more frame (the inspect request `present`) again and again, with the painter
the renderer chooses and with its software one, and holds a still window to drawing nothing. A
request fails when no frame was drawn for it. The runner's display gives no frame a time on screen,
so its answers say `discarded`, or `sent` after 3 s, and both count. The software painter answers
itself, in milliseconds. About 80 s (81 in run 51398035679).

A sixth, `window.min-prop` (T439; `packages/components/test/window_min_prop.py`), is the Linux
part's own script (`min-prop`): the smallest size a window gives itself holds a drag of its corner,
posted through the system, and a size asked. The drags are UNJUDGED where the session takes no
posted input.

A seventh, `kept-size` (T565; `packages/components/test/kept_size.py`), is the Linux part's own script:
a window opens at the size the person left it, which the app is told once, as they let go of the
corner. The drag is UNJUDGED where the session takes no posted input; the sizes a window opens at
never are.

Another, `os.mac.control-tab` (T991; `packages/components/test/control_tab_mac.py`), holds two keys that
AppKit would keep to move among a window's views and that our renderer hands on: Control-Tab and
Shift-Control-Tab as an app's shortcuts, from a field and with nothing focused, with Tab and Shift-Tab
as before. The keys are posted through the system (`mac_input.py`). UNJUDGED, with why, where a press or
a key did not reach the window. About 15 s.

Another, `os.mac.several` (T820; `packages/components/test/several_windows_mac.py`), opens two windows of
the app that the Linux part `several-windows` uses, and holds what is AppKit's in each: its own three
buttons, one of them off in one window and on in the other, which of the two is in front, and the app's
first window closed before the other. A third that asks a question holds `mayConfirm()` there (T949): a Return
as it opens, and a first click without the keyboard. UNJUDGED where no press reached a window.

Another, `os.mac.reader-rows` (T1084; `packages/components/test/reader_rows_mac.py`), reads a list, a table
and a sidebar as a screen reader does (`macrows.swift`, compiled by the check): their rows are their own
children, an arrow key tells what VoiceOver follows, and a reader's press selects a row. In a list and a
table of 12,000 rows and a long sidebar it goes from row to row by the index each states, as VoiceOver
does, over the first 60 and the last 60 and back, with only the rows near the view told (T1121).
Under a field, a result that an arrow key chooses is told as the focused element (T1122).
`--whole` walks every row of the list, down and back, and is not run here. No screen reader runs: what
VoiceOver says was heard by hand on the macOS test VM. UNJUDGED where a press or a key did not reach the
window, or the system does not let the check read other apps.

`edit-menu.mac` (T1094; `packages/components/test/edit_menu.py`), the Linux part's own script and app,
picks Copy, Paste, Undo and Select All from the menus we draw (`KIT_SYSTEM_MENUS=0`) with a text field
focused. Its presses and keys are posted through the system: UNJUDGED where the session takes none.

What it does not: no other window, no test but the one below, no snapshot; the canvas's macOS
scripts, the JavaScript workspace and the fonts are not exercised; the Metal shaders are compiled by the renderer when
it runs, so they are not checked; x86_64 Macs are not built for. A patched renderer
(`KIT_RUNE_PATCH` in `build-mac`) is a local matter and is not built here.

`scroll-into-view` (T779) runs there too, the same script and app as the Linux part of that name: it
drives the app through the inspect interface and posts no input, so it is never UNJUDGED. Its one check
that needs real keys, the focus ring's, is Linux's only.

`blur-layers` (T1123) runs there too, the same script and app as the Linux part of that name, on the
runner's own GPU. It takes the backend's own pictures, posts no input and is never UNJUDGED. About 4 s
(run 51488983904). GitHub's runners have Reduce Transparency on, and the renderer then draws no blur in
any window: the step turns it off first, and the check asks that its panel is blurred at rest.

`description` (T544) runs there too, the same script and app as the Linux part of that name: an element's
name and description, and a window's name (T376), read from outside the app, there through the system's
accessibility interface (`macax.swift`, compiled by the check). It posts no input. UNJUDGED where the
system does not let the check read other apps.

`os.mac.script-fonts` (T1364; `packages/components/test/script_fonts_mac.py`) holds that Thai and Korean are
drawn from our own files (D232) and not from the Mac's: the app of
`packages/components/test/app/scriptFonts.tsx` renders a line of each off screen at 400 and 600, scale 2,
and each is the same pixels as with our file given alone and unlike the line without it. The Linux check
is `image-fonts`, whose probe asks fontconfig and so does not run on a Mac. It posts no input and is never
UNJUDGED. About 3 s, the app's build included (run 51556933327).

Its last check, `macos.fs` (T641, T690, T726), runs the tests of `@rouge-kit/fs` with the module just
built: the rename and the move that never replace another item and the open that takes only a regular
file, on a Mac's own file system. It opens no window and compiles nothing in Rust. Its line gives the
counts, how the races went, what a rename that changes only the case of a name answers there, and the time
it took.

It needs only the few seconds of `plan` (and on `main` not even that), so it runs beside the Linux builds and does not delay them. On a `kit/` branch it runs only when Rust or its build changed, or when asked ("What runs where"). Measured on
2026-12-17: 9m17s cold (10m52s at the next pin, on 2026-12-18; the build 8m24s, the renderer's main crate included; packing the
renderer 10 s, its upload 21 s) and 3m27s to 4m28s warm (the renderer's download 12 s and
unpacking 9 s, the toolchain 9 s, our three crates 2m43s), while a run's last arm64 Linux job
ends about 14 minutes after the push. A deliberate macOS-only type error in the backend failed
it with the compiler's error as FAIL lines while the Linux jobs of the same commit passed (run
50182099566). Hosted macOS minutes are not billed for a public repository.

### The same checks on macOS 27

The job `macos-27 (arm64)` runs every check above once more on macOS 27 (T1034), because the checks
on macOS 15 missed two faults that only 27 shows (T653, T991). It compiles no Rust: the macOS job
hands it the native module and the flick's window (the artifact `kit-mac-checks`, kept 3 days), so
one module is judged on both systems. What a check needs of Swift is compiled there, with Xcode 27.

- **When.** On `main`, and on a branch with `kit/tests/tools/ci macos`; not on every branch run. The
  organization has five macOS runners at a time, for all its repositories. The job takes one of them
  for about 8 minutes, after the macOS job has ended: 8m24s in the first run on `main`
  (51491335384), begun 4 s after the module was handed over.
- **Its share of the five places.** They give 120 hours a day. On 2026-12-21, 22 and 23, 36, 38 and 9
  runs on `main` had a macOS job; at 8.4 minutes each this one would have taken 5, 5 and 1 of those
  hours, 4% at most. The macOS job itself, on `main` and on branches, took 11, 13 and 41 (34%).
- **It decides no run.** `ci wait` does not wait for it, and `ci status` prints it with its red lines.
  A red line of it on `main` gets a task the same day, since nothing else holds it.
- **The image.** GitHub's label is `xcode-27`: it names the Xcode and not the system, and there is no
  label for macOS 27. Under this name the system was macOS 26 until September 2026. So the job says
  what it runs on (`macos-27.system`), and is red when that is not macOS 27. On 2026-12-23 it was
  27.0.1, while Apple's newest was 27.2: a fault that came after 27.0.1 does not show there.
- **A new check** in the macOS job gets a name in the file (`- &mac-<name>`) and a line in this job
  (`- *mac-<name>`). `ci.mac-module` is red when one is missing.
- **A check of this job alone**: `os.mac.font-memory` (T1080; `packages/components/test/font_memory_mac.py`).
  A font registered from its file takes its own size in memory, and not twice that, which a copy
  costs on macOS 27 only (T653). 20 s in the first run on `main`.
- **What the first run said** (51434409332): 113 checks passed there, and 116 on macOS 15. One was
  red, `os.mac.quit-asks`: macOS 27 sends an app no request to quit until it counts it as launched,
  0.35 to 0.75 s after our first frame, and the check asked sooner. The check waits for that now.
  On `main` (51491335384) 125 passed and none was red. Two were not judged, both of the display's
  scale: that runner has one display, at scale 1.

## The module main keeps

A worktree whose Rust is main's does not compile the native module for macOS on the development
Mac: it takes the one the workflow `kit-mac-module` made (T673). On the evening of 2026-12-22 eight
builds stood in line on that Mac, and the previews of the design rounds waited behind them.

- **Who makes it.** `.github/workflows/kit-mac-module.yml`, on `main` (and by hand on a branch, below), builds the module as the
  macOS job above does, stamps it (`apps/canvas/dev/addon-inputs`), loads it once in Node and keeps
  it as the artifact `kit-mac-module-<key>` for 3 days (about 16 MB). The key is a hash of the
  module's inputs, so a state that has its module already ends in seconds.
- **When.** On a push to `main` that changes those inputs. A landing whose commit says `[skip ci]`
  starts nothing: `kit/tests/tools/ci module [OLD]` after it starts the workflow, and does nothing
  when main's Rust did not change since `OLD` or when the module is kept already. It has its own
  line, apart from main's full runs: one at a time, the newest state next.
- **What a worktree takes** (`apps/canvas/dev/addon-prebuilt`, from `build-mac`): only an artifact of
  that workflow, on `main`, in this repository, started by a push or by hand, whose commit git finds
  in `origin/main` with the same inputs as the worktree. The bytes must have the digest GitHub
  gives, the module the hash its facts and its stamp say, and the stamp must match the worktree
  file by file. Anything else is refused with one line that says why, and the module is compiled as
  before.
- **What it may do.** It reads the repository and its artifacts, and nothing more; its actions are
  pinned; it has no `pull_request` trigger and must not get one, since what it makes runs on a
  person's own machine. The unit job checks these (`tests/ci/mac_module_test.py`).
- **Who uses it.** The previews and the pictures of a worktree. The main checkout compiles its own.

**A branch's module** (T2087). A branch that changes Rust has its own built the same way, after the
push:

```sh
kit/tests/tools/ci module --branch kit/NAME   # says the run
```

- Measured on 2026-12-27 (run 52126580199, a change in the core's Rust): the run 3 min 33 s from its
  start, the fetch 6 s, the first picture 8 s more. About four minutes, and nothing compiled on the
  Mac.
- The workflow runs on a `kit/` branch only when started by hand. A branch has a line of its own, so
  it never holds up main's; a second start cancels the first. It keeps no renderer build.
- A worktree takes main's module first. Only when there is none does it take the branch's: a run by
  hand on the branch it has checked out, whose commit is on that branch as `origin` has it and in the
  worktree's own history, with the same inputs. A later push that changes nothing the module is made
  of needs no new run. Digest, facts and stamp are checked as for main's.
- **Trust.** A module runs on the owner's Mac with their rights. A branch's code is compiled and run
  there already, by an agent's hand, for its preview; our workflow building the same pushed code adds
  no new source of code. The worktree that fetches it writes the branch into the stamp, so no other
  branch's checkout takes it, and never the main checkout.
- The branch needs this workflow in its own copy: merge `main` first.

## The renderer's compile on a 16 GB runner

Measured on 2026-12-17 (runs on branch `kit/t060-ci`), the renderer's compile fits a standard
runner (4 vCPU, 16 GB) without help: the largest single process (the renderer's main crate)
peaked at 5.5 GB and the whole runner at 7.0 GB, with no swap used. That is well under the about
14 GB measured on the local build machine; the cause of the difference was not looked into. The
build job still adds a 24 GB swap file (a few seconds) so that a heavier renderer degrades
instead of failing, and frees disk only if a runner image ever comes with less than 40 GB free
(the runners had 89 GB free on x86_64 and 106 GB on arm64).

| Job (arm64) | 2026-12-17 | 2026-12-22, after T418 (run 50980006574; before it, T416's run 50971817578) |
| --- | --- | --- |
| build, cold (no renderer artifact) | 11m39s: native module 6m16s, `scroll_trace` 3m35s, packing and uploading the renderer under a minute | not measured |
| build, warm | 5m33s to 5m56s: artifact download 75 s, unpack 6 s, container 70 s, our own crates 2m45s | 4m01s (run 50975446325; 4m00s before): artifact download 17 s, unpack 6 s, container 26 s, the module 1m25s and `scroll_trace` 1m18s. In one cargo call, 3m47s and 2m36s (run 50980006574), not kept |
| unit | 1m33s to 2m48s | in unit-pictures: 1m48s, of which the task tool's tests 1m07s |
| pictures | 2m29s to 3m08s | in unit-pictures: 6m48s, of which the snapshots 5m56s (6m15s), the prototypes at scale 2 213 s |
| unit-pictures, one job since T152 | | 9m20s (9m15s); the runner was about 1.2 times slower than T416's, so the prototypes' scale 1 (70 s and their checks) saved about 1.5 minutes at the same speed |
| behaviour shards (before the split: one job, 14m20s to 16m07s) | 3m46s to 6m04s | 12m20s, 10m56s, 10m54s (12m04s, 10m10s, 10m34s) |
| conformance | 9m15s to 10m16s | 10m44s (12m50s); `clean-install` 23 s (118 to 158 s) |
| whole run, push to the last arm64 result, warm | 14m02s to 14m55s, median 14m47s (five runs); before the split 19m12s to 28m04s, median 20m48s (eleven runs, two on `main` that waited 4 and 9 minutes for the previous `main` run) | 17.0 min (17.3); 16.8 min on T418's first iteration (run 50975446325). The median of the week's runs was 18.1 (perf-review/2026-12-22.md) |

On 2026-12-22 the verdict is bounded by the build (3m47s) and the longest shard (12m20s), not
by conformance any more. The three shards hold about 33 minutes of work: evened perfectly that
is about 11 minutes each, so a verdict of 15 minutes needs a fourth shard (two more runners a
run, one on each architecture, and about a minute of set-up each) or less work in the shards.

Only the build differs between a cold and a warm run; the test jobs do the same work either way.
x86_64 is about the same (build 14m12s cold, 4m54s to 8m42s warm; conformance 8m43s to 9m43s).
Setting up the container took 40 to 70 s per job when everything was installed in it, most of it
`dnf`, and up to 26 minutes when a mirror was slow; from the prepared image it takes 18 to 31 s
(44 s for the x86_64 build, whose image is the larger; run 50221625545). In a warm build the
module takes 1m25s and `scroll_trace` 1m18s (run 50975446325): cargo compiles the backend crate
a second time for the example (the call names the backend, so its `default` feature is on, which
changes the crate's hash), and links the example with thin LTO. Both in one cargo call took
2m36s (run 50980006574): the second compile is a few seconds, the cost is the two links, and
one call saved 7 s, so it was not kept (T418).

## Which job runs a crate's own tests

Every crate of `kit/`'s workspaces that has tests, and where they run (T542, 2026-12-23):

| Crate | Tests run in |
| --- | --- |
| `kit-core`, `kit-style-resolve`, `kit-macros`, `kit-web` | unit-rust |
| `kit-autocorrect` | unit-rust; its four floors, which need dictionaries, in the autocorrect job |
| `kit-backend-rune` | build, stage `backend-tests` |
| the system helper's workspace, `system/` (`artwork`, `helper`) | unit-rust, stage `system` |
| `kit-node-host`, `kit-web-cef`, `vinput`, `web-probe` | they have none |

The backend's tests link with the renderer, which only the build job has compiled. As the release
profile has it, that link took 77 s on arm64 and 86 s on x86_64, and every verdict waits for the
build job. The stage turns the optimizer off for this one crate: 17 s and 19 s (hosted runs
51400203052 and 51400214190), with the 42 tests themselves under a second. The renderer is not
compiled again, and neither the module nor `scroll_trace` is rebuilt after it. The test program (79
MB) is left out of the kept renderer build. The renderer's own tests are not built.

A test that fails there fails the build job, so the run's other test jobs do not start.

The headless scrolling tool (`scroll_trace`) is linked the same way since T959: 22 s, against 93 s
(arm64, hosted run 51403740287). The conformance checks read its output, so both builds were run on
all 289 traces those checks ask for: the output was the same, byte for byte (8.2 MB). It takes
4.4 s for all of them, against 2.4 s. The file is 77 MB, against 34. The native module is not linked so:
its speed is what the checks time.

The system helper is compiled beside the native module since T1127, at a lower priority, and the
stages after the module go on beside it. Every test job waits for the whole build job, so what it
does after the module counts in every verdict. Timed on hosted runners, two rounds each (runs
51480069711 and 51480106437), until everything was built:

| | arm64 | x86_64 |
| --- | --- | --- |
| one after the other | 220 s | 217 s |
| the system helper beside the module | 193 s | 200 s |
| the scrolling tool and the backend's tests beside it too, in a copy of the target folder | 184 s | 198 s |

The runner's four processors are the limit: the module alone keeps three of them busy. The third
way is not taken, for its second target folder and the few seconds it gives. Both runners were slow
ones: the module took 120 s there, and takes 70 to 75 s on others.

The stage `system` runs the helper's six families of checks side by side since T1247: their time is
mostly waits, each has a bus and folders of its own, and `system/tests/run.sh` prints each one whole.
On hosted runners, with the helper built, the script took 411 to 423 s one after another and 119 to
121 s side by side, the same 419 names: 20 rounds of 20 green on arm64 and 8 of 8 on x86_64, on 4
processors. Held to 2 (measured before `units` was there), `player.one-that-starts-among-three-at-full-speed` fails in one round of four
with nothing beside it (7 of 28), so two processors are no measure of company.

The stage itself stays alone in the unit job. It was tried beside the job's other stages, 20 rounds
on 4 processors (arm64): two were red, one in `apps.written-to-without-end`, which passed every
round with no stage beside it, and one in a kit-core test. The verdict would gain nothing while the
shards take longer than the unit job.

## The prepared image

Every Linux job used to pull a bare Fedora image and install its packages, Node and, for the
build and unit jobs, Rust from the network: 35 to 68 s per job at the median, and up to 10
minutes when a Fedora mirror was slow (measured on T136 over 18 runs on 2026-12-18; 25 of 248
set-ups took more than two minutes, and every long one was spent in dnf's package download). The
jobs now start from an image that already holds all of that.

- **Where:** `ghcr.io/rougeos/rouge-kit-box`, a package of its own linked to this repository
  (never under the product image's name, `ghcr.io/rougeos/rouge`). Two images per architecture:
  `<hash>-<arch>` for the test jobs, and `<hash>-<arch>-rust` for the build and unit-rust jobs, which
  is the first with the build packages and the toolchain added as one more layer.
- **The tag rule:** `<hash>` is the first 16 hex digits of the SHA-256 of the image's inputs:
  `kit/tests/ci/box-base` (the base image, pinned by the digest of its multi-arch index),
  `kit/tests/ci/setup-fedora.sh` and `kit/rust-toolchain.toml`, in that order. So the image a
  commit needs is known from the commit alone (`kit/tests/ci/box.sh tag` prints it), and two
  branches with different inputs can never share or overwrite a tag. A tag that exists is never
  pushed again.
- **Using it:** `box.sh start` asks the registry for the tag (no login: the package is public),
  pulls it (stopped after 4 minutes, tried twice), starts the container from it and only makes
  the user `ci` with the runner's uid (`setup-fedora.sh --user`). The job's log says which it
  did, and the build job's step output `box` is `prepared` or `installed`.
- **A card in it:** `box.sh start --card` (the unit-rust job, and an agent's hosted job) loads the kernel's
  `vgem` on the runner and hands its card in as `/dev/kit-card`, where no renderer looks for one.
  `kit-web`'s tests take a real buffer from it. With `CI` set they fail without it, so that they
  are never quietly not run.
- **The fall-back:** when the tag does not exist (a branch that changed one of the inputs, the
  first run after a toolchain move) or cannot be pulled (the registry does not answer), the job
  installs everything as before, from the pinned base. No job fails because the image is missing;
  it only takes a minute longer.
- **Measured** on 2026-12-18 (T136): the images are 1275 MB (arm64) and 1334 MB (x86_64)
  unpacked, and 2469 MB and 2629 MB with Rust; making both took 3 minutes on arm64 and 1 on
  x86_64, pushing them about 2.5 and 1.7 minutes. Starting from them, the container step took
  18 to 30 s on arm64 (the pull is nearly all of it) and 17 to 44 s on x86_64, against medians of
  40 to 68 s and worst cases of 7 to 26 minutes when everything was installed. The first run
  from the image (50221625545) gave the same PASS counts as `main`, and its last arm64 result came
  12m53s after it started, against the 14m47s median.
- **Making it:** the `box image (<arch>)` job runs after a build job that had to install, and
  only then; it runs `box.sh image --push`, which starts the pinned base, runs `setup-fedora.sh
  --install` in it (with the checkout mounted read-only, so nothing of the checkout is kept),
  commits it, does the same with `--install --rust` on top, and pushes both. It is the only job
  of the workflow with `packages: write`, signed in with the workflow's own `GITHUB_TOKEN` (no
  other token, no secret). It runs for pushes to `main` and to `kit/<name>` branches of this
  repository; never for a pull request or a fork, whose runs use a tag already published or the
  fall-back. So the first run after a change of the inputs installs in every job and publishes
  the image, and every later run with the same inputs starts from it.
- **Changing the set-up:** edit `setup-fedora.sh` (what goes in the image is its `--install`
  part; what every job does, its `--user` part) and push: the branch's first run falls back and
  publishes the new tag, and the next one uses it. A new version of Node also needs its sha256 for
  macOS, in `node-mac` beside it; nothing else is needed. The image holds the
  packages as they were on the day it was made: Fedora's updates come in when an input moves.
- **Moving the base:** `box-base` holds the reference
  `registry.fedoraproject.org/fedora:44@sha256:<digest>`. To move it, replace the digest with the
  one `skopeo inspect --raw docker://registry.fedoraproject.org/fedora:44 | sha256sum` prints (or
  `docker buildx imagetools inspect registry.fedoraproject.org/fedora:44`), on Linux, and push.
  If Fedora's registry ever stops serving the pinned digest, the fall-back takes the plain tag
  with a warning on the run's page: move the pin then.
- **The fonts** are not in the image: they are committed in `kit/fonts/files` (D97), so no job
  downloads them. Until T202 every Linux test job fetched them: 8 jobs a run on `main`, 3
  downloads and about 36 MB each (290 MB a run), and one refused connection failed five jobs of
  a run.
- **Cargo in the unit-rust job, offline:** the build job packs what the unit-rust job's cargo needs
  (`tests/ci/cargo-offline.sh`, from its own cargo home: the renderer's git database cut to the
  locked commit, the registry's index, and the crates that `kit-core`, `kit-style-resolve` and
  `kit-macros` build and test with, fetched there first if the carried cargo home lacks them)
  into the artifact `kit-cargo-<arch>`, kept 1 day (this run's jobs and a re-run the same day);
  only the unit-rust job downloads it, and runs cargo with `CARGO_NET_OFFLINE=true`.
  Without it (no file made, the artifact expired or not downloaded), cargo fetches as before:
  about 17 s a job, nearly all of it the renderer's git repository from github.com.
- **Bounds on what still downloads:** the pulls, 4 minutes a try, twice for the prepared image and
  three times for the base; dnf (fall-back only) drops a mirror slower than 256 KB/s for 20 s and
  stops an attempt after 5 minutes, once more after that; the Node download, 20 s to connect, 2
  minutes and at least 100 KB/s an attempt, three attempts; the renderer, the
  built files and our compositor come with `os/tools/ci-get-artifact`, which opens a connection
  again that is silent or slow for 30 s and gives up after 15 minutes; the other artifacts with the
  ready-made step, stopped after 5; the whole container step after 25. The tool asks GitHub's API
  twice a file, about 26 calls in a run's arm64 half. They come out of the budget all jobs of the
  repository share, 15,000 an hour, of which 385 were used when it was read (hosted run
  51484324721, 2026-12-24).
- **The remote build machine** (`docs/remote.md`) does not use the published image: it makes its
  own from the branch's `setup-fedora.sh` (all of it, `--install` and `--user` at once), as
  before.

### Superseded tags

Every change of the inputs leaves the old tags behind. The kit coordinator deletes superseded
tags at the weekly performance review, keeping the ones that `main` and the open `kit/` branches
need (`kit/tests/ci/box.sh tag` at their heads; it prints the tag of the machine it runs on, so
read the hash and keep both architectures and both variants). Listing them, with their dates:

```sh
gh api 'orgs/rougeos/packages/container/rouge-kit-box/versions?per_page=100' \
  --jq '.[] | [.id, .created_at, (.metadata.container.tags | join(","))] | @tsv'
```

Deleting one version (its id from the first column; all its tags go with it):

```sh
gh api -X DELETE orgs/rougeos/packages/container/rouge-kit-box/versions/<id>
```

Both need a `gh` token with the `read:packages` and `delete:packages` scopes
(`gh auth refresh -s read:packages,delete:packages`).

## What is carried, and where

- Within a run: the native module, `vinput` and `scroll_trace` go from the build job to the test
  jobs as the artifact `kit-bin-<arch>` (kept 7 days).
- Between runs: the compiled renderer (`kit/target/release` and cargo's downloaded sources) as
  the artifact `kit-renderer-<arch>-<renderer commit>-rust<toolchain>` (kept 30 days). A build
  uses the newest one from `main` or from its own branch, and makes a new one only when none
  exists, so it is rebuilt when the pin or the toolchain moves. Cargo still rebuilds whatever is
  stale in it, which is always our own crates. A run started by hand with `fresh` ignores it.
  **A landing on `main` that moves the renderer's pin is followed at once by a kit run on `main`**
  (`gh workflow run kit.yml --ref main`): until it has kept its build, every new branch and every
  hosted job that compiles builds the renderer from nothing.
  The macOS job carries its own the same way, as `kit-renderer-macos-arm64-<renderer
  commit>-rust<toolchain>` (737 MB).
- Between runs: the image's own fonts and fontconfig files, for the behaviour part `image-fonts`
  (T371), as the artifact `kit-image-fonts-<arch>-<image digest>` (about 120 MB, kept 30 days).
  Only the shard that runs the part fetches it. When none exists, that shard reads the dev
  image pinned in `tests/ci/image_fonts.py` from the registry (2.1 GB streamed, about 80 s on
  the remote machine) and keeps only the fonts. A failed read makes the part UNJUDGED with the
  reason.
- From `main` to the development Mac: the native module for macOS, `kit-mac-module-<key>` (about
  16 MB, kept 3 days; "The module main keeps", above).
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
- Fonts: the same Fedora font packages as the build machine plus Inter and Fira Code from `kit/fonts/files`.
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
