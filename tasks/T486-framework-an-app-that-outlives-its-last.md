---
id: T486
title: Framework: an app that outlives its last window, and a launch that reaches the running app
status: done
owner: coordinator
area: kit
created: 2026-12-22
updated: 2026-12-22T18:49Z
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
- [x] The smallest build, agreed with the apps' coordinator: an app of ours that keeps its process and its state after its last window closes, and a second launch that opens a window in it, with behaviour checks; measured: the time from the launch to the first frame, warm against cold.
- [x] kit/docs/changes.md and kit/docs/app-structure.md say how an app uses it; read by the coordinator on a run; on main.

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
- 2026-12-22T15:35Z Run 153007-0bb5 at fad6a775, the fixes: everything passes.
  - kit-core: launch tests 19 of 19, protocol tests 10 of 10.
  - The launcher's tests: 22 of 22, the two new unit-name ones included (run 153145-fd5f).
  - The addon builds with no warning of ours (two older ones, in scroll_record.rs and drags.rs); tsc passes.
  - launches: 22 of 22 in 8 s; lifetime: all pass; closing: all pass (sway, and ours where it has a compositor).
- 2026-12-22T15:35Z First reading (review-a), each finding's fate:
  - 1, the terminal start on the image: taken, through the unit (StartUnit, then forward). Checked by kit-core's a_start_on_the_image_from_outside_the_unit_goes_through_the_unit; the image's side by T519, since the container has no user manager.
  - 2, a claim that cannot serve: taken (no second connection, no ProcessFD, no wakeup or no thread means no name). Not testable from outside; the ProcessFD case is C5.
  - 3, a launch sent twice: taken, after_call (a_call_is_sent_again_only_when_it_is_known_not_to_have_reached_the_app). A crash between deliver and the answer cannot be injected in the part.
  - 4, closing's order: taken (Ending from closing's start, checked again before deliver; release waits at most 50 ms; an owner gone between two questions retries). launches.ending and launches.quitting.
  - 5, readiness: taken as documentation (Type=exec, why, and that nothing waits on the unit), in section 4 and in service-files.
  - 6, paths folded by text: taken, paths as given (an_open_takes_local_file_uris_within_bounds, launches.calls).
  - 7, the two entry points' bounds: taken, MAX_PATH_BYTES on the decoded path (a_starts_own_open_has_the_same_bounds).
  - 8, escapes: taken, two hex digits exactly (launches.refused.bad-escape, kit-core).
  - 9, a start without a launch: taken, no call (launches.kept.windowless-second).
  - 10, unit names: taken, refused over 255 (declaration and service-files tests).
  - 11, forwarding errors: taken, with 3.
  - 12, an empty open: taken, Activate both ways.
  - 13, action lists: taken (an_action_is_exported_with_its_input).
  - 14, the URI dialect: taken as documentation, plus raw characters a URI must escape refused (launches.refused.raw-space).
  - 15, token bounds: taken, one rule both ways (a_token_is_visible_ascii_of_at_most_4096_bytes_both_ways).
  - A, B, C, D: taken. A is 8. B: Said, one line a second for each reason with the count (a_refusal_is_written_once_a_second_for_each_reason). C: the header now names bus.rs. D: the crate allows a body's size (Decoder::remaining), so a call is refused by size before decoding; reading has no lower bound without a fork patch, which is written in section 4, item 5.
