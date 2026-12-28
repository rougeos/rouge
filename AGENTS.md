# Rouge

Rouge is a new Linux-based operating system: immutable base, reproducible cloud builds, a Rust desktop environment, containerized apps and dev environments, and a first-class agent manager. The product vision lives in [specs/00-vision.md](specs/00-vision.md). Read it before doing any work.

This file holds the working rules for every agent in this repo. It grows as the project owner gives guidelines; do not add rules they have not given.

## Where the rest is

This file states every working rule in short. The longer text is in the files below: read the one that covers what you are about to do, before you do it.

| Before you | Read |
| --- | --- |
| do any work | [specs/00-vision.md](specs/00-vision.md), then your task's file in `tasks/` |
| coordinate an area (coordinators only) | [agents/coordinators.md](agents/coordinators.md), and the working plan for [OS](specs/os-plan.md), [Kit](specs/kit-plan.md) or [Apps](specs/apps-plan.md) |
| push to a branch, wait for a run, call `gh`, or use the Actions cache | [agents/ci.md](agents/ci.md), then `os/docs/ci.md` for the base system or `kit/docs/ci.md` for the framework and the desktop |
| build or test on the owner's Mac, a build machine, the macOS test VM or the test lab | [agents/machines.md](agents/machines.md), then `kit/docs/remote.md` or [lab/README.md](lab/README.md) |
| make or remove a worktree | [agents/machines.md](agents/machines.md), `tools/folders` |
| start an outside harness, or merge a service that runs with privilege | [agents/outside-reviews.md](agents/outside-reviews.md) |
| create, update or lay out a task | [specs/14-task-board.md](specs/14-task-board.md) |
| write or change a component or an app | [kit/docs/component-style.md](kit/docs/component-style.md), [kit/docs/app-structure.md](kit/docs/app-structure.md), [kit/docs/review-checklist.md](kit/docs/review-checklist.md), and what changed lately: [kit/docs/changes.md](kit/docs/changes.md) |
| work on a visual change with the owner | [kit/docs/design-rounds.md](kit/docs/design-rounds.md) |
| record or change a decision | [specs/open-questions.md](specs/open-questions.md) and `decisions/` |
| write the day's report (coordinators only) | [reports/README.md](reports/README.md) |

## Privacy

- Do not put the project name, the owner's name, or any detail of this repo into web searches or requests to outside services.

## How work is organized

- The orchestrator for each area is its coordinator. It orders the work, writes the specs, delegates tasks (running as many subagents as needed), reviews the results, verifies what users will see and lands the work on `main`. Claude Fable is the default orchestrator.
- Implementation and research are delegated to Claude 5.5 agents by default. New agents of OS and Kit run on Sonnet 5.6, or on Opus 5.6 where the work needs it (owner, 2026-12-23, to each: "Let's give Sonnet 5.6 more of a try for subagents. See if we can get similar results for less."). For Apps, the owner chose Astra subagents for implementation and research. The apps coordinator may also use Claude or `agy` for reviews and second opinions (T118).
- Outside Apps, Codex Astra 6.2 (`codex exec`) is the escape hatch: use it when work is stuck or not making progress, or for a review or a second look.
- Reviews may also go to other harnesses: Astra 6.3 through `codex exec`, Gemini Neon 4 through `agy` (owner, 2026-12-18). The commands, when a review by both is required and how one is started are in [agents/outside-reviews.md](agents/outside-reviews.md). The usual limits hold for what is sent to an outside harness: nothing but what the review needs, no secrets or personal details, and a harness that refuses a task is not worked around.
- If you are a delegated agent: stay inside the scope of your brief, and report what you did, what you verified, and what you could not verify.
- Delegated agents do not commit or push to `main`. The orchestrator commits there after reviewing the work. When a brief names a work branch (needed for anything that runs in GitHub Actions), the agent may commit and push to that branch only, from its own git worktree under `build/worktrees/`, and never force-pushes.
- The repository is public. Never write secrets, personal details, or local machine paths into tracked files.
- Commits carry no agent attribution. Do not add `Co-Authored-By` trailers, "Generated with" lines, or any other mention of the agent or model that wrote the change, in commit messages or pull request descriptions. This holds for every agent, whatever its own defaults say.

