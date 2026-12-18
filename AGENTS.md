# Rouge

Rouge is a new Linux-based operating system: immutable base, reproducible cloud builds, a Rust desktop environment, containerized apps and dev environments, and a first-class agent manager. The product vision lives in [specs/00-vision.md](specs/00-vision.md). Read it before doing any work.

This file holds the working rules for every agent in this repo. It grows as the project owner gives guidelines; do not add rules they have not given.

## How work is organized

- An orchestrator agent (Claude Fable) plans the work, writes and maintains the specs, delegates, and reviews results. It does not do most of the implementation itself.
- Implementation and research are delegated to Claude 5.5 agents by default.
- Codex Astra 6.2 (`codex exec`) is the escape hatch: use it when work is stuck or not making progress, or for a review or a second look.
- If you are a delegated agent: stay inside the scope of your brief, and report what you did, what you verified, and what you could not verify.
- Delegated agents do not commit or push to `main`. The orchestrator commits there after reviewing the work. When a brief names a work branch (needed for anything that runs in GitHub Actions), the agent may commit and push to that branch only, from its own git worktree under `build/worktrees/`, and never force-pushes.
- The repository is public. Never write secrets, personal details, or local machine paths into tracked files.
- Commits carry no agent attribution. Do not add `Co-Authored-By` trailers, "Generated with" lines, or any other mention of the agent or model that wrote the change, in commit messages or pull request descriptions. This holds for every agent, whatever its own defaults say.

## Coordinator responsibilities

These apply to coordinators only: the orchestrating session of an area (see Tasks). A delegated agent has none of them.

- Before the owner is told that something is ready to look at, the orchestrator looks at the running thing itself, opened the way the owner will open it (from `main`, after a clean install), and reads what it shows: its tree, its log and its pictures. Tests passing in an agent's own folder are not that check (owner, 2026-12-15: "Make sure to check the work.").
- Coordinators hunt for bottlenecks and say so (owner, 2026-12-16: "Let's make sure we ruthlessly identify bottlenecks moving forward and don't get stuck in this way." "Coordinators are responsible for identifying bottlenecks and surfacing them so that we can over time increase velocity."). When work is slower than it should be (agents waiting on a build slot, on a check, on a review, on the coordinator, on a machine, on the owner), the coordinator finds out what is actually limiting it, with a measurement and not a guess, fixes what is its own to fix, and tells the owner plainly what the limit is and what would lift it, without waiting to be asked. An agent that waits more than a few minutes on something other than its own work says so in its task's log. The first case, for the record: an evening of slow landings on 2026-12-16 turned out to be memory (one compile of the renderer's main crate takes about 14 GB in a 20 GB build machine), found only when the owner asked. The owner said it again on 2026-12-17 ("As your job as the coordinator, make sure to identify bottlenecks that would allow us to move faster."): this is part of a coordinator's job all the time, not only when work is visibly stuck. A coordinator looks for what would make the work faster: it reads where the time went, in runs that passed too, and in the hours when nothing moved (agents stopped, a machine asleep, a question unanswered), and it keeps the current limits, each with its measurement and what would lift it, in front of the owner. The second case, for the record: a build that passed on 2026-12-17 had taken 105 minutes instead of 45, because a cancelled run had saved an empty cache entry and every later run on that branch built the kernel again; it was found by reading the step times of a green run.
- A review of performance bottlenecks at least once a week (owner, 2026-12-17: "once a while (at least once a week), start subagents to review the performance bottlenecks. Both of the build system, and the product itself. We want continuous improvements of all our system."). The coordinator starts agents that measure where the time and the resources go, in two places: the build system (how long a change waits for its builds and tests, what is rebuilt that need not be, what the caches hold, what queues) and the product itself (for the OS: start-up, sign-in, update, sleep and wake, memory and disk use, image size; for the desktop: frames, input delay, start of an app, memory). Each review is a task on the board; it ends in a ranked list of cuts with a measurement for each, and the ones worth doing become tasks. A review that finds nothing says what it measured.
- The coordinator's watch on the board must be able to wake it (owner, 2026-12-17: "I replied to some tasks. Make sure you're watching the files."). `tools/task watch --area <its area>` runs as a background job that the session is told about when it prints, not as a detached process whose output nobody reads; the coordinator checks that it is still running whenever it reports to the owner, and starts it again after each answer it handles. The first case: three answers sat for minutes on 2026-12-17 because the watch had been started detached.