- 2026-12-22T15:35Z Second reading (review-b), each finding's fate:
  - S1: taken, a sandboxed owner always refused; with the unit, its exact group (a_second_start_hands_its_launch_only_to_the_apps_own_process).
  - S2: taken, /.flatpak-info through the verified process, and flatpak- parts too (a_sandbox_is_told_by_its_flatpak_info_and_by_any_part_of_its_group). An unreadable root is UnknownCaller. The sub-sandbox cannot be made in the container: written as section 8, base system, item 4, with the commands, for T519.
  - S3: taken, Verdicts and Said (a_refused_caller_is_remembered_by_its_unique_name).
  - S4: taken, the body's size before decoding, the platform data last and bounded to 16 KiB. No size cap on reading in the crate: said in section 4, item 5, and no patch.
  - S5: taken, no second connection means no name; it is made again at most once a second when it fails. Not testable from outside.
  - S6: taken, printable (text_from_outside_is_written_on_one_line).
  - S7: taken (a_group_is_read_as_written).
  - S8: taken (the_rate_has_a_bound_for_all_callers_and_for_its_table).
  - S9: taken, with 15; keep_token only with a token.
  - C1: pumped once before the first poll. The crate dispatches calls that arrive during request_name, so no hang; launches.activated starts the app by a call that comes with the name. Calls sent to the name are taken from then on; until the name is owned, a call sent to the start's unique name gets Ending.
  - C2, C3, C4: taken (launches.refused.bad-escape and encoded-slash; the own open's bounds).
  - C5: taken, one loud line at start naming what is missing, and no name. Not testable in the container (its bus gives ProcessFD).
  - C6: taken, the gate above. Not testable from outside: the window is a forwarding start's few milliseconds.
  - C7, C8, C9: taken, with first reading 4, 3 and 9.
  - C10: taken, with 10.
  - C11, C12: taken, with 13 and 2.
  - C13: taken, saturating times (in the rate's test).
  - C14, C15: documented, in section 4.
- 2026-12-22T15:38Z Sent the kit coordinator the list and the counts: 15 new checks (10 kit-core, 3 launches, 2 JS). Head 84aeb772, every push [skip ci]. The warm-against-cold bench, run 153515-a8a4, is queued.
- 2026-12-22T15:46Z The kit coordinator's reading of bus.rs and launch.rs at 84aeb772: one fault and three smaller points.
  - 1, a refusal remembered whatever its cause (our own connection failing too): taken. launch::Read and is_remembered decide it, and bus.rs carries the read's reason out. Check a_refusal_is_remembered_only_from_an_answer_about_the_caller, seen to fail at 2cd0ec8e (run 154449-8885), fixed in 2402e1de.
  - 2, an undumpable process (a program with file capabilities) is UnknownCaller: taken as documentation. Section 4's limits, item 6; T519's image test gets the shell's own launch and a capability check.
  - 3, flatpak- parts take the host's session helper and portal: taken as documentation, in is_sandboxed's comment and section 4. On purpose.
  - 4, serving left true when the thread cannot start: set false. Not testable from outside.
  - D227 (com.rougeos): the launch names move in the same commit. ENDING and every Refusal are com.rougeos.Launch.*; the examples in the proposal, app-structure's Launches section and service-files' tests use com.rougeos.Files. Test app ids and the rest of the tree are left for T533.
  - Run 154643-f634 started: the checks and the bench, at 2402e1de.
- 2026-12-22T15:50Z Run 154643-f634 at 2402e1de passed, and run c7d779b8's launcher tests:
  - kit-core: launch tests 20 of 20.
  - The launcher's tests: 22 of 22, once the last pattern was moved to com.rougeos (c7d779b8).
  - The addon builds, tsc passes; launches, lifetime and closing: all pass.
  - Bench tests/bench/launches.py, ten rounds each, sway and the CPU painter, in the remote container:
  - Activate on the bus to a windowless app, to its first frame: median 6.7 ms (5.2 to 12.3).
  - A second kit-react start that forwards: median 38.6 ms (37.1 to 55.7).
  - A cold start: median 53.3 ms (51.2 to 55.6).
  - In section 9 at 9b3e1c01.
- 2026-12-22T15:51Z Step 2, the coordinator's reading of the reworked bus and rules files, whole, at 84aeb772: one fault of the rework (a refusal for a caller that could not be read was remembered whatever its cause, so one failure of the app's own credentials connection would refuse that caller, most likely the shell, for as long as the app ran) and three smaller points. All four are worked at 9b3e1c01, with a test that failed before the fix; the launch interface's error names moved to com.rougeos (D227).
  - The two files at 9b3e1c01 went back to the second outside reader once, from an empty folder, every project name replaced; its findings follow.
  - Bench on the remote machine, CPU painter, ten rounds each, launch to first frame: an Activate on the bus to an app running with no window 6.7 ms median, a second start that hands the launch over 38.6 ms, a cold start 53.3 ms.
- 2026-12-22T16:00Z Step 2, the second outside reader's one re-read (the reading is in the main checkout's untracked build/t486/review-b2.md): five of the nine first faults hold as fixed; it found a way past the sandbox check through a process that has exited and not been reaped, a group name with a newline, the cost a refused caller can still impose, a refusal remembered after a failure that passes (the coordinator's own ruling, reversed), bodies decoded before a bound of their own, and ten correctness points.
  - The coordinator's rulings are sent: fourteen fixes taken, all small; the others stated as limits in the design's section 4. One claim of the reader about where Flatpak's proxy runs is not taken on its word and becomes a thing to observe in the image test (T519).
  - The next diff is read by the coordinator; nothing goes back to the outside reader.
- 2026-12-22T16:10Z Step 1's red run (lifetime.sway.kept, then inspect.idle timing out): the cause read from the code, not yet reproduced.
  - The wait is on the window the app has just closed on purpose. The renderer keeps its host, and idle needs a presented frame with nothing stale.
  - The app's unmount after the close makes the host stale. With the CPU painter there is no offscreen fallback (it needs a GPU), so it is a race with the window's teardown.
  - To reproduce at 2 and 4 CPUs (taskset) once the remote machine answers again: unreachable since about 16:10.
  - Step 2, second reading's re-read: the checks are pushed (14f752ff), and the fixes are written locally, waiting for the checks' run.
- 2026-12-22T16:11Z Step 1's run 51085737390 (b3b1039e) read by the coordinator: every job green but arm64 behaviour-2, one line: the lifetime check waited for idle on the window the app had just closed and timed out after 5 s; the checks after it did not run. The agent's reading from the code: on the CPU painter that wait succeeds only if the app's unmount reaches the window before its surface is torn down, a race a slower runner loses; the product is not at fault. The coordinator's ruling: reproduce and force it first; the fix is the check's (no idle wait on a closed window; memory steady instead, bound argued); no second run, step 1 lands on this run plus remote proof of the whole lifetime part five times at 2 and at 4 CPUs on the merged head.
- 2026-12-22T16:26Z Waiting on the remote build machine: it has not answered since about 16:20, after a short outage at 16:06-16:11.
  - Queued and kept, not resubmitted: step 2's proof of the re-read's fixes (161241-7d58 at 633c5617).
  - Next, one job at a time: step 1's reproduction at the old check, then the proof at 7ac2df6b. That head has the check's fix (d6a4875a) and main merged in; pushed [skip ci].
  - Meanwhile: the re-read's docs are written (section 4's limits 7 to 12, and the comments softened).