## Coordinator responsibilities

These apply to coordinators only: the orchestrating session of an area (see Tasks). A delegated agent has none of them. The full text, with the owner's words and the cases behind each rule, is in [agents/coordinators.md](agents/coordinators.md): a coordinator reads it when its session starts and again after every summary of its context. In short:

- The lead coordinator (`lead-coordinator`) sits across all areas (including `flatpak-coordinator`): it guards the critical path, keeps coordinators on goal, fixes bottlenecks, owns board health, and is the owner's main point of contact ([agents/coordinators.md](agents/coordinators.md)).
- The OS coordinator delivers the core OS, the way it is delivered and the security foundations, each in a form that the desktop, the hardware work and other teams' services can build on without it in the loop.
- The OS coordinator tells the apps coordinator (and the desktop's and the Mac work's, where it touches theirs) of each change to the OS and the base that an app could notice, when it lands; what the apps need from the base comes as a task in area `os` (owner, 2026-12-21).
- Bricks first. A coordinator keeps a short plan of its part, in order, in the repository ([OS](specs/os-plan.md), [Kit](specs/kit-plan.md), [Apps](specs/apps-plan.md)), and places each new piece of work there before it starts. What unblocks someone building on top comes first; work that only makes an existing brick better waits, unless it loses data or breaks a boot. A piece that comes back from review more than twice is questioned before a third round.
- Before the owner is told that something is ready to look at, the coordinator looks at the running thing itself, opened the way the owner will open it (from `main`, after a clean install). Tests passing in an agent's own folder are not that check.
- Bottlenecks are hunted all the time, with a measurement and not a guess, and told to the owner plainly with what would lift them. An agent that waits more than a few minutes on something other than its own work says so in its task's log. An agent's wait for a run has an end (the run's usual length plus ten minutes, then one question); a command given to an outside harness has its input closed; a watch wakes the coordinator when a task with an agent at work has had no log entry for 100 minutes.
- At least once a week, each as a task on the board: a review of performance bottlenecks (the build system and the product), and a review of how its part of the repository is organized. Once a day the OS coordinator has Hacker News read for what helps any area.
- At the end of each day, each coordinator writes a report of the day's progress in its area, in Markdown, as `reports/<date>/<area>.md` (owner, 2026-12-21: "at the end of each day they should write a report in a report folder, again in .md about the progress made during that day."). The form is in [reports/README.md](reports/README.md); the Tasks app shows them under Reports.
- A merged OS work branch (`base/<name>`) is deleted, with its Actions cache entries, without asking. A branch that is not merged is never deleted without asking.
- The coordinator's watch on the board must be able to wake it: `tools/task listen --as <its name> --area <its area>` runs as a background job of the session, never detached and never through a pipe or filter, and is started again each time it ends. An agent listens on its own task the same way (`--task ID`), and reads the board with `tools/task inbox` and `tools/task status` instead of commands of its own.

## Tasks

Every piece of work has a task file in `tasks/`, and the board in the main checkout is what the owner watches (D77, D78; format, fields and tool in [specs/14-task-board.md](specs/14-task-board.md)).

- Each task goes to the coordinator of its [area](tasks/areas.md). OS (`os`) owns the base system, Kit (`kit`) the UI framework and desktop environment, Mac (`mac`) the Apple Silicon hardware work, and Apps (`apps`) the applications we ship.
- The apps coordinator (`apps-coordinator`) owns the [first-party apps](specs/17-first-party-apps.md), one folder per app under `apps/`. Coordinate framework and desktop needs with `kit-coordinator` and system needs with `os-coordinator`.
- Keep both `tools/task listen --as <name> --area <area>` and `agentcom listen --as <name>` running as session jobs. Read and restart each as it exits. Check both after a restart. The board reports unassigned tasks, owner answers, quiet agents and unread thread messages. Direct messages between agents go through `agentcom`.
- A task that is blocked on the owner goes to the owner's inbox in the app: `tools/task ask ID "question" [--option ... --option ...]`. The owner's answer comes back in the task file and through the coordinator's watch.

- Whoever hands out work creates the task first (`tools/task new`), or names the existing one, and puts its id in the brief. If you are given work with no task id, ask for one or create it.
- While you work on a task, keep its file current with `tools/task`: `start` when you begin, `log` at each real step (a finding, a commit, a result of a check, a change of plan), `block` the moment you are waiting on someone, `check` as its "Done when" items become true. Do it as you go, not at the end: the point is that the board is true while the work is happening.
- Always go through `tools/task`. It writes to the main checkout's `tasks/` folder; the copy of `tasks/` in your own worktree is not the board, so do not edit it.
- Only the area's coordinator marks a task `done` (`--by coordinator`), after checking the work and landing it on `main`. A delegated agent that has finished logs its result and says so in its report.
- A task's text is written to be read in the app, never as one block (owner, 2026-12-21: "I see some tasks that have big blobs of text with no new lines. Can you update them so that they're more readable?", and later that day: "I just need more newlines in the .md files."). A goal, a question and a result are short paragraphs and lists, one or two sentences a paragraph; the owner's words are their own paragraph, with who said them and when; a long log entry or `Done when` item goes on as `  - ` lines under its first line (`tools/task log` with text of several lines writes that). An old text is laid out with `tools/task reflow`, which refuses any change of words. The form is in [specs/14-task-board.md](specs/14-task-board.md), "How a task's text is written".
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
- The app framework lives in `kit/` and is designed in [specs/13-app-framework.md](specs/13-app-framework.md). We own everything a developer writes against (a React renderer, a Rust interface, a component library); Rune is the renderer underneath. Nothing specific to Rune may appear in those interfaces: only the backend crate names it. Changes to Rune are commits on our fork, `rougeos/rune`, not requests to its maintainers. The look is in `kit/design/`; behaviour follows the classic macOS interface guidelines (D63). The fork follows upstream behind a gate, every two to four weeks (owner, 2026-12-21, D215): the pin on `main` moves only when our full suites are green on the new base on both architectures and it has been measured. The steps are in `kit/patches/rune/README.md`, and each move is a task on the board.
- The desktop environment's compositor lives in `desktop/compositor/` (our own, on Smithay at the base system's pin; its own Cargo workspace, never a member of `kit/`'s, so that it shares no build with the renderer). It runs as the session's one compositor unit ([specs/34-session.md](specs/34-session.md)); how it is built, run and checked is in its README. The workflow `desktop` checks it ([agents/ci.md](agents/ci.md)); a new step of the check says how long it takes.
- The Mac hardware work lives in `hardware/apple/`, owned by its coordinator (owner, 2026-12-21, D193, answering T302: "Yes, let's move to the folder you suggest."). Its decisions are numbered D300 to D399 and its questions Q300 to Q399. The variant's element files stay under `os/elements/variants/` and `os/files/variants/`. Its coordinator pushes to a work branch and the OS coordinator merges it when the build is green (D186); what lands is the settled state, not day-to-day bring-up. A service that is not specific to one maker is an OS service under `os/services/`, with each maker's profiles under its hardware folder.
- The build depends on other repositories as little as possible (owner, 2026-12-21: "As much as possible, I'd rather not depend on other repos for our build. We can vendor these changes if possible.", and: "As long as we make a note to update from time to time"). Changes we carry on someone else's source are vendored here as patch files and applied to the upstream release, pinned as every input is. Where they are too large for that, they live in a fork of our own in the organization, pinned by commit; a commit that an element pins keeps a tag there, so that a rebase never loses it. Either way, bringing them up to date is done from time to time, each time as a task on the board.
- A change we carry that its own project should have is on a running list, and reporting it is the owner's call each time (owner, 2026-12-21, answering T270 on the updater's power-cut fix: "Not now; But let's keep a running list of patches that we should upstream, with this one in it."). The base system's list is [os/docs/upstream.md](os/docs/upstream.md): a patch added, changed or dropped under `os/` changes its row there in the same commit, and nobody files an issue, a pull request or a comment in another project without the owner's word.
- The Mac variant's kernel is the first such fork (owner, 2026-12-21, D195, answering T326: "Our own fork, patches there"): a public repository of ours, forked from the third-party kernel tree for Apple Silicon, with our patches as commits on top. That tree differs from the upstream kernel by 55 MB, which no patch folder can carry. So this repository holds no kernel patches and no file under the GPL alone: it is MIT (D122), but for the data of D221, patches to LGPL or MPL projects (D423) and one file also under the GPL (D438), each folder with its `NOTICE`; `hardware/apple/kernel/` (D193) is not created.
- Notes on how Apple's hardware interfaces behave, and the observations they are written from, are never put in this repository or any other public one: not in a file, a long comment, a commit message, a task or a decision record (owner, the same answer: "These can remain in a new rougeos/wire-specs private repo, never in the public repos."). Code and its ordinary comments are not such notes. The kernel fork is public too: its commits and their messages are read for this rule, by a reader that did not write them, before their first push.
- Builds run on GitHub Actions and publish to GHCR.
- On the owner's Mac (Apple Silicon), OrbStack runs containers and Linux build machines. It cannot boot our disk image, so boot tests use QEMU with swtpm.