## Tasks

Every piece of work has a task file in `tasks/`, and the board in the main checkout is what the owner watches (D77, D78; format, fields and tool in [specs/14-task-board.md](specs/14-task-board.md)).

- Every task has an area from `tasks/areas.md` (`os`, `kit`, `apps`), and each area has a coordinator: the orchestrating session for that part of the project (`os`: the base system's; `kit` and `apps`: the desktop's). Where these rules say "the orchestrator" about a task, they mean its area's coordinator. A coordinator's session keeps `tools/task watch --area <its area>` running: it prints a task the owner has just created (owner `unassigned`) or just answered.
- A task that is blocked on the owner goes to the owner's inbox in the app: `tools/task ask ID "question" [--option ... --option ...]`. The owner's answer comes back in the task file and through the coordinator's watch.

- Whoever hands out work creates the task first (`tools/task new`), or names the existing one, and puts its id in the brief. If you are given work with no task id, ask for one or create it.
- While you work on a task, keep its file current with `tools/task`: `start` when you begin, `log` at each real step (a finding, a commit, a result of a check, a change of plan), `block` the moment you are waiting on someone, `check` as its "Done when" items become true. Do it as you go, not at the end: the point is that the board is true while the work is happening.
- Always go through `tools/task`. It writes to the main checkout's `tasks/` folder; the copy of `tasks/` in your own worktree is not the board, so do not edit it.
- Only the area's coordinator marks a task `done` (`--by coordinator`), after checking the work and landing it on `main`. A delegated agent that has finished logs its result and says so in its report.
- Task files are public like the rest of the repository: no secrets, personal details or local machine paths; name people by role.
- The orchestrator commits `tasks/` to `main` when a task is created or done.

## Specs

- `specs/` holds one Markdown file per area, indexed in [specs/README.md](specs/README.md).
- Specs are the source of truth for decisions. When a decision is made or changed, update the spec in the same change.
- Each spec separates what is **decided** from what is **open**. Do not treat an open question as settled.
- Only the orchestrator changes a decision in a spec. Delegated agents propose changes in their report.
- [specs/open-questions.md](specs/open-questions.md) is the single list of open questions and decisions. The orchestrator maintains it. If you hit a question that is the owner's to answer, report it; do not answer it yourself.

## Decision records

Every core decision is recorded clearly enough to be published. The project will have a public site, in the manner of Oxide's RFDs, where people and agents can read the rationale behind each core decision. Write every record for that reader: someone with no access to our conversations.

- One file per core decision in `decisions/`, named after its ID in [specs/open-questions.md](specs/open-questions.md) (for example `decisions/D018-from-source-base.md`). The table in `open-questions.md` stays as the index, one line per decision.
- A record states, in this order: the decision in one or two sentences; its status (decided, refined, superseded, or reversed) and date; who decided; the problem and context; the options that were considered; why this option was chosen; what it costs and which consequences were accepted; what it supersedes or is superseded by; and links to the specs that hold the detail.
- Record the real reasons. If the reason was a preference, a constraint or a bet, say so. Do not invent a rationale that was not given; if a reason is missing, ask.
- A decision that is changed is not edited away: the old record is marked superseded and links to the new one, so the history can be read.
- Records are written when the decision is made, in the same change that updates the specs.
- The usual limits for a public repository apply: no secrets, personal details or local machine paths.

## Targets and infrastructure