- 2026-12-22T16:33Z Second reading's re-read, worked at 633c5617. The checks were first seen to fail at 14f752ff (run 160241-8310); run 161241-7d58 passed:
  - kit-core launch tests 24 of 24; the launcher's tests 23 of 23; addon and tsc fine.
  - launches all pass, refused.zombie and none-reached included; lifetime and closing pass.
  - Fates, taken:
  - S2, the zombie: root opened first, any failure there Unreadable; root skipped when the group says Flatpak. launches.refused.zombie.
  - S7: one-line group files only (a_group_is_its_one_line_exactly).
  - Security 3: Questions, 100 a second for all callers (the_questions_about_callers_have_a_bound_for_all_of_them).
  - Security 4: only Known is remembered (a_refusal_is_remembered_only_from_an_answer_about_the_caller).
  - Security 5 and correctness 7: bounds per method, padding slack (each_method_has_its_body_bound_before_anything_is_decoded); the action found by its name first (an_action_is_found_by_its_name_before_its_input_is_read).
  - 3: route refuses an unreadable own group (a_start_on_the_image...); a launcher test that every unit sets Slice=app.slice. Passes since it was already true.
  - Small: printable's separators and direction controls (text_from_outside_is_written_on_one_line); the invalid id printed safely; MAX_CALLERS removed.
  - Taken, not testable from outside: 1 (one lock for the gate and deliver), 2's cheap half (Ending before reconnect and question), 5 (an unreadable owner gets a second GetNameOwner), 8c (the owner looked at before StartUnit), 9 (another user before the root).
  - 10: no change. rune-dbus's poll_until retries EINTR itself (src/poll.rs, line 241); said in a comment.
  - Documented (section 4 limits 7 to 12, and the comments softened): Security 2, the in-flight question in 2, 4, 6, 8a, 8b, and section 3's items. Item 2 says only Flatpak is detected. Where Flatpak's proxy runs goes to T519 to observe, not taken on the reader's word.
