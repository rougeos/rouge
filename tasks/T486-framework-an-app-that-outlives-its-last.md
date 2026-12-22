---
id: T486
title: Framework: an app that outlives its last window, and a launch that reaches the running app
status: in-progress
owner: coordinator
area: kit
created: 2026-12-22
updated: 2026-12-22T15:30Z
---

## Goal

The apps' coordinator, 2026-12-22, starting Files (T117, with T483 a watched folder cache, T484 a real window, T485 the first frame when no window is open): it needs a lifetime for the cache that survives the last window's close, and a safe path to launch an app or bring a running one back.

Behind it is the owner's requirement for Files (2026-12-16): "As much as possible we should aim for instant load time when opening a folder. [...] This should also be the case when no Files window are visible, so that opening a window is always INSTANT." And, the same day: "The 'nothing runs unseen' rule doesn't apply to our own system apps, especially the Files app, as its such a core part of the DE."

Today the framework has neither. Closing an app's last window ends its process, after its closing handlers (T432). Starting an app a second time starts a second process. Nothing lets a running app be asked to open a window.

This task is the design first, then the smallest build the Files work can stand on.

## Choice

The design for Files staying alive after its last window, and a launch reaching the running app, is written: kit/docs/proposals/app-lifetime.md on main.

In short: the whole Files process stays (about 36 MB plus its cache, about 18 MB more than a small helper would hold), a window comes back in 1 to 6 ms instead of a cold start (about 0.8 s on the image), and a launch reaches the running app over the session bus.

Six points are yours. My lean for each:

(1) Files starts at sign-in, windowless, so that even the first window is instant. (Or: on first use.)

(2) Only Files may stay running with no window and no indicator, for now; others are added by name when they need it. (Or: every app of ours in the image.)

(3) When memory runs short, a windowless system app is ended without asking, before any dialog: it holds no unsaved work and comes back on the next launch. (Or: listed in the dialog like any app.)

(4) A window that opens without the person having asked for it (no activation token) opens without the keyboard and asks for attention; it never takes the keyboard from where you are typing. Today every new window takes it. This also changes what other toolkits' apps do. (Or: as today.)

(5) Every app of ours is one process with several windows, and a second launch reaches the first, as on macOS. (Or: only the apps that run without a window.)

(6) Files has no Quit, like Finder; closing its windows is enough. (Or: Quit like any app.)

Is that the direction?