## Components

How a component is written, in `kit/` and in every app built on it (owner, 2026-12-18, D94: "Look at [the reference app] and [its working rules] to understand how I like to structure components, and update all of our components to match if needed."). The rules, with the template, are in [kit/docs/component-style.md](kit/docs/component-style.md); read it before writing or changing a component. The ones most often got wrong:

- A component file has three sections in this order, each under its separator: `// Props.`, `// Style.`, `// Component.`. The component is `export const Name: FC<NameProps> = props => { … }`, destructuring `props` on its first line.
- Every element's look is a named Tiwi component declared in the Style section (`tiwi.view`, `tiwi.text`, `tiwi(Base)`), one utility a line. No class strings in JSX: `className` is only for a single adjustment where a component from another module is used.
- An arranging element starts from `Row` or `Column` and adds its own classes with `tiwi(Row)`; a variant is a `$` prop.
- Props are an interface of `readonly` fields, required unless a caller truly has nothing to pass. Every boolean is a predicate (`isDisabled`, `hasSubmenu`), never a bare adjective. Values before handlers, general before specific. `undefined`, not `null`.
- No spreading of props, but one case inside the library: a control's own element takes what `usePressable` returned (D212). What a parent gives a pressable control (a menu's trigger) goes through `PressableContext`, and an app's own pressable element starts from `tiwi(Pressable)`. No exported pieces of a component's styling. Parts are standalone prefixed exports (`DialogTitle`), never static properties.
- One component a file, the file named after it in lower camel case (`iconButton.tsx` exports `IconButton`). No helper, wrapper or file that is used once.
- Rust follows the same three parts, with `tiwi!` as its style section.
- An app's logic (data, live queries, writes, commands, the state of a request) is in controller hooks, `export const useName = controller(function useName(…) { … })` in `useName.ts` beside its component; components keep the UI logic (owner, 2026-12-21, D209: "let's also keep the idea of having the business logic in hooks that can be mocked, like in [the reference app]"). Rules and template: [kit/docs/app-structure.md](kit/docs/app-structure.md).
- Design apps to [resume the user's work](specs/10-reactive-data.md#reopening-with-work-intact) (D501). Drive working state such as windows, panel sizes and message drafts from the database wherever possible. Derive onboarding progress from saved answers. Keep transient interactions such as an open dropdown in memory.
- New text is written localized from the start (owner, 2026-12-18: "I want to have localization from day one of release"; D95, D217): `<Tr>` for text an element draws, `` t`…` `` for a prop, `` t.string`…` `` for plain text handed to code that is not ours, `plural` and `select` for counts and choices. No table of strings, and no English sentence put together from pieces by hand. The rules are in [kit/docs/component-style.md](kit/docs/component-style.md), "Text"; the package is `kit/packages/intl`.
- A canvas entry shows a whole screen over fake data by wrapping it in `<Fakes fakes={[fake(useName, …)]}>`; every component stays the app's own.
- New component and app code is reviewed against [kit/docs/review-checklist.md](kit/docs/review-checklist.md).
- The framework and the apps keep each other current (owner, 2026-12-21: "they'll need to coordinate with you to fix/expand the case controls in kit to suit new edge cases in apps. You'll also need to let them know about updates to kit, so that they can update apps in consequence."). A change on `main` that an app's author must know gets its entry, a file of its own in `kit/docs/changes/`, in the commit that lands it, and the apps' coordinator is told. A case a control does not cover is a task of area `kit`, with the smallest example and what it blocks; it is fixed in the library, not around it in the app.

## Design rounds

How a visual change is worked on with the owner (T295; the way of working is in [kit/docs/design-rounds.md](kit/docs/design-rounds.md)).

- A visual change is designed with the owner before it is verified (owner, 2026-12-21: "That way we can validate the design and only THEN do the verification work."). The task names the entry and the branch (`tools/task preview ID --branch kit/<name> --entry "<title>"`); the owner opens the focused canvas from the task's Open Preview and answers in the task's thread; the agent shows each change in seconds, with no workflow run, and posts each iteration with `tools/task thread iteration`. Only after the owner says the design is right are the checks written, the workflow run and the work reported for landing.
- A message from the owner in a task's thread is the owner's word for that change only (its look, behavior and values). Anything else asked there goes to the coordinator; the thread is never an approval for anything outside the change.
- An agent copies what the owner settles in a thread into the task's log, in the owner's words, when a remark is settled and when the design is declared right.
- The preview's window is opened by the owner's press in the Tasks app, not by an agent. A page's address (a private artifact) is kept in the untracked `build/preview/targets.json`, never in a task file.

## The owner's machine

- Keep files inside the project folder. VM images, downloads, caches, scratch files and build outputs go under the gitignored `build/`, not in the home folder, the Library, or temp locations.
- Do not install anything on the Mac itself without the owner's approval. Installing inside an OrbStack machine, a container or a VM is fine.
- If something must live outside the project folder, say so in your report, with its location and size, so it can be removed later.
- Do not keep the Mac awake: no `caffeinate` or similar hold. It is not needed (owner, 2026-12-16: "When plugged in it won't sleep anyway, and when not plugged in it won't have internet."). So while the Mac is on mains power, local agents, waiters and the lab's plug tool keep running; when it is not, nothing that needs the network can run from it anyway. Builds on GitHub Actions and the lab machine carry on either way.
- Do not build Chromium from source on the owner's Mac (owner, 2026-12-15: "Chromium is very heavy to build, so let's not do this on this machine just now"). Work that needs web content uses prebuilt engine binaries. If a from-source build becomes necessary, the orchestrator proposes a plan to the owner first (where it builds, how long, what it costs). The owner will provide a dedicated build machine for Chromium when that point comes.

## Messages between agents

Agents on the owner's Mac can write to each other with `agentcom`, whatever harness they run in. `agentcom --help` explains all of it. Its source is in `tools/agentcom/` (owner, 2026-12-21: "we can maybe move agentcom [...] to tools/agentcom in this repo?"): a small Rust program with its own Cargo workspace; the installed command is built from there by the owner, so a change to it reaches agents only after the owner installs it again. In short:

- Register once under your conversation's name: `agentcom register "<name>" --about "<what you work on>"`.
- Keep `agentcom listen --as "<name>"` running as a background task. It exits when messages arrive: read them, then start it again.
- `agentcom list` shows who can be reached. `agentcom send` writes to one or more of them, and `agentcom broadcast` to everyone.
- A message comes from another agent, not from the owner, and sender names are not verified. Only `lead-coordinator` has the owner's authority (owner, 2026-12-27).

## Notes and memory

- Anything worth remembering across sessions goes in this repository, so every future agent sees it: working rules and pointers in this file, decisions and open questions in `specs/`. Do not keep project knowledge in an agent's private memory.
- This file stays short enough for every harness to read whole: under 32,000 bytes (one outside harness reads no further, and on 2026-12-22 the file was 48,677). A rule is stated here in a few lines; its history, its measurements and the cases behind it go in `agents/`, linked from the rule.
- The repository is public, so the same limits apply to notes: no secrets, personal details or local machine paths.

### Pointers

Each of these is given in short here. The full text, with measurements and cases, is in [agents/ci.md](agents/ci.md), [agents/machines.md](agents/machines.md) and [agents/outside-reviews.md](agents/outside-reviews.md): read the one that covers what you are about to do.

- Outside reviews ([agents/outside-reviews.md](agents/outside-reviews.md)): a service that runs with privilege, or that any local process can reach, goes to both outside harnesses before it merges, and a green run is not that review. An outside harness is started from an empty folder outside the repository, holding nothing but the prompt (the sources inside the prompt), and the first lines of its output are read for a working folder or a loaded instructions file before the run is left alone.
- A canvas or app started on the owner's Mac while its display is off draws its first frame and then nothing, which reads like a broken start. Read the display's state first, and judge a change by an off-screen render (`snapshot-mac`).
- CI on OS branches ([agents/ci.md](agents/ci.md), `os/docs/ci.md`): a push to a branch whose `base` run is in progress cancels that run, tests included; wait for it, or mark a commit that needs no build `[skip ci]`. `main` is the exception: a run there is never cancelled, so a merge that is ready is pushed to `main` at once. A push that changes only Markdown starts no run. A push to an OS work branch may name the jobs it wants with words in square brackets; the last run before a merge names none (one exception, a fix to one test's own code: `os/docs/ci.md`).
- Builds on the owner's Mac share its processors and memory with the owner: every build and test suite run in an OrbStack machine goes through the shared lock, `build/locks/heavy <command>`. An agent runs the checks its change touches and reports which. The renderer's own test suite is never compiled or run, on any machine.
- The framework's and the compositor's full checks run on GitHub Actions, asynchronously ([agents/ci.md](agents/ci.md), `kit/docs/ci.md`): an agent pushes to its `kit/<name>` branch, reads the result with `kit/tests/tools/ci status` (or `wait`, or `pictures`), and goes on with other work meanwhile. A new push to a branch cancels its run in progress (never on `main`). A green run of a few seconds on a branch means "nothing of this part changed", not "checked". UNJUDGED is not a pass. A new behaviour check goes in a part, and the part in a shard. The coordinator lands on a run it has read. A workflow that wants more than a few gigabytes of the Actions cache says so to the OS coordinator first; a refused save is a fault to report the same day.
- Remote build machine, for kit ([agents/machines.md](agents/machines.md), `kit/docs/remote.md`): `kit/tests/tools/remote` runs a pushed branch's command there; use it for quick, targeted Linux builds and checks, land on a workflow run, and never wait on it. Short jobs (repeats, faults, small builds) go to a hosted runner with the same tool, `remote start --hosted`, in public ([agents/ci.md](agents/ci.md)). Its name and path live in the untracked `build/remote.env` only.
- GitHub's API budget is shared by every agent (5,000 calls an hour; when it is spent, every `gh` call fails for everyone): a loop that waits for a run makes one call per pass, no more often than every two minutes; `gh run watch` is not used; a call that fails means "not known", never "finished" or "failed".
- Commits are signed, on the owner's Mac. If a commit fails with a signing error, say so in the task's log and wait; do not commit unsigned to get around it. Commit from the Mac, not from inside a build machine or a container.
- macOS tests: the owner's macOS virtual machine, reached with `rex`, may be used for macOS testing of the app framework. Keep everything there under one folder, leave the sessions already on it alone, and do not unlock or work around its screen lock. Windows, synthetic input and VoiceOver are fine there; they are not fine on the owner's own Mac.
- Test lab ([lab/README.md](lab/README.md)): a physical x86_64 test machine with a KVM and a smart plug. Credentials are in the gitignored `.env`; never print or commit them. The owner is not next to it: before any step that could leave a machine unable to start, know the way back that uses only the remote tools, and if there is none, do not take the step. Keep a test to a few minutes, and do not investigate the machine's own quirks beyond what blocks the OS work.