- 2026-12-22T16:36Z Step 2, after the second reader's re-read: the fixes (633c5617) passed their remote proof (run 161241-7d58: 24 of 24 launch tests, 23 of 23 of the launcher's, the launches part with the new zombie check, lifetime and closing), and the new checks were seen to fail before the fixes (14f752ff). The coordinator read the diff of both source files whole: the gate shared by release and delivery, with its lock order; a caller's root opened as a directory first; another user's caller answered before its root is read; one-line groups; the bound on questions; an unreadable caller not remembered; a start whose own group cannot be read refused at once. It is what was ruled. One limit to add to the proposal: a flood of refused calls from the same person uses up the questions' bound. Step 1 lands first.
- 2026-12-22T16:37Z The kit coordinator read 9b3e1c01..633c5617 whole: as ruled. Its two small points, in words at b16ff863 [skip ci]:
  - A flood of calls known to be refused uses up the 100 questions a second, as a limit in section 4 (item 7).
  - A question is counted even once closing has begun: said in caller()'s comment.
  - No code change in behaviour.
- 2026-12-22T16:46Z Merged main into kit/t486-launch (41b2b51a [skip ci]) for the remote tool's new line (T540).
  - Conflicts: kit/Cargo.toml, where main moved the renderer's pin to 0642cfaf (T469). rune-dbus now sits at the same revision, the one the bus code was read against; the lock already had it.
  - kit/docs/changes.md: both sides' entries kept.
  - The build at the new pin is not proven yet: it goes in step 2's next job, after step 1's.
  - Step 1's reproduction (163256-585e) was started by the older tool and waits outside the line. It is left as it is, not resubmitted.
- 2026-12-22T16:59Z Step 1's reproduction, run 163256-585e (the old check, remote container pinned with taskset):
  - 2 CPUs: 5 of 5 pass.
  - 4 CPUs: 3 of 5 fail with the run's exact line.
  - The unmount delayed 300 ms after the close: passes. This contradicts the race as first named (an unmount after the teardown); what fits is a narrow window during the teardown. Not proven: that would mean instrumenting the renderer.
  - The check's fix does not depend on it. The comment is corrected to what was seen (0f502306, not pushed until the proof ends).
  - Proof job 165933-677b submitted at 7ac2df6b.
  - Answer to the kit coordinator's question: kept private memory is 31.7 to 33.7 MB against 32.9 to 34.3 MB open in these rounds, so the close frees about 0.3 to 1.2 MB. The renderer keeps the closed window's host and its last tree, and the 48 MB bound measures them. Releasing them would be a task.