1. Yes to all six leans: build it
2. Yes, with changes (I'll say which)
3. Not yet: I have questions on the design

Lean: 1

## Answer

- 2026-12-22T14:20Z option 1: Yes to all six leans: build it; I think the one difference with macOS is that we might exit apps on last window close.
- 2026-12-22T14:20Z option 1: Yes to all six leans: build it; I think the one difference with macOS is that we might exit the app on last window close, unless there's a status icon.

## Done when

- [x] A design in kit/docs/proposals/: how an app says it stays running with no window (and who may: D85's rule that nothing runs unseen, with the owner's exception for our system apps); how a second launch reaches the running process and what it carries (open a window, open these files); who starts it (the session at login, on demand, both) and who stops it; how it is brought to the front without an app being able to steal focus; what it costs in memory while idle, measured on the image's numbers we have; what a Flatpak app would need; what happens when it crashes or hangs. Options with a recommendation, and the questions that are the owner's.
- [x] What it asks of the compositor, the session and the base system, said to their coordinators as tasks.
- [ ] The smallest build, agreed with the apps' coordinator: an app of ours that keeps its process and its state after its last window closes, and a second launch that opens a window in it, with behaviour checks; measured: the time from the launch to the first frame, warm against cold.
- [ ] kit/docs/changes.md and kit/docs/app-structure.md say how an app uses it; read by the coordinator on a run; on main.

## Log

- 2026-12-22T13:22Z started
- 2026-12-22T13:28Z Read the renderer at the pinned commit: it already has what a kept app needs.
  - App::keep_running (closing the window keeps the process and loop), windowless, release_gpu_when_closed (the GPU device and renderer released on close).
  - AppHandle::open, show, hide, activate(token): reopen a window later, with an activation token.
  - single_instance(id): a Unix socket in the runtime folder plus org.freedesktop.Application on the session bus; on_reopen, on_open_files, on_open_url.
  - open_shared_window: a second native window sharing the app's state.
  - Kit uses none of these for app windows today (only windowless for shell pieces).
  - Apps coordinator's order for Files: (a) kept process and cache, reopened by a launch; (c) open a given folder; (b) several windows; (d) started at login. New Window may launch another process at first.
  - Measuring on the remote machine (run 20261222-132831-0e20): idle memory open, closed-and-kept and closed-with-GPU-released; reopen to first frame against a cold start; a helper Node process with a cache as the floor.
- 2026-12-22T13:30Z Waiting for a slot on the remote machine (two runs ahead of mine at 13:35Z); writing the design meanwhile.
- 2026-12-22T13:36Z Measured (run 20261222-132831-0e20, the demo at 800x600, CPU painter / shipped, both drawing on the CPU in the container):
  - Open and idle: 88 / 92 MB private dirty.
  - Last window closed, process kept: 87 / 91 MB private dirty; hiding the window frees 1 to 3 MB. Releasing the GPU on close: no difference on this path.
  - Reopen in the kept process, request to first frame drawn: 1.3 to 5.9 ms.
  - Cold start, spawn to the first-frame event: median 53 / 70 ms (warm disk cache).
  - A Node helper holding 10,000 cached entries and 100 watches: 77 MB PSS, 35 MB private dirty.
  - Direction sent to the kit coordinator: keep the whole process, release what can be released on close; launches through the freedesktop D-Bus application interface, started on demand by the session; focus by activation tokens.
- 2026-12-22T13:40Z Second run (20261222-133655-5409, the demo, CPU painter):
  - Cold start in the container, spawn to the first frame with content: median 63 ms (58 to 74); the first frame the renderer draws, before the app's tree, at 32 ms.
  - Kept with no window: 88 MB private dirty, of it 78 MB anonymous mappings, which are the C library's per-thread arenas. malloc_trim gives back nothing.
  - The same with MALLOC_ARENA_MAX=2: 36.6 MB open, 35.5 MB closed: as small as a bare Node helper holding 10,000 cached entries (35 MB). Reopen 1.7 to 3.6 ms.
  - The probe's two commits are reverted on the branch (06d7c0b5); its raw results stay in the worktree's build folder.
- 2026-12-22T13:43Z The design is on the branch: kit/docs/proposals/app-lifetime.md at 80d08393, indexed in kit/docs/README.md.
  - Recommends: kit.runsWithoutWindow in the declaration; the whole process kept with the window's drawing parts released and two allocator arenas; one window reopened for the smallest build, several windows the next brick.
  - Launches over the freedesktop application interface, served by the renderer, started on demand through a D-Bus service file and a user unit; onLaunch in @rouge-kit/react; sandboxed callers refused; restore-by-key reserved for T426.
  - Focus by xdg-activation tokens minted by the compositor; a window without one opens without the keyboard and asks for attention.
  - Tasks proposed for the compositor (2) and the OS (session 4, base system 3); six questions for the owner.
  - Correction to the first figures: without a cache, the kept process is 35.5 MB private with two arenas against 17.0 MB for Node alone (88 MB without them).
- 2026-12-22T13:43Z checked: A design in kit/docs/proposals/: how an app says it stays running with no window (and who may: D85's rule that nothing runs unseen, with the owner's exception for our system apps); how a second launch reaches the running process and what it carries (open a window, open these files); who starts it (the session at login, on demand, both) and who stops it; how it is brought to the front without an app being able to steal focus; what it costs in memory while idle, measured on the image's numbers we have; what a Flatpak app would need; what happens when it crashes or hangs. Options with a recommendation, and the questions that are the owner's.
- 2026-12-22T13:46Z checked: A design in kit/docs/proposals/: how an app says it stays running with no window (and who may: D85's rule that nothing runs unseen, with the owner's exception for our system apps); how a second launch reaches the running process and what it carries (open a window, open these files); who starts it (the session at login, on demand, both) and who stops it; how it is brought to the front without an app being able to steal focus; what it costs in memory while idle, measured on the image's numbers we have; what a Flatpak app would need; what happens when it crashes or hangs. Options with a recommendation, and the questions that are the owner's.
- 2026-12-22T13:46Z The design is on main (1b3768af): kit/docs/proposals/app-lifetime.md, read by the coordinator (its summary, who may stay alive, what the measurements point to, several windows, who can call a resident app, focus, and the owner's questions).
  - The agent corrected its first figures: like for like, a kept process with no window and no cache holds 35.5 MB private when started with two allocator arenas (88 MB without), against 17.0 MB for a bare helper; a cache of 10,000 entries adds about 18 MB to either. So keeping the whole process costs about 18 MB, not 55. Reopening a window: 1.3 to 5.9 ms. All measured in a container on the remote machine, drawing on the CPU; nothing on a GPU or on the image yet.
  - Its six questions go to the owner in one question, each with the coordinator's lean.
- 2026-12-22T13:46Z asked: The design for Files staying alive after its last window, and a launch reaching the running app, is written: kit/docs/proposals/app-lifetime.md on main. In short: the whole Files process stays (about 36 MB plus its cache, about 18 MB more than a small helper would hold), a window comes back in 1 to 6 ms instead of a cold start (about 0.8 s on the image), and a launch reaches the running app over the session bus. Six points are yours. My lean for each: (1) Files starts at sign-in, windowless, so that even the first window is instant. (Or: on first use.) (2) Only Files may stay running with no window and no indicator, for now; others are added by name when they need it. (Or: every app of ours in the image.) (3) When memory runs short, a windowless system app is ended without asking, before any dialog: it holds no unsaved work and comes back on the next launch. (Or: listed in the dialog like any app.) (4) A window that opens without the person having asked for it (no activation token) opens without the keyboard and asks for attention; it never takes the keyboard from where you are typing. Today every new window takes it. This also changes what other toolkits' apps do. (Or: as today.) (5) Every app of ours is one process with several windows, and a second launch reaches the first, as on macOS. (Or: only the apps that run without a window.) (6) Files has no Quit, like Finder; closing its windows is enough. (Or: Quit like any app.) Is that the direction? (1: Yes to all six leans: build it; 2: Yes, with changes (I'll say which); 3: Not yet: I have questions on the design)
- 2026-12-22T13:51Z The base system's coordinator ran the four image checks (T512) on its test machine: all four yes. Its two findings go into the design's section 4, by the agent: an app's name on the session bus can be taken by another program of the same person before the app starts, and a sandboxed caller's identity is its proxy's, inside the app's scope.
- 2026-12-22T13:52Z Proposal updated with T512's checks on the image and two findings of the base system's coordinator (a bus name taken first by another program; a sandboxed caller seen as its proxy), at a0122701. Waiting for the owner's answer before any build.
- 2026-12-22T14:20Z answered: option 1 (Yes to all six leans: build it); I think the one difference with macOS is that we might exit apps on last window close.
- 2026-12-22T14:20Z The owner answered: yes to all six leans, build it, with the remark that apps may exit on their last window's close, unlike macOS. Read as: only apps that declare running without a window stay; with Q5, every app of ours becomes single-instance. Asked the kit coordinator for the go to build step 1.
- 2026-12-22T14:20Z answered: option 1 (Yes to all six leans: build it); I think the one difference with macOS is that we might exit the app on last window close, unless there's a status icon.
- 2026-12-22T14:21Z The owner's answer was amended: apps exit on their last window's close unless there is a status icon. Matches D173 and section 1 of the design (system apps on the list, Files, exempt per Q2). Waiting for the coordinator's go.
- 2026-12-22T14:22Z checked: What it asks of the compositor, the session and the base system, said to their coordinators as tasks.
- 2026-12-22T14:22Z The owner answered, 2026-12-22T14:20Z, as read by the coordinator in this file: "option 1: Yes to all six leans: build it; I think the one difference with macOS is that we might exit the app on last window close, unless there's a status icon." (first given without its last clause, completed in the same minute).
  - Recorded as D225, on main (2413e5ff) with the framework spec's paragraph, the design's status and the plan's line. The remark is D173's answer 5 restated: an app ends with its last window unless it shows a status icon; Files stays without one by point 2's exception.
  - Asked of others as tasks: T518 (session: the unit's name, Files at sign-in, the memory guard's order) and T519 (image: the launch files per app, the system apps' list, the image test), both area os; T511 (activation tokens, compositor) was already queued.
  - The agent has the go for step 1 (the kept process). Its reading that every app of ours with an id owns its bus name at step 2 (point 5: every app single-instance) is accepted; that widens what any local process can call, so step 2 goes to both outside readers before it merges.
- 2026-12-22T14:23Z The kit coordinator gave the go for step 1 (a kept process); main merged into the branch. Step 2 waits for its reading of step 1.
- 2026-12-22T14:36Z Step 1 started on kit/t486-app-lifetime (d9d285e7, a first cut, [skip ci]):
  - kit.runsWithoutWindow in the declaration; the launcher starts itself once again with MALLOC_ARENA_MAX=2 (execve, the same process), and refuses --windowless without the field and the interface thread with it.
  - The backend: keep_running and release_gpu_when_closed; the person's close sends windowclosed, never closing; a window request opens and closes it behind the batches before it.
  - @rouge-kit/react: <Window onClose>, one at a time, and isWindowlessStart().
  - A part lifetime (shard 2), on sway and under our compositor.
  - Proving it on the remote machine (run 20261222-143643-10ba): the lifetime and closing parts, the typecheck, the protocol tests.
- 2026-12-22T14:43Z Step 1 proven on the remote machine, then pushed once for its workflow run: b3b1039e, [x86_64].
  - Remote runs 20261222-143643-10ba and 20261222-143945-ffcc: the lifetime part passes on sway and under our compositor (9 s), closing passes as it is (sway and ours), the typecheck, the protocol tests and the declaration tests pass.
  - Measured (tests/bench/lifetime.py, arm64, CPU painter, a window of 40 rows, ten rounds): reopen with its content remounted 6.8 ms median (6.2 to 10.7); cold start 37.0 ms not declaring, 51.1 ms declaring (the launcher's new start for the allocator's pools costs about 14 ms); a windowless start opened at once 61.0 ms.
  - Private memory 34.2 MB open, 32.9 MB kept. The check's bound is 48 MB (kit/docs/ci.md says why).
  - Found on the way: every app, not only kept ones, would hold about 50 MB less private memory with two allocator pools. Not changed here: it is for the coordinator to place.
- 2026-12-22T14:45Z Step 1 (the kept process) read by the coordinator at b3b1039e: the backend's close hook and the window request, the protocol's new event and request with their tests, the launcher (the field, the refusals, the one new start for the allocator), the React package's <Window> and its claim in the reconciler, the docs for an app's author and what the check judges (15 checks: kept with no window on sway and under our compositor, reopen under a time bound, memory under 48 MB, quit and ended with and without a window, a windowless start, the two refusals, an app without the field unchanged).
  - The agent's figures (remote machine, the workflow's container, arm64, CPU painter): a reopen 6.8 ms to the first frame with content against 37 ms cold (51 ms cold with the field: the one new start for the allocator costs about 14 ms, which a unit file that sets the variable saves); private memory 34.2 MB open, 32.9 MB kept.
  - Accepted in shape. Asked before it lands: no new start in dev mode; a line that only Linux is checked; a line on what a program the app starts inherits. Its run (x86_64 too) is queued behind the runner cap; the coordinator reads it.
  - Step 2 (the launch that reaches the running app) has its go, on a branch of its own so that no push cancels step 1's run. The agent's finding that every app would hold about 50 MB less with two allocator pools is T522.
