---
id: T444
title: Input in order: a click or a key right after another waits for the app's answer to the first
status: in-progress
owner: click agent
area: kit
created: 2026-12-22
updated: 2026-12-22T14:11Z
blocked: The landing run 51072870709 has been queued since 13:44Z with no runner (T492). Nothing of T444's is left to do before it runs.
---

## Goal

A click or a key that comes while the app is still answering the one before it is judged against the screen as it was, not as the app is about to make it. So the second of two quick inputs can be lost or go to the wrong control.

Found in T440, measured on the remote machine with real pointer and key input, 20 tries each:
- a click that enables a control, then a click on that control in one burst: the second click lost 20 times of 20;
- 10 ms apart: 0 of 20 lost on an idle machine, 10 of 20 with every core busy; 20 ms or more apart: none lost;
- Space on a control that enables a group, then Tab, in one burst: Tab skipped the group 16 times of 20.

For a person on an idle machine the window is under 10 ms. It widens when the app's answer is slow (a heavy render, a loaded or slow machine), and typing ahead on the keyboard meets it first. A native app would handle the second input after the first one's handler.

Why: the interface's thread decides where a press or a key goes from the tree it has; the app's change in answer to the first input arrives later.

The first step is a design, not code: what waits for what (presses and keys held while the app has an answer outstanding, with a bound), what never waits (pointer motion, scrolling, the window's own controls), and what it costs in delay.

## Done when

- [x] A written proposal to the coordinator: the options, what each costs in input delay, what the bound is and what happens when it runs out, and whether it is a change on our renderer fork.
- [x] After the coordinator's word: discrete input is handled in order with the app's answers; T440's reproduction, kept as a check, passes with both inputs in one burst, for the pointer and for the keyboard.
- [x] Pointer motion and scrolling are no slower: measured.
- [ ] Checked by the coordinator and on main.

## Log

- 2026-12-22T08:24Z started
- 2026-12-22T08:24Z Started the written proposal (design only, nothing built), on the coordinator's word.
  - Read where input enters the renderer's host (its window event handler, where pointer motion is already held and coalesced per turn), the hook our backend has before routing (it can drop an event but not hand it back later), and our busy state.
- 2026-12-22T08:25Z Sent the written proposal to the coordinator.
  - The pick: a press, a key or an input method's text that comes while the app has an answer outstanding is held, with everything after it in order, in the renderer's host. It is judged once the app has answered and its tree is laid out.
  - No delay when nothing is outstanding. Motion and scrolling never start a hold.
  - The window's own controls and move bar are the compositor's (AppKit's on macOS), so they are never held.
  - The bound is the busy limit. Past it, held keys stay queued until the app answers (type-ahead through a stall), and presses are taken by the busy layer, as now.
  - A patch on our renderer fork's host, with a hook our backend sets, handed under kit/patches/rune/proposed/.
  - Type-ahead into a window that another process opens is the compositor's; I proposed it as its own task.
  - Four questions for the coordinator, on the bound, keys into a field, across windows and macOS.
- 2026-12-22T08:25Z checked: A written proposal to the coordinator: the options, what each costs in input delay, what the bound is and what happens when it runs out, and whether it is a change on our renderer fork.
- 2026-12-22T08:26Z The proposal came (2026-12-22, by message; to be written to kit/docs/proposals/). The coordinator's choices, its own design and not the owner's word:
  - Discrete input (a press, a release, a key, text) that arrives while the app has an answer outstanding is held in order in the renderer's host and judged against the tree once the app has answered. Nothing waits when nothing is outstanding. Motion and scrolling never start a hold.
  - The bound is the busy limit (1 second): past it, held keys stay queued and arrive when the app answers; presses are taken by the busy layer, as today.
  - Keys into a focused field keep strict order. The cost is accepted with a measurement attached: in a real app, typing at 15 keys a second must show no added delay, loaded machine included; if it does, the choice is opened again.
  - Type-ahead across a window opening is the compositor's and is T455; routing between several windows of one process waits until an app has two.
  - macOS is checked on the test machine before landing.
  - It is a patch of 200 to 300 lines on our renderer fork, which every later move of the fork carries; accepted, with its checks listed beside the patch.
  - Build starts when T440 is on main.
- 2026-12-22T08:28Z The coordinator took the proposal's picks as the design (2026-12-22): the busy limit as the bound, with keys kept through a stall; strict order; the launch case as its own compositor task (T455); macOS checked on the test machine before landing.
  - Wrote it as kit/docs/proposals/held-input.md on branch kit/t444-held-input, with the coordinator's conditions: the typing, drag and key-repeat checks, and the code paths that keep the compositor's close, move and shortcuts out of the queue.
  - Building starts once T440 is on main.
- 2026-12-22T09:01Z Building, on the coordinator's word (T440 is on main as 74b72dee).
  - First the typing check, as asked: a hold trace in the backend (KIT_HOLD_TRACE) logs, for each key, how long strict order would hold it. Each event sent to the app is followed by a ping, so the app's answer is known as soon as it comes.
  - New behaviour part held-typing: 45 keys at 15 a second into the Tasks app's answer field and into a field whose change handler takes 30 ms, idle and with every core busy.
  - Running on the remote build machine (20261222-090109-e768).
- 2026-12-22T09:10Z Typing check, first numbers (remote build machine, 18 cores, run 20261222-090839-f310): 45 keys at 15 a second, each pressed for 50 ms, real key input.
  - Tasks app's answer field, idle: no key and no release held. The app answered each key in 1.9 ms (median), 4.6 ms at worst.
  - The same with 94% of the cores busy: none held; answers 1.3 ms median, 5.6 ms worst.
  - A field whose change handler takes 30 ms, idle and loaded: none held; answers 30.4 and 31.2 ms median, 34 ms worst. The next key comes 67 ms later.
  - All 45 keys reached the field in every case.
  - So strict order would hold ordinary typing nowhere here. A CI run on 4-core runners, both architectures, is next for the same part.
- 2026-12-22T09:11Z The typing check, before any patch (the held-input agent, remote run 20261222-090839-f310): ordinary typing would not be held.
  - 45 keys at 15 a second into the Tasks answer field: 0 keys and 0 releases would wait, idle and with 94% of the cores busy; the app answers a key in about 2 ms, 5.6 ms at worst.
  - Into a field with a 30 ms change handler: 0 would wait; answers in about 30 ms.
  - The margin: a key's release waits only if the app takes more than about 50 ms to answer, the next key past about 67 ms.
  - Next: the same on the 4-core runners, both architectures, then the patch.
- 2026-12-22T09:16Z The patch is written, not yet built.
  - Renderer: input-hold.patch under kit/patches/rune/proposed/, on pin-2026-12-22f.
  - A new module in the host's input folder holds the queue. The host's window event handler gets two calls: one takes an input in, one lets held input go when the loop is about to wait.
  - Input fed from the hold keeps its arrival time, and a press counts its clicks by it. 6 files, 249 lines.
  - Backend: busy.rs answers the renderer's question.
  - An input goes when nothing is outstanding.
  - Once the window is drawn busy, presses are dropped and keys wait up to 10 s.
  - Otherwise the input waits, and the app is pinged at once.
  - KIT_INPUT_HOLD=0 turns the hold off, for measuring without it.
  - Building on the remote machine against the patched renderer (20261222-091630-c034), in a renderer checkout of this task's own under the slot's build folder. It will be removed when the work there ends.
- 2026-12-22T09:38Z First runs against the patched renderer, on the remote machine:
  - The pointer burst that T440 found now passes: 15 of 15 second clicks land, with nothing between the two clicks.
  - Typing into the Tasks answer field holds no key on an idle machine (45 of 45), the same as before the patch.
  - Found and fixed on the way:
  - The inspect interface's idle did not wait for the app's answers or for held input, so checks read the state too early.
  - A revision refused for a queued commit was retried with no pause.
  - The hold also waits for earlier input whose handlers the window has queued.
  - New: part held-drag (a slow slider dragged with the hold and without it), and a key held down against a slow handler in held-typing.
- 2026-12-22T09:44Z The typing measurement in CI, on 4-core runners (run 51018830849, before the patch, behaviour-2 on both architectures): 0 of 45 keys held in all four cases.
  - Tasks answer field, idle: the app answers a key in 0.33 ms (median) on arm64 and 0.43 ms on x86_64.
  - The same with every core busy: 1.25 and 2.3 ms.
  - The 30 ms field: about 30-31 ms, idle and loaded.
- 2026-12-22T09:51Z With the patched renderer, on the remote machine (20261222-094833-b610 and the runs before it):
  - back-to-back: every case passes, pointer and keyboard, at once and against the app taking 150 ms. The three KNOWN cases print FIXED.
  - Typing into the Tasks answer field: 0 of 45 keys held, idle and with every core busy.
  - Stall past the busy limit (1.6 s): the keys typed meanwhile land after it, in order ("!abc"). A click made while the window was drawn busy is not delivered.
  - Key repeat, a key held 1.6 s against a 150 ms handler:
  - With the hold, 8 repeats reached the field, one per answer, and typing stopped 59 ms after the release.
  - Without it, the field took all 22 repeats as they came.
  - wtype's own keymap has keys that never repeat, so the test pointer tool now has a virtual keyboard with a desktop keymap.
  - A drag on a slider whose handler takes 12 ms a change, 3 drags in each of 2 launches, with and without the hold:
  - No jump: the largest step between two changes is 16 thousandths of the range in both.
  - The release takes 37 ms (median) with the hold and 26 ms without. It waits for the one answer outstanding.
  - Frame intervals: 17.7 ms median in both. The worst is 23.5 ms with the hold and 20.1 ms without.
- 2026-12-22T09:56Z Scrolling with the hold and without, the 10,000-row list (tests/bench/lists.py, 800x600), 3 launches each, alternating, on the remote machine (20261222-095203-1bba). Frame work in ms, median of each launch:
  - Wheel: 1.09, 1.78, 1.84 with the hold; 1.85, 1.51, 1.86 without.
  - Fling: 2.05, 2.24, 2.10 with the hold; 2.20, 2.20, 2.22 without.
  - Slow scroll: 2.01, 2.45, 2.26 with the hold; 2.48, 2.35, 2.21 without.
  - No blank frames in any launch. Frames over budget in the fling: 3, 5, 4 with the hold; 6, 4, 6 without.
  - Not explained: in two of the three fling launches with the hold, one frame's work was 17 and 21 ms. The worst without the hold was 6 ms. The p95 is the same (4.0-4.4 ms). A scroll starts no hold, so this is probably noise on the shared machine, but it is not shown to be.
- 2026-12-22T10:04Z All of T444's checks pass against the patched renderer on the remote machine (20261222-095621-c356, branch at 6c68cee1). The three back-to-back cases are now plain checks.
  - New, held-typing.double: two clicks held through a 900 ms stall.
  - Made 600 ms apart, they count as two singles; made 120 ms apart, as a double.
  - Seen to fail without the patch's click-counting change (20261222-100156-8e44): the clicks 600 ms apart counted as a double.
  - The patch also applies cleanly on the fork's pin-2026-12-22h. It touches none of the files T457 changed.
  - This branch needs the patched renderer to build, so its CI run waits for the fork to carry the patch.
  - Not done: macOS on the test VM (proposal's check 8).
- 2026-12-22T10:04Z checked: After the coordinator's word: discrete input is handled in order with the app's answers; T440's reproduction, kept as a check, passes with both inputs in one burst, for the pointer and for the keyboard.
- 2026-12-22T10:05Z checked: Pointer motion and scrolling are no slower: measured.
- 2026-12-22T10:05Z The patch and its Linux checks are reported done (kit/t444-held-input 6c68cee1; remote run, as reported by the agent): all nine back-to-back cases pass, the three formerly known ones included; typing at 15 keys a second holds 0 of 45 keys, idle and loaded; a double click held through a stall still counts right; key repeat gives one repeat per answer.
  - Not accepted yet by the coordinator: one frame of 17 to 21 ms at the start of two of three flings with the hold, 6 ms without. To be explained, with a rule for scroll input and bare pointer motion (they may not need holding at all), before the patch goes on the fork.
  - macOS on the test VM follows the macOS scrolling fix's work there, one build at a time; text composition must never be split by the hold.
- 2026-12-22T10:17Z The long fling frame the coordinator asked about (20261222-100905-f314): ten fling launches each way, on the fork's head with the patch, with the hold's debug trace.
  - With the hold, the hook was never asked about any input in any of the ten launches, and nothing was queued. A fling has no discrete input, and its scroll events pass at once.
  - Frame work, the median of each launch's median: 2.18 ms with the hold and 2.13 ms without. The worst frame: 5.3 to 10.1 ms with the hold and 4.9 to 9.8 ms without.
  - The longest frames on both sides are the ones that moved 480 points (a new stroke's first frames) or had a long encode, at the same places in the stroke.
  - No frame of 17-21 ms in any of the twenty launches. The earlier two are not reproduced, and the hold was not in their path.
  - The coordinator's guess (the lift held behind an answer) is refuted: no input was held.
- 2026-12-22T10:24Z Changes after the coordinator's review (branch at 65b0b3b5; remote run 20261222-101725-c054, on the fork's head i with the patch; everything passes):
  - A release (a button's, a key's, a touch's end) is never dropped. Once the window is drawn busy, a held release goes at once, so a drag's release waits at most the busy limit.
  - Its guard, held-drag.release-in-stall, also passes without the rule, because the busy layer ends a drag itself. So the rule is argued, not proven.
  - The pointer's movement (motion, scrolling, gestures) waits only behind a held pointer input, and passes held keys.
  - A click fed after the view scrolled would land on what is there now, so behind a click the movement must wait.
  - The patch applies unchanged on the fork's head, pin-2026-12-22i.
- 2026-12-22T10:25Z The long frame at a fling's start is refuted (agent, twenty traced launches on the fork's head with the patch): the hold is never asked during a fling, scroll and lift events go straight through, and frame work is the same with and without (median 2.18 against 2.13 ms; no frame of 17 to 21 ms). The two earlier long frames did not go through the hold.
  - Rule settled by the coordinator: scrolling and pointer motion never start a hold and pass held keys; they wait behind a held click only, so the click lands on what was under the pointer; bounded by the busy limit.
  - Found and fixed by the agent: a held release was dropped when the window was judged busy, which for a key would have left it down. A release is never dropped now.
  - macOS, two risks found by reading the code, fixes approved in principle: a held key must carry its command or composed text with it (dead keys, input methods), and a held press must not break first-click, a title-bar drag or a drag out. Each is to be proven on the test VM, after the scrolling fix's work there.
- 2026-12-22T10:38Z Remote run 20261222-103152-8cde, patch on the fork's head:
  - held-typing.key-past-limit PASS: a key held 11.8 s through a 13 s stall. The field holds the stall's text alone, then one press types once. Nothing stays down.
  - held-scroll (new part): a click held behind a 150 ms answer, then a flick. row PASS, 6 of 6 trials on the row that was under the pointer.
  - With the rule that scrolling waits behind a held click removed: row FAILS, no row pressed in 6 of 6 (the scroll moved the list under the held press). The check is seen to fail without the rule.
  - held-scroll.travel FAILS: a held flick glides 2-26% further than one alone (median 1109 pt). Without the rule, it matched. Under investigation.
  - The macOS side data (key-binding commands, direct commits, composition clauses, first-mouse) is in the patch, not compiled yet. The patch is now 397 lines added (301 of code). Reported to the coordinator, with the window-drag rule left for their decision.
- 2026-12-22T10:39Z Scope cut by the coordinator at the size limit set for the patch (397 lines in 13 files, about 65 of them for macOS and never compiled): the hold lands for our desktop (Wayland) only; on macOS it is a no-op for now, and that half is its own task (T467).
  - Weighed and rejected: moving the hold into kit's backend. The costly part is what each platform keeps beside an event, which lives in the renderer's platform layer either way; the policy is one new file and ports for free.
  - New on Linux (agent): a key held down across the 10-second limit comes up cleanly. A click held behind a slow handler, then a click on a row and a flick: the row is right 6 of 6, and fails 6 of 6 without the rule.
  - Blocking: after a held click the flick's glide is 2 to 26% longer than a flick alone. The agent is tracing it. If the fix is not small, the fallback is that a scroll never waits and cancels a held press.
  - Not built unless a test fails: never holding a press that starts a window drag or a drag out.
- 2026-12-22T10:52Z Changes after the coordinator's decision of 10:39 (branch at e2b87c3e and after):
  - The hold is Linux only for now: set_input_hold does nothing elsewhere. The macOS side data is out of the patch; it stays in the branch's history (commit 10359900). Notes for the macOS task are in kit/docs/threads.md, under "macOS, not held yet".
  - The patch is regenerated on the fork's head i: 309 lines added in 7 files.
  - Remote run 20261222-104523-f3c8, patch on i:
  - held-scroll.travel PASS. Every flick, held or alone, travels 1586.6 pt, within 0.1 pt. The earlier FAIL was the test tool's own timing: its scroll times were its own clock, which the renderer reads as no time, so the speed came from when the events arrived (8 to 12 ms apart on a loaded machine). The tool now stamps a flick on the compositor's clock.
  - A trace of the replayed scroll events showed they keep the times they were made at, 8 to 12 ms apart, not bunched.
  - held-typing.ime PASS: A, B, an input method's commit and C, against a 150 ms answer, read abéc. With input-method events taken out of the hold, it FAILS: aébc, the commit ahead of the held B.
- 2026-12-22T10:53Z Held input, state at 10:52Z (the agent's report, not yet read in a run by the coordinator):
  - The flick that travelled further after a held click was the test tool's clock, not the hold: its scroll events carried a clock the renderer rejects, so arrival times were used. With a flick command stamped on the right clock, 12 of 12 trials land within 0.2 pt, alone and held. The patch did not change.
  - Input method on Wayland: a commit between held keys keeps its place (field 'abéc'); with input-method events taken out of the hold the check fails ('aébc').
  - The patch is Wayland only now: 309 lines, 29 of them in files that exist upstream. The macOS half is T467.
  - Left: one check of a window drag right after a click under our compositor, then the landing run.
- 2026-12-22T10:59Z Remote run 20261222-105419-9076, patch on i:
  - held-bar PASS: under our compositor, a drag of a shaped window's bar right after a click the app answers in 150 ms moves the window by exactly (40, 30), as the same drag alone, and not again a second later. 3 trials each way; every held trial's click reached its box.
  - So a press on the bar needs no rule. Under sway a kit window has no client-side move region, and under ours the bar is the compositor's. Kit has no drag out yet.
  - held-typing.ime-composition PASS: a composition, a key while it shows, then its commit read abéc sent at once against the slow answers, the same as spaced out.
  - The compositor binary in that run was one already built in the slot, not built from this branch. The next run builds its own.
  - The branch has main merged, as of ce926884. The held parts are part files 450-480, all in shard 2.
- 2026-12-22T11:02Z After the coordinator read the patch (branch d4533023):
  - A release is kept past the 256-input cap.
  - The loop is now woken at the 100 ms rebuild wait's end: a deadline in the turn's end. Before, nothing guaranteed a wake.
  - set_input_hold is set on Linux only (target_os = linux).
  - The patch is regenerated on i: 317 lines added in 8 files, 29 of them in upstream's files.
  - Next: the coordinator pushes it to the fork as tag j; then the pin moves on this branch for a CI run with x86_64.
- 2026-12-22T11:13Z Second review fix (branch a0147d9b):
  - The let-go moment now belongs to its head only. It is cleared when the head is told to wait again, and when a head is dropped or its window is gone. So the new wake deadline cannot be one already past: a spinning loop.
  - New check held-typing.held-wait-sleeps: the window's thread may run at most 25 ms of CPU over 500 ms of a held click.
  - Remote run of the final patch started, with a probe that makes the deadline spin.
- 2026-12-22T11:22Z Remote run 20261222-111405-456e: the final patch (a0147d9b) on i, with a compositor built from this branch.
  - Every line of back-to-back, held-typing, held-drag, held-scroll and held-bar passes. That includes the new held-wait-sleeps, at 0 ms outside the stalled handler's thread.
  - Probe in the same run, the deadline made to spin: held-wait-sleeps FAIL, the loop's thread at 507 ms of CPU in 500 ms. So the check catches a spin.
  - main merged again (4a9b3c22).
  - Sent to the coordinator. Waiting for the fork's tag j to move the pin and run CI with x86_64.
- 2026-12-22T11:22Z blocked: Waiting for the coordinator to push the input-hold patch to the renderer fork as tag j; then the pin moves on the branch for the CI run.
- 2026-12-22T11:23Z The patch is on the fork as its next commit (tag pin-2026-12-22j), pushed by the coordinator after reading it twice.
  - Sent back once for a defect against its own rule: at the cap of held inputs a release was discarded with the rest, which would leave a button or key pressed. A release is now kept past the cap.
  - Sent back a second time: the wake deadline added for an input let go before its window was rebuilt was not cleared when the app became busy again, so the loop would have turned without rest until the answer. It is cleared now, and a new check (held-typing.held-wait-sleeps) reads the loop's CPU time over a held wait: 0 ms with the patch, 507 ms with a spin put in on purpose.
  - Compiled and run on the remote machine before the push (the agent's run): all nine back-to-back cases, the held typing, drag, scroll and bar parts pass.
  - Next: the pin on the branch, the landing run with x86_64, read by the coordinator.
- 2026-12-22T11:25Z The renderer's pin moves to j (af8e03d0, tag pin-2026-12-22j), which the coordinator pushed with this patch. On the branch (a4a5e595):
  - the patch file moved out of proposed/;
  - the README's row and its in-the-pin note;
  - the script fallback's row in the table fixed to three cells.
  - Pushed for a full run: x86_64, and macOS because the lock file changed.
- 2026-12-22T11:25Z started
- 2026-12-22T11:46Z Main's run 51043655057 (08bfee93) went red on one line of this area: back-to-back.pointer-first-click-slow lost the first click once in 15 tries (second_lost 14, first_lost 1), where every other run of the same tree lost none of the first clicks. Not steady. Given to the agent to explain beside its landing run: the check's own timing, or a click really lost, and whether the hold covers it by design. Main is not rerun for it.
- 2026-12-22T11:47Z The landing run 51045342957 on a4a5e595 (pin j) is red on arm64, read by the coordinator: two settled checks (a frame between two states in Files and Messages) and seven Messages checks (sending, searching, the field growing, Return, the caret past the fifth line). The remote run before the fork push had passed these parts.
  - Not landable. This is the third return of the piece (a release dropped at the cap, a loop that would spin, now this), so it is questioned before another round: one cause or several, the checks or the product, and whether to cut the hold to pointer presses and Tab only. The macOS scrolling fix lands first.
  - The fork's commit j stays where it is, unused by main.
- 2026-12-22T12:16Z The landing run 51045342957 (pin j) was red on arm64: seven messages lines (behaviour-3) and two settled lines (behaviour-1).
  - Cause, measured on the remote machine with a diagnostic that logs each event sent, each pong and each verdict:
  - The hold lets an input go only when nothing at all is outstanding. Messages is sent about 190 Range events a second from its thread list, so a held key waits for a lull: worst 2.9 s.
  - With the hold trace on, every event is pinged, which hid this in the earlier remote runs.
  - A person typing in Messages would see it: the rule is wrong, not the check.
  - Separately, on main too: the thread list and the app loop on Range while the list is at its end (view.rs, the range is compared with a Cell made at each build).
  - Proposed to the coordinator: wait only for the answer to the events that came of input. Waiting for the coordinator's word before code.
- 2026-12-22T12:16Z blocked: Waiting for the coordinator's word on the narrower verdict (wait only for the answer to events that came of input).
- 2026-12-22T12:17Z The failed run explained, 12:16Z (the agent's measurements on the remote machine; both of the coordinator's guesses refuted):
  - One cause, and it is the product: the hold let an input go only when nothing at all was outstanding, and an app that is sent a steady stream of events that are not input almost never gets there. In Messages 257 inputs were held, most for 6 ms, the worst for 2.9 s: a person typing would have seen their keys arrive seconds late. The earlier remote runs passed because the trace itself pinged the app after every event and hid it.
  - Decided by the coordinator: the hold waits only for the app's answer to the events that came of input; streams do not count. A check first, which fails on today's code: keys and clicks typed through a stream must arrive within 50 ms. The narrower rule (pointer presses and Tab only) is dropped: it would not have fixed this.
  - Found on the way, true on main: a list at its end sends its app the same Range event about 190 times a second (T471).
  - Main's lost first click (run 51043655057): by the agent's reading the check's own timing, a read racing the app's 150 ms answer; one probe run is to prove it.
- 2026-12-22T12:18Z started
- 2026-12-22T12:18Z The coordinator's word: the hold will wait only for the app's answer to the events that came of input (the streams do not count).
  - Order:
  - first a stream check, seen to fail on j as it is;
  - then the prototypes parts on the remote machine without the trace;
  - then the landing run.
  - The Range loop is T471, another agent's. A probe on main's tree for the first_lost line.
- 2026-12-22T12:30Z New part held-stream (shard 2), commit 54fe7f67:
  - The app scrolls its own view every 16 ms and works 12 ms on each scroll event.
  - Keys and clicks are made through that stream; each must reach the app within 50 ms.
  - With j's verdict, on remote run 20261222-122405-1da0: FAIL. Not one of 10 keys or 10 clicks reached the app during the phase (stream at 45 events a second). With the stream off, all arrived within 0 to 24 ms.
  - The fix is 82398a89: the verdict, act and idle wait only for the answer to the last input (busy.rs, input_made). The run with it is in progress.
- 2026-12-22T13:03Z The Range stream in Messages comes from the hold at j's verdict, not from main (remote run 20261222-124601-7f92):
  - A held click makes the verdict ask the app. The pong calls a redraw that rebuilds the tree, and the rebuilt list sends its Range again (T471's fault: one Range a build). That Range makes the next verdict wait and ask again: about one turn a millisecond.
  - Without the hold, and with the new verdict, no process sent even 300 Range events, and the prototypes part had no FAIL line.
  - After the fix (82398a89), on remote runs 20261222-122405-1da0 and 20261222-123905-57ce:
  - the prototypes, prototypes-settled, settled, back-to-back and held parts pass;
  - held-stream: keys reach the app in 0 to 23 ms and clicks in 17 to 47 ms, through a stream of 45 events a second. With j's verdict, keys arrived 6 s late or not at all, and no click arrived.
- 2026-12-22T13:03Z The stream of Range events explained, 13:03Z (the agent's remote runs, read from the log of every event, batch and answer): it happens only with the hold as first built, never on main. A held click made the hold ask the app; the answer found nothing outstanding and rebuilt the window's tree; the rebuilt list sent its Range again (one for each build, T471's fault); that unanswered Range made the hold wait and ask again. One turn a millisecond, up to 1,228 Range events in a second, while the app committed 55 times in its whole life.
  - With the hold off, or with the new rule (a Range never makes an input wait), no process sent even 300 and the prototypes part had no failing line.
  - Decided by the coordinator: the hold's wake becomes a plain wake of the loop and not a rebuild, with a check that bounds the tree builds over a held wait; the stream check gets a margin a hosted runner can hold.
- 2026-12-22T13:09Z Following the coordinator's three points (branch a0c1542c):
  - The hold's wake for a held input is now a turn of the loop without a view rebuild. The answer's own batch rebuilds the tree.
  - held-typing.held-wait-sleeps also bounds the view's builds over a held wait: at most 6.
  - held-stream: the stream app no longer commits at each event, and the work is 8 ms an event. A line that would fail on a runner the speed gauge finds slow is UNJUDGED.
  - Remote run 20261222-130936-d073 in progress: the head's parts, a probe that rebuilds at each verdict, and j's verdict against the stream check.
- 2026-12-22T13:26Z Remote run 20261222-131304-6e80 on a0c1542c, no trace:
  - back-to-back 9 PASS; held-typing 12, held-drag 3, held-scroll 4, held-stream 3 PASS.
  - held-wait-sleeps: the view was built 2 times over a held wait (bound 6). With a probe that rebuilds at every waiting verdict it was built 17,215 times, and the line FAILs.
  - held-stream through a stream of 46 to 50 events a second, three runs: keys 0 to 21 ms, clicks 16 to 44 ms against 50. With j's verdict the same check fails: keys 0.8 to 5.3 s late or never, no click arrived.
  - The prototypes part: 312 PASS and no FAIL, UNJUDGED or KNOWN line. The settled and prototypes-settled parts: 37 PASS between them, no FAIL.
- 2026-12-22T13:34Z The probe on main's tree (remote run 20261222-132628-1654): 480 first clicks across back-to-back's four pointer cases, and none was lost, so 'lost, then found' is 0.
  - Main merged as 0e06623f (two conflicts, both sides kept). Remote run 20261222-133430-b6c1 is running on that head before the landing push.
- 2026-12-22T13:41Z The coordinator's word on the stream check: keys keep their 50 ms bound and clicks get 100 ms. A click's press waits for the stream event ahead of it and its release for the press's own answer, about two frames whatever the work; the fault the line exists for is seconds late or never.
  - UNJUDGED by the speed gauge stays on top, and the bound is not scaled.
  - The PASS line now gives the worst key and the worst click.
  - On main's first click: 0 lost in 480 tries neither confirms nor refutes the explanation; the intermittent on main is left to its own task.
- 2026-12-22T13:45Z Remote run 20261222-133430-b6c1 on the merged head, no trace, was clean: prototypes 312 PASS, prototypes-settled 19, back-to-back 9, held-typing 12, held-stream 3, with no FAIL, UNJUDGED or KNOWN line.
  - The landing run is 51072870709, on af9f0d52 [x86_64].
- 2026-12-22T13:49Z Run 51072870709 is waiting for a runner: since the organization's plan changed at 13:25Z, x86_64 jobs get almost none (the coordinator, T492). It is read every five minutes; nothing is pushed, re-run or cancelled to move it.
- 2026-12-22T13:58Z Remote run 20261222-134907-fbe1 on the landing head af9f0d52, run twice:
  - held-stream passed both times: worst key 15.3 and 19.5 ms against 50, worst click 43.7 and 40.5 ms against 100, through 48 to 49 events a second.
  - held-wait-sleeps passed both times, with the view built 2 times over the wait.
- 2026-12-22T14:11Z blocked: The landing run 51072870709 has been queued since 13:44Z with no runner (T492). Nothing of T444's is left to do before it runs.
