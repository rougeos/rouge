# An agent's own jobs: on a hosted runner or on the remote build machine

One command, `kit/tests/tools/remote`, runs an agent's command on either of two places, with the
same words to start, list, read and stop it.

## Which place

| The job | Where | Why |
| --- | --- | --- |
| Repeats of a check, a fault put in on purpose, a small build (a helper, a crate, the compositor) | a hosted runner, `--hosted` | many at once, no line |
| A check of the framework as a kit run built it | a hosted runner, `--hosted` | the built modules are fetched |
| Figures from pinned processors, or compared with each other (`taskset`, `tests/bench`, an A/B) | the build machine | always the same processors; hosted runners differ from each other |
| A build that needs the warm folders: the framework's Rust changed again and again | the build machine | about half a minute warm, under 2 minutes on a hosted runner (102 s measured), more than 4 when it finds no renderer build (267 s) |
| Anything that may not be public (below) | the build machine | a hosted run is public |
| The full check a branch lands on | a `kit` run ([ci.md](ci.md)) | neither place's result is a check |

Without `--hosted` a job goes to the build machine, because its command may hold what must not be
published. The tool says at the start which place it took and why.

**A hosted job is public**: its command, its output and its files, from the moment it runs. Never in
one: a secret, a personal detail, a path of someone's machine, and nothing of a security fault that
is not fixed yet. The tool refuses a command that holds a home folder's path, a private key or a
token, packed ones included. That catches slips only: what a command prints is yours to know.

## On a hosted runner

Push the branch first (`[skip ci]`); it must hold `.github/workflows/kit-job.yml`, so merge `main`
once if it does not.

```sh
id=$(kit/tests/tools/remote start --hosted kit/t061-menu-keys -- 'cd .. && tools/yarn install --immutable && tools/yarn test')
kit/tests/tools/remote wait "$id"      # the output once it has ended; exits with the command's status
kit/tests/tools/remote status "$id"    # queued, running, passed, failed, stopped, unknown
kit/tests/tools/remote log "$id"       # the output again, from the copy in build/hosted-jobs/
kit/tests/tools/remote stop "$id"
kit/tests/tools/remote run --hosted kit/t061-menu-keys -- '...'   # start and wait in one
```

- Give the command as one quoted string, with no `bash -c` in front: several words are refused, on
  both places. (Until 2026-12-23 they were joined without their quotes: `bash -c "$(cat job.sh)"` ran
  only the script's first word through `bash -c`, and a lone `set` printed the container's variables
  in a public log.)
- The command runs as on the build machine: from `kit/`, as the user `ci`, in the same container,
  with the workspace's packages installed. The runner has 4 processors, and the command 45 minutes.
- **The built modules.** The job takes the native module, the system helper, `vinput`,
  `scroll_trace` and, when it is still kept, our compositor from a kit run whose sources are all the
  same: a run of the branch, of `main`, or one of the hundred newest of other branches. The start
  says which run, or that none fits. When it found one, leave `crates/node-host/build-addon.sh` out
  of the command; `KIT_BUILT` is `yes` inside the job then.
- **`yarn test` needs the native module with the checks' hooks**: without them `openFile` and `matchFilters`
  in `packages/apps` fail. Run `eval "$(tests/lib/session.sh start 2)"` and
  `KIT_ADDON_FEATURES=test-hooks crates/node-host/build-addon.sh` first (a `--rust` job).
- **A job that runs behaviour parts ends red on any `UNJUDGED` line** of a part it was run for, by
  a test of its own: a part that finds no compositor is skipped and `behaviour.sh` still exits 0.
- **The job's container is not the workflow's machine.** The desktop's workflow runs on the bare
  machine, which has a system bus with a login service and lets 512 messages wait in a socket for
  datagrams; the container has neither bus nor service, and lets 10 wait. A check that meets one of
  them (what the compositor logs at its start, a full socket) is green here and may be red there: try
  it in an OrbStack machine too, which has both (T1739).