- 2026-12-22T14:45Z The coordinator read step 1 at b3b1039e and accepted its shape; it lands after its run. Step 2 (a launch that reaches the running app) starts on a new branch, kit/t486-launch, from b3b1039e, with step 1's three small follow-ups first.
- 2026-12-22T14:48Z Step 2's direction, proposed by the agent and accepted by the coordinator: the backend serves the freedesktop application interface itself, on the renderer's own D-Bus crate, and does not use the renderer's single-instance path. The reason: the caller must be known before any of the app's code runs, and the renderer's path drops the sender; served by us, the caller check and the bounds are one file two outside readers can read whole, and no renderer patch is needed.
  - Its cost: about 300 lines of ours that repeat what the renderer does; nothing of it on macOS yet (an app is not single-instance there for now).
  - The coordinator's conditions: the D-Bus library named in one module only; the checks in a file that names none, with a test for each refusal; the name never taken from another owner; a second start checks who owns the name before it sends anything; the test-only second instance never owns the name; no change on the Mac. The two files go to both outside readers as soon as the caller checks pass.
- 2026-12-22T14:48Z Step 2's direction settled with the coordinator: our backend serves org.freedesktop.Application on rune-dbus, and the renderer's single_instance is not used, so no renderer patch.
  - One module holds everything of the bus; a second file holds the caller check and the bounds as plain functions, with unit tests for every refusal: that file and section 4 go to the outside readers.
  - The name with DO_NOT_QUEUE only. A second start checks the owner before it sends anything.
  - --new-instance for tests and development only, never for a kept app outside a dev start or the harness.
  - Linux only; the activation token is kept and dropped until the compositor has the protocol (T511).