- The repository is `rougeos/rouge`. The org's older repos (`rougelegacy`, `rouge-akmods`, `rouge-config`, `rouge-registry`) are legacy; do not read from or write to them unless asked.
- The base is built from source: a BuildStream project on freedesktop-sdk, delivered as a bootc OCI image. Everything of ours, the desktop included, is a BuildStream element; there is no Containerfile. See [specs/07-from-source-base.md](specs/07-from-source-base.md). The earlier Fedora bootc image is kept under `reference/` as a comparison baseline only.
- Every build input is pinned. Bit-for-bit identical images are a goal, measured on every build.
- The image contains only what freedesktop-sdk provides plus our own elements. There is no package manager in it: a library the desktop needs must exist in freedesktop-sdk or be added as an element.
- Do not patch freedesktop-sdk elements; a patch loses the public build cache for everything that depends on them. Fix upstream or add our own element.
- Rouge targets both x86_64 and aarch64.
- The app framework lives in `kit/` and is designed in [specs/13-app-framework.md](specs/13-app-framework.md). We own everything a developer writes against (a React renderer, a Rust interface, a component library); Rune is the renderer underneath. Nothing specific to Rune may appear in those interfaces: only the backend crate names it. Changes to Rune are commits on our fork, `rougeos/rune`, not requests to its maintainers. The look is in `kit/design/`; behaviour follows the classic macOS interface guidelines (D63). The fork is rebased on upstream at least once a week, so that we do not fall behind (owner, 2026-12-16); the steps are in `kit/patches/rune/README.md`, and each rebase is a task on the board.
- Builds run on GitHub Actions and publish to GHCR.
- On the owner's Mac (Apple Silicon), OrbStack runs containers and Linux build machines. It cannot boot our disk image, so boot tests use QEMU with swtpm.

## The owner's machine

- Keep files inside the project folder. VM images, downloads, caches, scratch files and build outputs go under the gitignored `build/`, not in the home folder, the Library, or temp locations.
- Do not install anything on the Mac itself without the owner's approval. Installing inside an OrbStack machine, a container or a VM is fine.
- If something must live outside the project folder, say so in your report, with its location and size, so it can be removed later.
- Do not keep the Mac awake: no `caffeinate` or similar hold. It is not needed (owner, 2026-12-16: "When plugged in it won't sleep anyway, and when not plugged in it won't have internet."). So while the Mac is on mains power, local agents, waiters and the lab's plug tool keep running; when it is not, nothing that needs the network can run from it anyway. Builds on GitHub Actions and the lab machine carry on either way.
- Do not build Chromium from source on the owner's Mac (owner, 2026-12-15: "Chromium is very heavy to build, so let's not do this on this machine just now"). Work that needs web content uses prebuilt engine binaries. If a from-source build becomes necessary, the orchestrator proposes a plan to the owner first (where it builds, how long, what it costs). The owner will provide a dedicated build machine for Chromium when that point comes.

## Notes and memory

- Anything worth remembering across sessions goes in this repository, so every future agent sees it: working rules and pointers in this file, decisions and open questions in `specs/`. Do not keep project knowledge in an agent's private memory.
- The repository is public, so the same limits apply to notes: no secrets, personal details or local machine paths.

### Pointers

- More disk space on GitHub's hosted runners: first check whether GitHub now offers a better way (larger standard runners, leaner runner images). Otherwise the workflows in the Universal Blue org's repos (`ublue-os`) and the DaVinci Resolve Flatpak repo in the `flatsoftware` org free a lot of space; reuse what fits and credit the source.

- CI concurrency: a push to a branch whose `base` run is still in progress cancels that run, tests included. Wait for the run to finish before pushing changes under `os/`, or mark a commit that needs no build `[skip ci]`.

- Builds on the owner's Mac share its processors and memory with the owner. Every build and test suite that an agent runs in an OrbStack machine goes through the shared lock, `build/locks/heavy <command>` (three slots across all agents; a job is stopped after 40 minutes), at low priority. The lock also routes Rust compiles through a shared compile cache (sccache; the binary under `build/tools/`, the cache under `build/sccache/`), so the renderer at the pinned commit is compiled once for everyone (owner, 2026-12-16, asked for both after builds queued for hours). An agent runs the checks its change touches and reports which; the orchestrator runs the full suites once, on the combined tree, before landing. The lock and the cache are local files under the gitignored `build/`: if they are missing on a fresh checkout, the orchestrator recreates them. The lock also lets only one compile of the renderer's main crate run at a time across all agents, because that one compile takes about 14 GB (measured 2026-12-16); a build queued behind it is waiting, not hung. The renderer's own test suite is never compiled or run, on any machine: a renderer change is type-checked and proved through the framework's suites.

