---
id: T410
title: Canvas on Linux: a window no longer takes the size it is given since the renderer update, and the fit fails silently
status: done
owner: localization agent
area: kit
created: 2026-12-22
updated: 2026-12-22T05:47Z
---

## Goal

Since the renderer update (T042), a headless canvas window on Linux no longer takes the size the canvas gives it, and nothing says so.

Found by the weekly performance review (T389), which asked why one conformance group went from 30 s to 82 s:
- a window asked through the inspect interface to shrink does; asked to grow again, it never does, though the request answers true;
- after an entry opens, the fitted window is 528x400 where it was 528x288: something keeps it at least 400 pt tall;
- the canvas's stage fit then waits its full 2 s for the size, gives up silently and goes on, on each of about 16 requests. So the checks stay green, 50 s slower, with a window of a size nobody asked for.

Who pays: every agent canvas request that changes the stage, a design round's preview driven through the control interface, and the conformance group on both architectures. Not known yet: whether a real window on our compositor that asks to change its own size is affected too.

## Done when

- [x] The cause named: which change of the renderer's port makes a growth or a small height not take, in the headless session and (checked, not assumed) on our compositor for an app that sets its window's size.
- [x] Fixed where it belongs (our backend, or a patch for our fork handed to the coordinator), with a check that was first seen to fail: a window asked to grow, and to fit a small entry, has that size.
- [x] The stage fit no longer fails silently: a fit that does not take is an error in the control interface's answer, and the conformance group asserts the fitted size.
- [x] The conformance group's time is back near 30 s on the workflow, read from a run.
- [x] Checked by the coordinator and on main.

## Log

- 2026-12-22T03:58Z started
- 2026-12-22T04:12Z The 400 pt floor, cause found.
  - Upstream 660eefdd29 (2026-12-17, a fix against xdg-shell invalid_size disconnects) made the Wayland window clamp a size the app requests to the minimum it states to the compositor: accept_requested_inner_size in the renderer's Wayland window code. The old winit did not clamp.
  - The minimum is ours: kit's DEFAULT_MIN_SIZE (420x400), lowered to the size the window opens at (1000x700 for the agent canvas), so 420x400.
  - Reading: a deliberate and correct upstream change. Proposed fix, ours: the headless agent canvas states its own small minimum. Told the coordinator before changing anything.
  - The growth that never takes: with the client's Wayland log on (WAYLAND_DEBUG), the grow takes in 4 ms and sway configures the new size.
  - So it is timing. Suspected: a stale configure from sway for the previous size, processed after the new request. A probe without the log is queued on the remote machine.
- 2026-12-22T04:13Z First findings from the agent, read by the coordinator.
  - The 400 pt floor is deliberate upstream and correct: since the port, the Wayland window clamps a size the app itself asks for to the minimum the window states to the compositor, because the protocol lets a compositor treat a smaller size as an error. The minimum is ours: 420x400, or the opening size if smaller. We do not work against it; the agent canvas will state its real minimum.
  - Added by the coordinator: a clamped request is logged by our backend; the behaviour is written for app authors; and whether a window can state its minimum through the framework's own interface is checked (if not, a small case for the library).
  - The growth that never takes looks like a race with a stale configure (it takes in 4 ms when protocol debugging slows the client). Cause wanted before any workaround.
- 2026-12-22T04:27Z The growth that never takes, cause found: a race with a stale configure.
  - The client's Wayland log, with the performance agent's probe: geometry 700x500, then 900x640 1.6 ms later; then sway's configure(700, 500), its answer to the first, arrives and the window obeys it.
  - Sway then has nothing left to correct, so the window stays 700x500.
  - In the renderer's Wayland window code (rune-window, wayland/window/state.rs apply_configure), a floating configure's size is always obeyed, even when the client has since asked for another.
  - With slower requests (the client log on, or a pause between them) the growth takes, in 1 to 4 ms.
  - Fixes, on kit/t410-window-size (not pushed for a run yet):
  - Backend: kit's resize answers the size the window was given, and logs one line when a size was clamped to the minimum.
  - Canvas: the agent canvas states its own minimum (1x1), through a new minSize option of the launcher (launch()); an app states its own in kit.minSize.
  - Canvas: a fit that does not take within 2 s is an error, in the answer and the canvas's log.
  - Renderer: proposed patch kit/patches/rune/proposed/wayland-stale-floating-configure.patch. A floating configure of a size the window has since asked to leave does not take it back.
  - Checks:
  - canvas-control gains fit.small (248x148) and fit.grown (528x288).
  - On the remote machine both fail with main's canvas code (420x400, 528x400; the group 75 s) and pass with the fix (the group 31 s).
  - New behaviour part window-size (shard 2): five rounds of a grow right after a shrink, on sway and on our compositor; and a size below the minimum, given the minimum and logged.
  - The compositor cannot be built in the remote's container (no libudev), so its half runs in the workflow.
- 2026-12-22T04:36Z The race, proven, and our compositor read.
  - Behaviour window-size, grow-after-shrink, five rounds on the renderer's socket. Under sway at the pin: 4 and 5 rounds of 5 end at the shrink (remote runs 20261222-042742, -042941).
  - With the proposed patch, built through a cargo path patch of all 59 renderer crates: 5 of 5 grow on sway and on ours.
  - Our compositor at the pin as it is: 5 of 5 grow; the minimum 420x400 holds there too, with the log line.
  - Proposed patch: kit/patches/rune/proposed/wayland-stale-floating-configure.patch, with its note in the README. The coordinator is asked whether it goes on the fork.