- **A command that compiles the framework** also gets the renderer's compiled build. The tool sees
  it when the command names that build (`build-addon`, `cargo ... -p kit-...`); `--rust` asks for it.
- Files written in `$KIT_JOB_FILES` come back in `build/hosted-jobs/ID/files`, up to 500 MB. GitHub
  keeps them 7 days. On the build machine the folder exists too, and stays there.
- `--x86_64` takes an x86_64 runner. Built modules for it exist only where a kit run had
  its x86_64 jobs. `--task` and `--as` say what for and who, in the run's name;
  without them the tool reads the task in the branch's name and its owner on the board.
- `--macos` takes a Mac (arm64), for Rust that is only for macOS. There is no container on it, so the
  command runs as the runner's own user, with the toolchain of `kit/rust-toolchain.toml` and without
  the workspace's packages or built modules; it gets none of the runner's variables. Macs are few, and
  `main`'s own runs need them: one job at a time, and none while a landing's run waits for one. The
  run's name says `(macos)`, in `list` too.
- The checkout holds one commit. For another: `git fetch -q --depth 1 origin BRANCH` in the command.
- The output can be read once the run has ended, not before. `wait` reads the
  answer that all waits share, at most a minute old ([ci.md](ci.md)), and ends after 90 minutes.
- Exit status: as below, with 1 for a run that ended before its command did, 3 when GitHub does not
  answer a start or a stop, and 4 when a run has not ended. A start whose answer was lost is never
  given again: `list` shows whether the run exists.