- The framework's full checks run on GitHub Actions on standard runners, asynchronously, so that nobody waits for them (D79; workflow `kit.yml`, how to use it in `kit/docs/ci.md`). A push to `main` or to a branch named `kit/<name>` that touches `kit/` or `tools/` starts a run: a build, then unit tests, behaviour, pictures and conformance in parallel, on arm64 and x86_64, about 15 minutes when the renderer's pin has not moved and about 25 when it has (measured 2026-12-17). An agent whose brief names a `kit/<name>` branch pushes there and reads the result with `kit/tests/tools/ci status` (or `wait`, or `pictures`), and goes on with other work meanwhile; the build machine is for quick, targeted runs of what a change touches, not for the full suites. The coordinator lands on a run it has read. A new push to the same branch cancels its run in progress (never on `main`). x86_64 reports without failing a run until it has proven steady. A timing check on a loaded runner prints UNJUDGED, which is not a pass. The workflow keeps nothing in the Actions cache: the compiled renderer travels between runs as an artifact. The repository's Actions cache limit is 50 GB since 2026-12-17 (D162; it was 10 GB), but only the first 10 GB are free: use above that is paid for by the gigabyte, and while the organization's spending budget does not allow it, GitHub makes the whole cache read-only once 10 GB are reached, and every save fails with a warning that is easy to miss (found 2026-12-17: no entry had been saved for 16 hours, and runs rebuilt what they should have restored). The owner raised the organization's Actions budget to 40 dollars that evening ("I've updated the budget to be $40."), which is meant to let the cache grow past 10 GB (all 50 GB would cost about 2.80 dollars a month at the price in D162), and it does: on 2026-12-18 a run on `main` saved a 2.8 GB entry with 11 GB already stored, and the cache stood at 13.9 GB afterwards. Entries of merged branches and superseded entries are deleted all the same, so that what is paid for is used; an entry unused for 7 days is deleted by GitHub; a refused save is treated as a fault to report the same day; a workflow that wants more than a few gigabytes there says so to the OS coordinator first. The organization may run 60 jobs at once (D162; it was 20).

- Remote build machine: the owner has provided a second machine for kit's builds and checks (kit only for now; owner, 2026-12-17). `kit/tests/tools/remote run|start|suite|status|wait|log` runs a pushed `kit/<name>` branch's command, or one of the workflow's suites, in the workflow's own Fedora container there; a started run goes on when the laptop sleeps, and is read later with `wait` or `log`. Use it instead of the laptop's build machines for quick, targeted Linux builds and checks (measured 2026-12-17: the native module cold in 2m23s against 5m14s on the laptop, 31 s warm); land on a workflow run, as before. Its name and path live in the gitignored `build/remote.env` of the main checkout, never in tracked files. Never wait on it: if it cannot be reached, is short of disk, or is busy, use the workflow and say so in the task's log. Two jobs at once, 6.5 GB each, because the macOS test VM shares that host: a heavy job in one slows the other. Usage and limits are in `kit/docs/remote.md`.

- macOS tests: the owner has a macOS virtual machine, reached with their `rex` command, that may be used for macOS testing of the app framework (offered on 2026-12-15: "It's not doing anything else"). Keep everything there under one folder, leave the sessions already on it alone, and do not unlock or work around its screen lock. Windows, synthetic input and VoiceOver are fine there; they are not fine on the owner's own Mac.

- Test lab: a physical x86_64 test machine (Alienware Aurora ACT1250, RTX 5080) is on the owner's network, with a KVM for its screen and keyboard and a smart plug for its power. How to reach it, the tools, and what was checked are in [lab/README.md](lab/README.md). Credentials are in the gitignored `.env`; never print or commit them. The owner approved wiping that machine's whole disk on 2026-12-14; the approval covers that machine only. The owner is not next to the lab machines and must not be needed to get one out of a stuck state: before any step that could leave a machine unable to start or to boot our OS, know the way back that uses only the remote tools (the KVM, which may be restarted, the plug, SSH), and if there is none, do not take the step. A stuck machine is the agent's problem to solve with those tools. The lab machine is shared between workstreams: no test holds it for long (owner, 2026-12-15: "we're going to need that machine for more things, so you can't plan more long 70min tests like that. Find other ways to debug the problem."). Keep a test to a few minutes, and get evidence in ways that do not occupy the machine. The lab exists to test the OS. Do not investigate a machine's own quirks (firmware, TPM counters, the KVM) beyond what blocks the OS work: note them in a line, take the shortest safe way around, and move on.

## Privacy

- Do not put the project name, the owner's name, or any detail of this repo into web searches or requests to outside services.