- 2026-12-22T14:59Z Step 2, first cut on kit/t486-launch (87d48593, [skip ci]):
  - kit-core launch.rs: the caller rules and the bounds as plain functions, with a unit test for each refusal.
  - backend bus.rs: the only file that uses the bus library (name, interface, credentials through ProcessFD, forwarding with the owner's check).
  - launches.rs, onLaunch on the React side, kit-react start --open and --new-instance, kit.actions.
  - A remote run compiles it and runs kit-core's tests.
- 2026-12-22T15:08Z Step 2's caller checks pass on the remote machine (run 20261222-150519-9d29, sway, arm64 container; at df2ac5a2):
  - launches: 19 checks in 13 s, among them every refusal by its error name (TooMany, TooLong, NotAFile, UnknownAction, BadInput, TooFast at the 11th call) with none reaching the app.
  - A second start forwards in 23 ms and ends 0; two starts at once give one process; a start during a quit gives a new owner; --new-instance owns nothing, and is refused for a kept app.
  - Warm: Activate on a windowless kept app to its first frame 10.7 ms (gdbus's own start included); cold start of the same app 57 ms.
  - lifetime and closing unchanged and passing; kit-core's launch tests 9 of 9.
- 2026-12-22T15:15Z Step 2's caller checks and bus module went to both outside readers at 15:10Z, from an empty folder outside the repository, the project's names replaced, the prompt scanned.
  - The first reader declined the security reading (not worked around) and gave a correctness reading of 15 findings. The ones that matter most: on the image, a first start from a terminal owns the app's name outside the app's unit, so a second start refuses it; a launch can be delivered twice when the owner ends between acting and answering; letting go of the name at closing is signalled but not waited for; a start with no launch of its own forwards an activation; the path of an open is folded by text, which names another file when a link is on the way.
  - The coordinator's own reading added: a malformed escape accepted, refusals that can fill the app's log, arguments decoded before their bounds apply.
  - The agent works them check first. The second reader's answer, the security reading, is still running.
- 2026-12-22T15:17Z Working the first outside reading (15 findings) and the coordinator's four (A to D).
  - Way of working: the checks first, run on the remote machine and seen to fail at a commit with the old behaviour, then the fixes.
  - Where no check can fail for a finding (a crash between a launch's delivery and its reply; the image's unit in a container without one), the log says so.
- 2026-12-22T15:17Z The second outside reader gave the security reading: nine security findings and fifteen of correctness, nearly all real, read whole by the coordinator. The ones that matter most:
  - A second start would hand its paths and token to a sandboxed app that took the name first, when the image ships no unit for the app; and with a unit, the owner's group was matched by its last two parts only.
  - A sandboxed caller is told by its control group alone, which Flatpak does not guarantee (the scope's creation may fail, and older versions name it otherwise).
  - A refused caller is neither limited nor quieted: it can fill the app's log and hold the serving thread.
  - A call's arguments are decoded whole before any bound; a failed credentials connection leaves an app that owns its name and refuses every launch for good; a call that arrives with the name can sit unread.
  - The coordinator's rulings are given to the agent: all taken, check first; paths are no longer folded; a terminal start on the image goes through the app's unit; the design's text stops claiming what the checks cannot enforce against a program of the same person outside a sandbox.
  - Asked of the OS coordinator: which bus and kernel the image runs (the caller's process descriptor needs dbus-broker 34 or dbus-daemon 1.16 on a kernel 6.5 or later), and whether a store remote may install an app under one of our system apps' ids.
- 2026-12-22T15:30Z Run 152101-6711, at 81b13118, the readings' checks against the old behaviour: they fail, as they should.
  - kit-core: 14 of the 19 launch tests fail (the new ones, plus those that expected paths as given).
  - launches: calls, refused.bad-escape, refused.encoded-slash, refused.raw-space, refused.none-reached, kept.windowless-second and kept.second fail.
  - ending and quitting failed too, but because ending's check was in the wrong place: it started its app while the first still held the name. It now runs after quitting, once the name is free.
  - Commit fad6a775 [skip ci]: the fixes in launch.rs, bus.rs and the launcher. Run 153007-0bb5 started on them.