Measured on 2026-12-23, three jobs started together (runs 51370442503, 51370442715, 51370442742):
the answers were in hand 2 min 7 s after the command was typed. Each spent 34 to 37 s preparing; the
commands took 10 s (five repeats of a package's tests), 5 s (a fault in TypeScript, caught) and 32 s
(the system helper compiled from nothing). Later ones the same day: a behaviour part with the
built modules 40 s, and the native module compiled again after a change in Rust 102 s with the
renderer that an earlier run built, 267 s where there was none to take ([ci.md](ci.md), "What is
carried, and where"). The command runs with `CI=true`, as in a kit run: the renderer's build script
watches it, and without it cargo compiled the renderer's main crate again.

Why it exists: over the two days before, 1,329 jobs ran on the build machine. Since midnight of the
second they had waited 10 minutes at the median, and one in ten more than 37, to run for 3. Of all
of them 12% named pinned processors or a bench, and 54% compiled no native module.

# The remote build machine

The owner has provided a second machine for remote builds (T078). It runs kit's builds and
targeted checks in the same Fedora 44 container as the workflow (`kit/tests/ci/`, `kit/docs/ci.md`),
so that they do not load the owner's laptop and keep going when the laptop sleeps. It is reached
with the owner's remote tool; one command, `kit/tests/tools/remote`, does everything from a
worktree.

## Setting it up

The machine is named outside the repository: the repository is public. Put three lines in the
gitignored `build/remote.env` of the main checkout (or of your worktree), or in the environment:

```sh
KIT_REMOTE_HOST=<the remote tool's label for the machine>
KIT_REMOTE_ROOT=<the absolute path of the repository's checkout on it>
KIT_REMOTE_SESSION=<the remote tool's session to run in>
```

The coordinator has the values. Without them the command says what to set and exits 2.

## Using it

The machine works on what is pushed: push your `kit/<name>` branch first. Work in progress goes there too: a push whose head commit's message holds `[skip ci]` starts no
workflow run, so push as often as the checks need and keep the unmarked push, the one that starts
the run to land on, for when they pass. ("Push once" in a brief means one workflow run, not one
push. Found 2026-12-18: five agents were queued for the laptop's three build slots, holding their
single push, while this machine ran one job.) One trap: the workflow's path filter compares a push with the
branch's previous push, so an unmarked push that adds only docs or task files on top of marked
pushes starts no run. Start it by hand then: `gh workflow run kit.yml --ref kit/<name>`.

```sh
kit/tests/tools/remote run kit/t061-menu-keys -- crates/node-host/build-addon.sh
kit/tests/tools/remote run kit/t061-menu-keys -- 'eval "$(tests/lib/session.sh start 2)"; bash packages/components/test/behaviour.sh --only menus24'
kit/tests/tools/remote suite kit/t061-menu-keys behaviour   # the workflow's job, after its build job

id=$(kit/tests/tools/remote start kit/t061-menu-keys -- 'cd .. && tools/yarn install --immutable && tools/yarn test')
kit/tests/tools/remote status "$id"    # queued, running, passed, failed, lost, unknown
kit/tests/tools/remote wait "$id"      # prints the output as it comes, exits with the run's status
kit/tests/tools/remote log "$id"       # the whole output so far
kit/tests/tools/remote list            # the newest runs (a waiting one with its place), the free disk,
                                       # kit's own use and the remote session's windows
kit/tests/tools/remote stop "$id"
kit/tests/tools/remote records 2       # one line a run of the last 2 days: times, exit, what it compiled
```

- `run` and `suite` start a run and follow it: the output comes in pieces, every couple of
  minutes, and the command exits with the run's status. `start` (and `suite --start`) returns a
  run id at once.
- A run lives on the machine, in its own container. It goes on when the laptop sleeps or the
  command that started it is killed; `wait` and `log` read it afterwards (runs are kept 14 days).
- The command runs as in the workflow's container: from `kit/`, as the user `ci`, with Node and
  the Rust toolchain of `kit/rust-toolchain.toml`, sway and Mesa's software renderers, and the
  workflow's scripts working in place (`tests/ci/suite.sh` runs inside the container,
  `KIT_IN_BOX=1`). The worktree is at `/src`, the logs of `suite` in `/src/build/ci-logs`.
- `suite JOB` runs `tests/ci/suite.sh build` and then `tests/ci/suite.sh JOB` (unit, behaviour,
  pictures or conformance): the same stages as the workflow's jobs, so the same FAIL lines.
  It needs a branch that has `KIT_IN_BOX` in `tests/ci/box.sh` (main after T078).
- A command is the agent's own steps only. The tool's set-up (its job scripts) has run once,
  as root, before it, from the run's own copy in its run folder, which no other copy of the tool
  can change while the run waits (T540). A command that runs those scripts again stops at once
  with exit 2 and "this is the tool's own set-up script ... send only your own steps".
- A failed run prints its FAIL lines like the workflow does; `lost` means its container ended
  without a status (the machine's Linux VM was restarted, for instance): start it again.
  `unknown` means the machine's docker did not answer that time; `wait` keeps asking.
- Exit status: the run's own for `run`, `suite` and `wait`; 2 for a usage or configuration
  error; 3 when the machine cannot be reached; 5 when the remote-access tool kept refusing the
  call for three to five minutes (the machine is up: try again later); for `status`, 0 passed,
  1 failed or lost, 4 still going.
- A call that the remote-access tool refuses before it runs anything is asked again, with waits
  that grow (T540). A run's start is never given twice: when its answer is lost after it was
  given, the tool asks the machine whether the run exists. On 2026-12-22 every call was refused
  for about an hour, "the session already has its maximum of 64 windows": 56 windows left open
  by a finished task's agent. Each call now closes, besides its own windows left by a killed
  caller, any window of the session over a day old whose programs have all ended, and `list`
  prints the session's window count against its 64.

### The line for a slot

Two runs hold the two slots; the others wait, and take a slot in the order they were started
(their run id begins with the time it was made), not whichever asks first when one frees (T540;
on 2026-12-22 a run of 16:01 still waited while one of 16:12 ran). `list` and `status` give a
waiting run's place, and the run's log says it as it changes.

- A run in the line touches its `runs/ID/queued` every 2 s. One not touched for 10 s is taken for
  dead (its container killed, the machine's VM restarted) and passed over, so a dead run holds
  the line 10 s at most. A run that ended, stopped included, has its exit file and leaves it.
- `--proof` (after `run`, `start` or `suite`) marks a landing's proof: it goes before the others
  that wait, never before a running one. It is used on the coordinator's word only.
- A run started by a copy of the tool older than this (a branch that has not merged main since)
  does not join the line: it waits as before and takes a slot whenever it finds one free, ahead
  of the line. `list` shows it as "outside the line (started by an older tool)". Merge main to
  wait in turn.

## Building the compositor there

The container's image has only the framework's own libraries, not the development files of the
session and input libraries the compositor links (libseat, libinput, libudev, GBM, libdrm). These
lines download those packages into the slot, unpack them, and point pkg-config and the linker at
them; then cargo builds in `desktop/compositor`. Put them at the start of the command (they hold
no single quote, so they go inside `remote run BRANCH -- '...'` as they are):

```sh
set -e; T=$(git rev-parse --show-toplevel); D=$T/build/compositor-libs
mkdir -p "$D/rpms" "$D/root"
[ -n "$(ls "$D/rpms")" ] || dnf download -q --setopt=cachedir="$D/cache" --destdir "$D/rpms" \
  libseat-devel libseat systemd-devel libinput-devel libinput mesa-libgbm-devel mesa-libgbm \
  libdrm-devel libevdev mtdev libwacom libgudev >/dev/null
if [ ! -e "$D/root/done" ]; then
  cd "$D/root"
  for r in "$D"/rpms/*.rpm; do rpm2archive - <"$r" | tar xzf -; done
  # A library link the packages leave dangling points at the copy in the image.
  for l in usr/lib64/*.so*; do
    if [ -L "$l" ] && [ ! -e "$l" ]; then t=$(readlink "$l"); [ -e "/usr/lib64/$t" ] && ln -sf "/usr/lib64/$t" "$l"; fi
  done
  sed -i "s|^prefix=/usr|prefix=$D/root/usr|; s|^libdir=/usr/lib64|libdir=$D/root/usr/lib64|; s|^includedir=/usr/include|includedir=$D/root/usr/include|" \
    usr/lib64/pkgconfig/*.pc usr/share/pkgconfig/*.pc 2>/dev/null || true
  touch done; cd "$T"
fi
export PKG_CONFIG_PATH=$D/root/usr/lib64/pkgconfig:$D/root/usr/share/pkgconfig:/usr/lib64/pkgconfig:/usr/share/pkgconfig
export LIBRARY_PATH=$D/root/usr/lib64 LD_LIBRARY_PATH=$D/root/usr/lib64
cd "$T/desktop/compositor"   # then: cargo build --release, or its checks (with `--features test-hooks`)
```

`build/compositor-libs` is a slot's leftover like any other (below, "Limits"): it goes after
3 days unwritten, or sooner when the slot holds more than 5 GB of them, and the lines make it
again in under a minute. The compositor's own `target` there is bounded the same way.

## When to use it, and when the workflow

- First read "Which place" above: most short jobs go to a hosted runner.
- Use the machine for the loop on the framework's Rust: build what you changed and run the one check
  your change touches. A warm build of our own crates takes about half a minute there.
- Use the workflow (`kit/docs/ci.md`) for the full check before landing, for x86_64, and for
  anything the coordinator will read: a branch lands on a workflow run, not on a remote run.
- The first compile of a branch, and its ordinary checks, go to a workflow run that the agent
  starts itself, once per head (`gh workflow run kit.yml --ref <branch>`, `kit/tests/tools/ci
  macos|x86|all`); nothing is pushed to the branch while that run goes. (On 2026-12-23 sixteen jobs stood in line there, six of them first
  compiles that a free runner would have done at once.)
- Never wait on the machine. If it cannot be reached (exit 3), if it says its disk is short (it has
  then cleaned what it may, see "Limits"), or if your run is queued behind others for long, push and
  use the workflow instead, and say so in your task's log.
- Pictures and anything on macOS stay elsewhere: the machine runs the Linux container only.
- A cargo command there carries `--locked`, as the workflow's do. Without it cargo quietly
  repairs a `Cargo.lock` that a merge left short, the remote proof passes, and the workflow's
  first job fails on the same tree a minute in (it happened on 2026-12-22, after a merge that
  took main's lock whole and dropped two entries of the branch's own).

## How it works

On the machine, under the checkout's gitignored `build/` and nowhere else:

- `build/kit-remote/`: cargo's home (the downloaded crates and the renderer's git checkout), Yarn's
  cache, the locks, the runs (`runs/<id>/`: log, exit status, times) and the scripts the command
  sends with every call (it installs nothing on the machine).
- `build/worktrees/kit-remote-<n>`: one worktree per slot, each with its own `kit/target`.
  A run takes a free slot (the one that last ran its branch, if free) and checks its commit out
  there, so cargo rebuilds only what differs from that slot's last run. A slot's first target
  folder is a copy-on-write clone of another slot's, so the renderer is compiled once.
- A docker image `kit-remote-env:<hash>`: the Fedora image set up once by
  `tests/ci/setup-fedora.sh --rust`, rebuilt (about a minute) when that script or the toolchain
  changes; older ones are removed.

## Limits

- The machine is for kit only for now, by the owner, 2026-12-17 (the base-OS work does not build
  there). If that changes, these limits are revisited.
- An Apple Silicon Mac: 18 cores, 36 GB of memory. The macOS test VM runs on the same host
  (about 16 GB, and it stays up): the two share the host, so a heavy job in one slows the other.
  The Mac's Linux VM, where the containers run, is capped at 32 GB since 2026-12-17 (it was
  16 GB); that cap is a ceiling, not memory the host has to spare, so kit's containers get
  explicit limits that sum to what the host has free with the macOS test VM up.
- Two slots (`KR_SLOTS`): two kit runs at once, a third waits. Each run's container is limited
  to 6.5 GB (`KR_MEM`), so the two sum to the 13 GB the host had free with the macOS test VM up,
  less 4 GB kept for the host (measured 2026-12-17: 48% of its memory free when idle, never
  under 34% with three runs at once, one of them compiling the renderer). Cargo runs 6 jobs per
  run (`KR_JOBS`); one compile of the renderer's main crate at a time (5.9 GB there, and it
  passes within the 6.5 GB limit). Were the macOS test VM stopped, three slots of 7 GB would fit.
  The values are at the top of the script's machine side; `build/kit-remote/limits.env` on the
  machine overrides them.