- 2026-12-22T16:59Z Step 1's red line is reproduced on the remote machine with the old check: 0 of 5 at 2 CPUs, 3 of 5 at 4 CPUs, and not with the unmount delayed 300 ms. So it depends on timing against the window's teardown; the check no longer asks idle of a window the app closed. The proof job of the fixed check is submitted. The coordinator asked for one measurement more, in step 2's job: whether a kept app in that state is at rest.
- 2026-12-22T17:03Z Step 2 merged main again (cf45733a, pushed [skip ci]); the changes list keeps both sides.
  - Step 2's next job is written: the build at the renderer's new pin (launch tests, the check of the backend, the addon, the type check, the launcher's tests, launches, lifetime and closing).
  - It also reads the kept app's CPU time 3 s after the close and 3 s after idle, with the frame counter, in six rounds of the old check at 4 CPUs (the coordinator's question, #2510).
  - It waits for step 1's proof job to end: one job at a time.
- 2026-12-22T17:20Z Step 1's proof passed: remote run 20261222-165933-677b at 7ac2df6b, 732 s.
  - The fixed lifetime part five times at 2 CPUs and five at 4: 15 PASS a round, no FAIL, no UNJUDGED. Kept memory 32.3 to 34.4 MB, against 32.8 to 34.9 MB with the window open.
  - With the unmount delayed 300 ms after the close: PASS.
  - Shard 2's other 16 parts once: 336 PASS, no FAIL; one UNJUDGED, image-fonts (the image's fonts are not on that machine).
  - The comment fix 0f502306 is pushed with [skip ci]; the branch's head is 0f502306.
  - Step 2's job is in: remote run 20261222-172035-5c45 at cf45733a (the new pin, and the CPU reading for #2510).
- 2026-12-22T17:22Z Step 1 merged main (0eccaddc, pushed [skip ci]; the changes list keeps both sides), at the coordinator's word, because main moved the renderer pin since the proof's base.
  - The landing proof is in with --proof: remote run 20261222-172202-984d at 0eccaddc. It runs the build, the type check, lifetime three times at 4 CPUs, and closing once.
- 2026-12-22T17:32Z Step 1's landing proof passed: remote run 20261222-172202-984d at 0eccaddc, 141 s.
  - cargo check of the backend and the node host: finished. Its two warnings are in code main already has; step 1's diff adds neither.
  - Addon built, type check passed.
  - lifetime three times at 4 CPUs: 14 PASS a round, no FAIL, no UNJUDGED. Kept memory 33.7 to 34.1 MB against 34.1 to 34.5 MB with the window open.
  - closing once: 14 PASS.