- 2026-12-22T04:39Z macOS, checked on the macOS test VM (the module built from this branch, the lists app at 1000x700, minimum 420x400):
  - Every size asked is given as asked, below the minimum too: 528x288 and 248x148. AppKit holds only a person's resize to the minimum.
  - Grow right after shrink: 5 of 5 grow. No log line, since nothing is clamped.
  - Written in shell-surfaces.md and in the changes.md Note.
  - Pushed 42daa33c with [painter], for the workflow run: arm64, macOS, and the compositor for shard 2. window-size.sway.grow-after-shrink is expected to fail until the patch is on the pin.
- 2026-12-22T04:49Z The coordinator asked for a bound on the patch: a size set aside for a second at most (STALE_ECHO_WINDOW); done, in the proposed patch at 4a3566b8.
  - New check later-size (sway): two sizes asked back to back, then two seconds later sway gives the first size; the window takes it. It passes at the pin, with the old patch and with the bounded one. So it does not prove the bound: sway answers every size, which clears the list.
  - grow-after-shrink with the bounded patch: 5 of 5 on sway (remote run 20261222-044308); at the pin, 4 of 5 fail.
  - The landing head is 4a3566b8, without grow-after-shrink; it comes back with the pin's move. Workflow run 50975304072 (arm64, macOS, compositor).
- 2026-12-22T04:49Z checked: The cause named: which change of the renderer's port makes a growth or a small height not take, in the headless session and (checked, not assumed) on our compositor for an app that sets its window's size.
- 2026-12-22T04:49Z checked: The stage fit no longer fails silently: a fit that does not take is an error in the control interface's answer, and the conformance group asserts the fitted size.
- 2026-12-22T04:52Z The patch is on the fork (commit de03c1af, tag pin-2026-12-22d, on T404's d86d455f); the pin moves with kit/t404-flick.
  - The note and the two table rows went to t369-scroll for that branch. The bound is written as argued.
  - The fit error was seen on the remote machine (run 20261222-044924), with the canvas's stated minimum taken out: each small fit answers 'kit-canvas: the stage's window did not take 248x148 points within 2000 ms: it is 420x400; the window was given 420x400 (its minimum size …)', and conformance names it per check.
- 2026-12-22T05:09Z checked: Fixed where it belongs (our backend, or a patch for our fork handed to the coordinator), with a check that was first seen to fail: a window asked to grow, and to fit a small entry, has that size.
- 2026-12-22T05:09Z checked: The conformance group's time is back near 30 s on the workflow, read from a run.
- 2026-12-22T05:09Z Workflow run 50975304072 on 4a3566b8 (arm64, macOS, compositor): green on every job.
  - canvas-control: the group took 35 s, from 05:02:12 to 05:02:47 by the log's times; it took 81.7 s on main per the performance review. fit.small 248x148 and fit.grown 528x288 pass.
  - behaviour-2: window-size.sway.later-size and .minimum pass, and window-size.ours.minimum passes against the compositor built in the run.
  - macOS compile: 2m09s.
  - 4a3566b8 is the landing head for the rest of T410. grow-after-shrink and dropping the patch from proposed/ follow after kit/t404-flick lands with pin de03c1af.
- 2026-12-22T05:10Z The rest of the task is landed on main (caa8b7e2), read by the coordinator on run 50975304072 (every job green, head 4a3566b8): a window that was not given the size it asked for says which size it got and why, the canvas states its real minimum, and a fit that does not take is an error instead of a silent wait. The canvas-control group takes 35 s in the workflow, from 81.7 s.
  - The renderer patch for the growth race is on the fork (tag pin-2026-12-22d) and rides the pin move on the flick task's branch; its check, grow-after-shrink, comes back on when that pin is on main.
  - Landing it needed two conflicts resolved by hand in the list of behaviour parts and their shards, the fourth time tonight: every branch that adds a part edits the same two lines. Made a task.
- 2026-12-22T05:22Z Follow-up after the pin moved to de03c1af on main (8af969d2): 676e96ac on kit/t410-window-size.
  - main merged in.
  - The proposed copy of the patch is dropped; it was identical to the carried one.
  - The README's line on proposed patches no longer names it.
  - grow-after-shrink is back in the part. Pushed with [painter], so the run builds the compositor.
- 2026-12-22T05:45Z Run 50980390438 on 676e96ac (arm64, compositor): green on every job.
  - window-size: sway.grow-after-shrink 5 of 5, sway.later-size, sway.minimum, ours.grow-after-shrink 5 of 5 and ours.minimum all pass on main's pin de03c1af.
  - 676e96ac is the follow-up for the coordinator to land.
  - Left on the macOS test VM: ~/rouge-test/t410 (15 GB: a copied toolchain, the module's build, the probe); my session there is ended.
- 2026-12-22T05:46Z checked: Checked by the coordinator and on main.
- 2026-12-22T05:46Z done
- 2026-12-22T05:47Z Cleaned up, as the coordinator asked:
  - ~/rouge-test/t410 removed from the macOS test VM (checked gone), and my sessions there ended.
  - The local fork branch t410-stale-configure deleted. Its change is on the fork as de03c1af.

## Result

Both causes found and fixed, on main (caa8b7e2, then 065c74cb with the growth check on).

A small stage's fit never took because the renderer now keeps a window at its stated minimum, which is right: the canvas states its own minimum, and a window that is not given the size it asked says which size it got and why. A growth that never took was a race with sway's late answer to an earlier size: fixed in the renderer (the fork's de03c1af, in the pin), with a check that grows 5 times of 5 on sway and on our compositor where 4 or 5 of 5 failed before.

The canvas-control group takes 35 s in the workflow, from 81.7 s. Read by the coordinator on runs 50975304072 and 50980390438, the second with each window-size check's own line read.