- What a third slot would cost (measured 2026-12-22, T540; not built):
  - Disk: about 11 GB, what each slot holds today (11.0 and 11.7 GB, its target 7.2 and 7.8),
    at most 13.4 by the tool's bounds. With 24 GB free and no run starting under 15, it does not
    fit until about 2 GB more is freed (3.1 GB of the machine's images are unused).
  - Memory: up to 6.5 GB more at once. Of 1,840 runs, the median peaked at 1.0 GB, one in four
    over 3.8, one in ten at the 6.5 GB limit. Three at the limit (19.5 GB) fit in the Linux VM's
    31.4 GB, but the host's 36 GB already held 21.7 GB compressed with the macOS test VM up.
  - Processors: three runs of 6 cargo jobs fill the VM's 18.
- A slot's folder is a mount shared from the host, and it does not keep file names that are not
  valid UTF-8: two such names can become one. A test that makes such names fails there and
  passes on a hosted runner (seen 2026-12-23: the Files app's `windowState` test, "Linux byte
  names", fails at `mkdir` with EEXIST, on `main` as well). Such a test takes its scratch root
  from the environment (`FILES_TEST_ROOT` for the Files tests): point it at a folder inside the
  container that is not under the slot, and remove it when the job ends. A failure of this kind
  is not a finding against a branch; say which test and why, and read it on the workflow.
- The suites are bound by waiting, not by the processors: the components behaviour suite took
  the same 11 minutes alone and with two other runs beside it.
- Disk: kit keeps within about 35 GB there, by the tool itself (T456), and no run starts with
  less than 15 GB free on the machine. `list` prints kit's use beside the free disk: its folder
  (cargo's home), each slot and its target folder, and the image. The bounds, each applied by a
  run before its command:
  - A slot's target folder: emptied when it has grown past 8 GB (`KR_TARGET_MAX_GB`).
  - The compiler's incremental caches in it and in the compositor's: each goes when it has grown past
    800 MB (`KR_INCREMENTAL_MAX_MB`). Cargo never empties them, and the crates already built stay.
  - A slot's leftovers: what agents' commands wrote under its `build/` (cargo output folders,
    renderer checkouts, pictures), `kit/build`, `kit/tests/results` and the compositor's target.
    An entry where nothing was written for 3 days goes (`KR_SCRATCH_DAYS`); then, the least
    recently written first, entries go while the rest holds more than 5 GB
    (`KR_SCRATCH_MAX_GB`). The run's log names each entry of 100 MB or more that went. Keep what
    you need between runs under 5 GB, or write it again: the slot a run takes is not chosen.
  - cargo's home: past 3 GB (`KR_CARGO_MAX_GB`) its git checkouts and unpacked crates go, which
    cargo makes again offline from its own database and archives (about 0.7 GB is left). Only a
    run that is alone on the machine does it, holding the other slots' locks meanwhile, since a
    build reads them.
  - The image, about 3.4 GB, one at a time; each slot's worktree a few hundred MB with
    its `node_modules` (178 MB).

  A start that finds less than 15 GB free cleans first (T2498), since no run could start to do it. It
  removes what the bounds above allow, in every slot and in cargo's home; then, one at a time, the
  largest leftover of any slot, until there is room. What goes is named in the start's answer.
  - Nothing goes while a run or an image's set-up is up, or when docker does not answer. The start is then
    refused as before, and the next one with nobody up cleans.
  - Starts come one at a time, so that no run begins under a cleaning. One that has waited 5 minutes
    for the others is refused.
  - A target folder within its bound, Yarn's cache and the image are never removed for room. When that is
    all there is, the start is refused and says what each slot's target and cargo's home hold.
  - The check of it, `tests/ci/remote_disk_test.py`, runs the script on a copy of the folders, with
    stand-ins for docker and the free disk.

  Measured on 2026-12-22, before these bounds: kit used 62 GB. Each slot held 14 to 25 GB, most
  of it leftovers (12.5 GB in one slot, 60 and more entries under its `build/`, of which only
  about 0.5 GB was unwritten for three days, so an age rule alone bounds little), and cargo's home
  13.1 GB, 12.1 GB of it git checkouts: 34 of the renderer, one a pin or a patched branch, about
  310 MB each, never removed. The first run with the bounds left 4.7 GB in its slot and 0.7 GB in
  cargo's home; free disk went from 27 to 38 GB. The checks before a run cost about a second.
- A command run in a slot never runs `git worktree`, `git gc` or `git prune`, and fetches nothing:
  the slot is a worktree of the machine's checkout, and inside the container the other worktrees'
  paths do not exist, so git takes them for deleted. On 2026-12-22 one `git worktree prune` in a
  job removed both slots' records, and every job failed at its checkout for ten minutes. The
  slots are locked since, which a prune respects, and a slot that has lost its record is given it
  back over its files by the next run. To build another branch's code in a job, merge it into
  your branch first.
- A slot is a worktree that keeps its ignored files between runs. A run of a commit with the Yarn
  workspace at the repository's root (T244) first removes a `kit/node_modules` left by a run of an
  older commit, which would be found before the root's packages; `tools/yarn install` (from `kit/` or the root) then
  installs at the root.
- arm64 only: x86_64 is checked by the workflow.
- The command reads output through the remote tool's terminal: a run's output is plain text,
  and a very long log (over about 100,000 lines) is cut in `log`; read `/src/build/ci-logs` with
  a `run` instead.