- 2026-12-22T17:34Z Step 1 landed on main as fc8d124a: an app declares that it runs without a window, and a kept app holds no window's memory. On: the workflow run 51085737390 (red only on the lifetime check, whose fault was the check's own), the reproduction (3 of 5 failures at 4 CPUs with the old check), the proof of the fixed check (5 rounds at 2 CPUs and 5 at 4, all pass), and the landing proof on the head merged with main after the renderer pin moved (172202-984d: cargo check, addon, type check, the lifetime part three times at 4 CPUs with 14 PASS each, the closing part 14 PASS). Kept memory 33.7 to 34.1 MB against 34.1 to 34.5 MB with the window open. Step 2 (a launch that reaches the running app) follows with one workflow run.
- 2026-12-22T17:43Z Step 2's job at the new renderer pin passed: remote run 20261222-172035-5c45 at cf45733a, 327 s, a cold build.
  - kit-core launch tests 24/24; cargo check of the backend and the node host finished (main's two warnings); addon built; type check passed.
  - launches, lifetime and closing: 48 PASS, no FAIL. Two UNJUDGED, lifetime.ours and closing.ours: the cold build had no compositor on that machine.
  - The launcher's tests did not print: my filter missed the reporter's summary. Not verified by this job.
  - The kept app at rest after the close, the old check at 4 CPUs, six rounds; one round's idle timed out:
  - CPU time under one tick (10 ms) in each 3 s, after the close and after the idle wait, in all six rounds, the timed-out one included.
  - The frame counter stayed at 4 across the 6 s in every round; the closed window still answers it.
  - Step 2 merged main (7cb77b93, pushed [skip ci]), with step 1's last head as the base, so that step 1's files are main's.
  - Its difference from main is step 2's work alone: the same 33 files and lines as before the merge.
- 2026-12-22T17:44Z Step 2's job at the new renderer pin passed (remote 172035-5c45, 327 s): the launch tests 24 of 24, the launches, lifetime and closing parts 48 PASS and 0 FAIL (two lines unjudged there for want of our compositor in that build; the workflow judges them). The kept app's CPU reading: at rest whether idle answers or not. Step 2 is merged with main and step 1 as landed (7cb77b93); the coordinator gave the go for its one workflow run.
- 2026-12-22T17:44Z Step 2's workflow run started at the coordinator's word: an empty commit, 1cd33724, on kit/t486-launch (7cb77b93 plus nothing).
  - To read in it: the launcher's own test count in the unit job, lifetime.ours and closing.ours judged, launches' lines, and the launch tests.
- 2026-12-22T17:47Z The empty commit started no run: the workflow's paths filter saw no file changed in that push. Step 2's run is started by hand instead, with the defaults: run 51127389607 at 1cd33724.
- 2026-12-22T18:19Z Step 2's workflow run passed: run 51127389607 at 1cd33724, every job green on arm64 and x86_64, macOS included.
  - Unit job: kit-core launch tests 24 ok, 0 failed; the launcher's node tests 23, 23 pass, 0 fail; on both architectures.
  - behaviour-2 arm64: launches 24 PASS, lifetime 14 PASS, closing 14 PASS, no FAIL; lifetime.ours and closing.ours judged and passing.
  - behaviour-2 x86_64: launches 24, lifetime 12, closing 12 PASS, no FAIL. The .ours checks are UNJUDGED there: the x86_64 jobs have no compositor build.
- 2026-12-22T18:20Z checked: The smallest build, agreed with the apps' coordinator: an app of ours that keeps its process and its state after its last window closes, and a second launch that opens a window in it, with behaviour checks; measured: the time from the launch to the first frame, warm against cold.
- 2026-12-22T18:20Z Step 2 is on main as 8f26d575: a second launch reaches the running app. Landed on run 51127389607, read by the coordinator: every job green on both architectures and macOS; the launch part's 24 lines pass on both; the kept app under our compositor keeps its process with no window and its reopened window has the focus (judged on arm64; x86_64 builds no compositor, so those two lines are unjudged there, as documented); the launcher's own tests 23 of 23. Both outside readers read the service, and their findings were worked, before this run.
  - Main's run 51134513936 started on the landing; the task closes on it.
- 2026-12-22T18:49Z checked: kit/docs/changes.md and kit/docs/app-structure.md say how an app uses it; read by the coordinator on a run; on main.
- 2026-12-22T18:49Z done

## Result

An app can stay running with no window, and a second launch reaches the running app.

Step 1 (fc8d124a): an app that declares it keeps its process and its state after its last window closes, started with no window by its own unit. Step 2 (8f26d575): the launcher asks the app that owns the name to open a window, a file or a declared action, with limits on who may ask and how much; the generated desktop entry, bus service and unit; refusals by name. Both outside readers read the service before it merged.

Main's run on 8f26d575 (51134513936), read by the coordinator: every job that ran passed on both architectures; the launch part 24 lines and the lifetime and closing parts pass on each; no FAIL. One line is unjudged on x86_64, the canvas switching on a runner twice slower than its reference, which is not this work's.

What follows from it has its own tasks: the window's size and title bar from the package file (T561), an app declares what it opens (T558), a kept app's memory (T541), a kept window size (T565).
