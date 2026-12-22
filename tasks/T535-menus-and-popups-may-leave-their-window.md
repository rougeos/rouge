---
id: T535
title: Menus and popups may leave their window: an overlay in a surface of its own
status: in-progress
owner: t535-overlay-surfaces
area: kit
created: 2026-12-22
updated: 2026-12-22T23:29Z
---

## Goal

The owner, 2026-12-22, to the coordinator, after reading in the material's round (T061) why a menu is blurred by the app itself: "I don't think it should be a requirement that menus are drawn within window's edge. That's not how macOS works."

Today every menu, select list, popover and tooltip is drawn inside its window: near an edge it flips or shifts to stay inside (kit/docs/overlays.md, "Not built yet"). The core has no way to put an overlay in a surface of its own.

To design and build: an overlay that needs more room than its window gives opens in a surface of its own, placed against its anchor and free to leave the window, as on macOS. On our desktop that is a popup of the window (placed and dismissed by the compositor's rules, which exist); on macOS a child window.

It is also what the menu bar needs: a menu dropped from the bar cannot be drawn inside the bar (T430).

It meets blur behind windows (T530): outside its window a menu's material has only the compositor to blur what is behind it.

## Done when

- [ ] A written design: which overlays leave the window and when, the core's primitive, placement and flipping against the screen instead of the window, focus, keys and dismissal across surfaces, the submenu's safe triangle, shadows and the material, what macOS does
- [ ] Built on our desktop and on macOS, with behaviour checks on both; nothing of the renderer or of a windowing protocol in what a developer writes
- [ ] The owner has opened a menu that leaves its window on both systems and said it is right

## Log

- 2026-12-22T15:47Z started
- 2026-12-22T15:47Z assigned: t535-overlay-surfaces
- 2026-12-22T15:51Z Read the overlays doc, the core's and the backend's overlay code, and the renderer's popup host at our pin.
  - The renderer already has out-of-window popups: PopupHost, an xdg_popup on Wayland (grab, positioner with flip/slide/resize, reposition, nested chains, shadow insets, passive input), a non-activating NSPanel child window on macOS (flipped and clamped to the screen's visible frame, keys routed without making it key).
  - Each popup is its own child runtime with its own state type and a size fixed when it opens; our overlay subtree lives in the window's tree, with handlers bound to the backend's Host. That gap is the design's main question.
  - Popups hang off a toplevel only: none off a layer surface yet (the menu bar, T430).
- 2026-12-22T16:01Z Design written and pushed: kit/docs/proposals/overlay-surfaces.md on kit/t535-overlay-surfaces (9c071e9d, [skip ci]).
  - Proposed: every anchored overlay (menu, submenu, select, context menu, popover, tooltip) always in its own surface; dialogs stay in the window. No new field for developers.
  - Built on the renderer's popup host, each popup a small runtime fed from the window's tree; five renderer patches proposed, two needed first (handlers reaching the window's state; popups seen by screen readers).
  - Seam with T530 agreed with its agent: one rounded rect per popup through its material request, set before the first commit; the opaque form when blur is not drawn.
  - Nothing measured yet: costs are worked out (one to two frames later than today; about 4 MB a menu at scale 2), measured after building.
  - Waiting on the coordinator's ruling; owner's questions listed in section 14.
- 2026-12-22T16:01Z blocked: Waiting on the kit coordinator's ruling on the design (kit/docs/proposals/overlay-surfaces.md); nothing of the build starts before it.
- 2026-12-22T16:03Z The design read and ruled on by the coordinator (kit/docs/proposals/overlay-surfaces.md on the work branch): every anchored overlay in a surface of its own is the plan, on the renderer's own popup host with the node kept in the window's tree; proven first by a spike of one menu at a window's edge, with its delay to first frame measured against today's. First to settle: which painter the workflow's checks run on, since the popup host needs a GPU device.
  - The path stays behind an internal switch until blur behind a popup exists (T530), so no menu loses its material; screen readers seeing the popup gates the switch. The material of a menu on macOS is the owner's, asked when that stage starts.
- 2026-12-22T16:03Z The coordinator's rulings, 2026-12-22T16:03Z:
  - Satellite model accepted to try, proven first by a spike: one dropdown at a small window's right and bottom edges on our desktop, behind an internal switch; showing handlers through P1, rows changing after open, press to first frame against in-window (20 tries each) and memory measured.
  - First of all: which painter the workflow's behavior checks run on, read from the workflow, and what the popup host would need to work on the CPU painter.
  - The surface path does not become the default on our desktop before blur behind a popup exists (T530); until then behind a platform setting. No owner question about opaque menus.
  - P1 first. P2 gates making it the default, not the first landing. P3 after the numbers. P4 one accessor shared with t530-blur. P5 second stage.
  - The compositor's constraint to the usable area is mine, its own commit with a headless check step; not in the spike.
  - The macOS test VM is mine to use under its rules, for section 10's observations and the child panel later; macOS material opaque until the owner rules.
  - Section 2's list agreed; tooltips included if no visible lag.
- 2026-12-22T16:03Z unblocked
- 2026-12-22T16:08Z (d) Which painter the behavior checks run on, read from the code:
  - kit/tests/lib/kitapp.py: App(painter="cpu") by default, which sets RUNE_CPU_FIRST=only: the software painter. 43 check files use it; only drawn_on.py and gpu_pictures.py ask for the GPU (lavapipe), and the shell checks the shipped setting.
  - The renderer's popup host refuses to open on Wayland without a live GPU device (rune-shell popup/wayland/wire.rs, open_for_window: NoSurfaceRenderer), so on the CPU painter every popup falls back in the window.
  - So as the checks run today the new path would never be exercised in CI. What it takes: a CPU frame path for popups (P0), the CPU painter drawing a popup's scene into wl_shm buffers as it already does for windows (rune-host platform/cpu_frames/wayland.rs), chosen when the window paints on the CPU.
- 2026-12-22T16:09Z Read from the code by the agent: the workflow's behaviour checks draw on the CPU painter, and the renderer's popup host refuses without a live GPU device, so the new path would be unchecked in CI and absent on machines that draw on the CPU. The coordinator's ruling: popups on the CPU painter become a needed renderer patch, gating the default together with screen readers; the spike on software Vulkan comes first, to prove the model cheaply.
- 2026-12-22T16:16Z Coordinator (#2333): P0 (popups on the CPU painter) is needed, not optional; it gates the default with P2. Order: P1 and the spike on lavapipe for both paths (a, b, c), then P0. c is read as the difference between the paths in frames, not lavapipe's absolute times. The recipe for building a proposed patch is to be written into kit/patches/rune/README.md, after asking t440-declined-click how it built its patches.
- 2026-12-22T16:26Z Spike written and pushed (kit/t535-overlay-surfaces, 12644bbb, [skip ci]); not yet compiled.
  - 68748e94: the recipe for building kit with a proposed renderer patch, in kit/patches/rune/README.md (from t440-declined-click's way).
  - 8b4906ed: P1, kit/patches/rune/proposed/popup-parent-state.patch, with its note.
  - 12644bbb: the backend's feature overlay-surfaces (crates/backend-rune/src/popups.rs), behind KIT_OVERLAY_SURFACES=1; the test app test/app/overlaySurfaces.tsx and the check test/overlay_surfaces.py, which runs both paths under our compositor and measures press to first frame, 20 tries.
  - The remote build machine cannot be reached (16:5x UTC, two tries): the patched build waits for it.
- 2026-12-22T16:34Z Observed in the macOS test VM (macOS 27.0.1), with a probe of our own (AppKit's public interface, real mouse and key events), a 360x240 window whose bottom is at y 370 of an 800-point visible frame:
  - A pull-down at the window's bottom right: its menu opens below the button and ends 125 pt below the window's bottom. A pop-up button: its menu puts the chosen row over the button and also ends below the window. A context menu at 20 pt from the right edge: its top left at the pointer, past the window's right and bottom edges. Every menu leaves its window when the screen has the room.
  - The menu's window: level 101 (pop-up menu), with a shadow, not opaque, never key; the parent window stays key while it is open.
  - A press on the window's own button while a menu is open closes the menu and does not press the button. A press on another app's button closes the menu and does press that button. A press on the desktop closes it.
  - While a menu is open the window's tracking areas get no enter or exit: nothing in the window lights under the pointer.
  - Down, Down, Return picks the second row (Down first lights the first row). Escape, or a press outside, closes it about 210 ms after the release (its fade); a row chosen by Return closes about 370 ms after (the row's blink, then the fade).
- 2026-12-22T16:36Z P4 agreed with t530-blur (#2402): one patch file, theirs (kit/patches/rune/proposed/wayland-surface.patch on kit/t530-blur-behind). I send them my hunk as a diff after the spike: the popup host's wl_surface of a popup (rune-shell, popup/wayland), with its own check. For the popup path: the menu's area is never marked opaque in the surface's opaque region, and the material's rects are set before the popup's first commit with a buffer, so the first frame is already blurred.
- 2026-12-22T16:47Z Remote run 20261222-164737-c988 submitted (one batched job: the native module with P1 and the feature overlay-surfaces, the compositor with its shell step, the type check, the spike on both paths). main's renderer pin moved to pin-2026-12-22l; P1 applies on it unchanged (69ac9b9d).
- 2026-12-22T16:59Z Remote run 20261222-164737-c988 (177 s, warm): P1 compiles with the backend's feature; the compositor's shell step passes with the new popup (52 ms: a window's popup that would reach over the bar slides below it).
  - In-window path, lavapipe under our compositor: opens 20/20, Escape 20/20, keys, hover and press pass; press to first frame median 23.1 ms (19.0 to 212.5).
  - Popup path: the popup is placed and leaves the window (menu at y 524 to 654, window bottom at 534); a press on the window's button and one on the desktop close it, the button not pressed; the window closing with it open ends the app cleanly in 20 ms.
  - But the popup's first frame came about 5 s after the view asked for it, every time: the popup host's events and the view's second pass waited for a later frame. So opens, keys, hover, press and longer failed on that path. Fix: the host's waker steps the popups on the tree's thread, and the overlay's measured size runs the view again at once.
- 2026-12-22T17:13Z Remote run 20261222-165915-47b9: the popup path's Escape and keys now pass (Down, Return picks the first row in the popup, through P1). Still about 5 s from the view to the popup: the trace shows the size known 17 to 24 ms after the view, but the popup opened only at the next input event (the check's retry press). The anchor's place was read with the view's layout read, which did not run the view again. Next: the anchor read after layout from the measured copy's handler (Tx::read_layout), which runs the view again; a trace line for each view.
- 2026-12-22T17:35Z Remote run 20261222-171310-8b59: on the popup path the handlers now all work through P1: keys (Down, Return), hover (the pointer's row, then Return), a press on a row, Escape, a press on the window (closes, presses nothing), a press on the desktop, the window closing. The trace shows why the popup still waited about 5 s: its size and its anchor were known 22 ms after the view, but the window does not run its view again for a layout, so it opened at the next input. Next run (20261222-173537-f920): the popup opens from the read after the layout itself.
- 2026-12-22T17:45Z Remote run 20261222-173537-f920: the popup now opens about 25 ms after the view asks for it (size and anchor known after the window's next layout, 19 ms; open to placed 6 ms), against 2 to 3 ms for the in-window menu. The check stopped on a trace line without its times (fixed: such a try is not counted). Seen on today's in-window menu under our compositor: a press on the desktop does not close it (os.window.desktop).
- 2026-12-22T17:52Z Remote run 20261222-174549-4b58, both paths on lavapipe under our compositor, 20 tries each:
  - Press to the menu's first frame: in the window median 22.8 ms (18.6 to 227.9); in a popup median 62.3 ms (55.6 to 268.8); difference +39.5 ms, 2.4 frames at 60 Hz. From the view: 2.6 ms against 27.7 ms (the popup waits for the window's next layout for its size, then 6 ms from open to placed).
  - Memory (RSS, warm app, menu open against closed): +0 kB in the window, +896 kB for the popup.
  - Popup path, all pass: opens 20/20, Escape 20/20, keys, hover, press, a press on the window (closes, the button not pressed), a press on the desktop, the window closing with it open. It leaves the window at the bottom (y 524 to 654, window bottom 534).
  - Rows added while open: the popup grew from 130 to 226 pt, but the menu was found closed after; run 20261222-175244-38e1 tells whether the check's press caused it.
  - Today's in-window menu under our compositor does not close on a press on the desktop.
- 2026-12-22T18:06Z Sent t530-blur the popup's hunk for the shared accessor patch (wayland-surface.patch, coordinator #2694): PopupHost::wayland_surface(id), the popup's wl_display and wl_surface while it is open, made inside open before its first commit with a buffer. Not compiled yet: t530-blur's job builds it first.
- 2026-12-22T18:10Z Reported the spike's a to d to the coordinator (agentcom #2727). Remote run 20261222-175244-38e1 agrees with the one before:
  - press to first frame: window 22.4 ms, popup 58.4 ms, +36.0 ms (2.2 frames at 60 Hz) on lavapipe;
  - memory: +0 kB in the window, +960 kB for the popup.
  - The rows step: the popup grows from 130 to 226 pt, then is found closed. Run 20261222-181003-9a34 traces why.
- 2026-12-22T18:10Z The spike's figures, from the agent (our compositor headless, the app on the software GPU painter, one menu at the bottom right of a small window, twenty tries each): every handler works through the popup path (opens, Escape, keys, pointer, a press outside, the window closing with it open), and the menu leaves the window (it ends 120 pt below the window's bottom).
  - Press to the menu's first frame: 22.4 ms in the window, 58.4 ms in a popup, 36 ms more, 2.2 frames at 60 Hz. About 19 ms of it is waiting for the window's next layout before the popup's size and anchor are known. Memory: 0.9 MB more while the menu is open, nothing kept after.
  - Ruled by the coordinator: the path stays behind its switch; before it can be the default, the menu's size comes from the overlay's own layout in the same frame, and the bound is one frame at 60 Hz over the in-window menu, measured on a real GPU. Painting popups on the cpu painter comes next, since the checks run there.
  - Found on the way: today's in-window menu does not close on a press on the desktop under our compositor (T560).
- 2026-12-22T18:11Z Coordinator's rulings on a to d (#2728): a accepted as the popup path's checks; b a fault to name first; c (+36 ms) goes to the owner, P3 required before the default, its design in half a page before P0's code; the bound for the default is one frame on a real GPU. The in-window menu not closing on a desktop press is T560, sent with its line and steps.
- 2026-12-22T18:23Z Remote run 20261222-181003-9a34: the rows step in the window passes (130 to 193 pt, stays open). In a popup it grows 130 to 226 pt; the 'closed' reading was the check's: the window's copy of a popup's menu takes no input and is not in the inspect tree, so is_open was false on that path from the start. Fixed: a popup is judged open from the backend's trace (opened, not closed or dismissed since). Also a name clash in the check stopped both paths after their last step. Run 20261222-182326-69cf has the fixes and the step-by-step timing.
- 2026-12-22T18:31Z Remote run 20261222-182326-69cf: every popup-path check passes, b included. Rows added while it is open: the popup grows from 130 to 226 pt and stays open. The window path's rows step passes too (130 to 193 pt).
  - Steps, medians: press to the view 21.7 ms (window path 18.8); from the view, the window's frame with the measured copy at 1.6 ms, its size read at 20.4 ms (the next frame), opened at 20.7, first frame at 30.5.
  - Press to first frame: window 23.1 ms, popup 52.7 ms, +29.6 ms (1.8 frames at 60 Hz).
  - Only failure: the in-window menu not closing on a desktop press (T560).
- 2026-12-22T18:32Z The popup's menu never closed when its rows changed: the check misjudged it (the window's copy of a popup's menu is not in the inspect tree). A popup is now judged open from the backend's trace; the earlier 'closed' readings on the popup path were empty and are real from this run on, all passing. Press to first frame: 23.1 ms in the window, 52.7 ms as a popup (1.8 frames more). The design for the same-frame size is written (the host lays the content out in the popup's own runtime before asking for the popup) and accepted; it removes the 19 ms wait for the window's next frame, leaving about 12 ms on the software painter.
- 2026-12-22T18:35Z P0 written: kit/patches/rune/proposed/popup-cpu-frames.patch (commit f03f8adc), applied after P1.
  - On Linux with no live GPU, a popup is painted on the CPU into wl_shm buffers, the window's own kind; its runtime set to the CPU renderer; its first buffer committed with the configure's ack.
  - Not compiled yet. Remote run 20261222-183507-59ec builds it and runs the spike on both painters.
- 2026-12-22T18:47Z Remote run 20261222-183507-59ec: P0 compiles (with P1, at pin l), and popups open on the CPU painter. On it every popup-path check passes but the rows step, which read the height too late on a fast painter (fixed in the check).
  - CPU painter: press to first frame, window 4.9 ms, popup 28.2 ms (+23.3 ms, 1.4 frames). The size wait is 17.2 ms of it (P3's subject). Memory +0.3 MB with the popup open.
  - GPU painter (lavapipe), same run: window 22.8 ms, popup 49.1 ms (+26.3 ms, 1.6 frames).
- 2026-12-22T18:48Z The patch that lets a popup be painted on the cpu painter is written and checked (popup-cpu-frames, on the branch): with it the popup path passes every step under the painter the checks use, and fails every step with it off. Press to first frame there: 4.9 ms in the window, 28.2 ms as a popup, of which 17.2 ms is the size wait the next patch removes. The coordinator gathers it with the other renderer patches into one new pin.
- 2026-12-22T18:52Z P3 written: kit/patches/rune/proposed/popup-fitted-open.patch (commit 244cce3d).
  - PopupHost::open_fitted lays the content out in the popup's own runtime, then asks for the popup at that size.
  - The spike opens a new popup in the view that asks for it, with the anchor from the window's last layout.
  - Remote run 20261222-185210-da86 compiles it with P1 and P0 and measures both painters.
- 2026-12-22T19:09Z Remote run 20261222-185210-da86: P3 compiles with P1 and P0. The spike's popup path stopped at once: a trace line I added borrowed the backend's state twice (fixed). The window path's numbers hold on both painters.
- 2026-12-22T19:19Z Remote run 20261222-190922-494d stopped at the part's timing step, before printing: my job script ended on the part's non-zero status. Fixed; run 20261222-191914-2950 does it again.
- 2026-12-22T19:35Z Remote run 20261222-191914-2950, P3 in use (the popup opened in the view that asks for it, at the size its own runtime laid out):
  - lavapipe: press to first frame, window 25.2 ms, popup 26.8 ms: +1.6 ms, 0.1 frame (it was +29.6 ms).
  - CPU painter: window 5.8 ms, popup 9.7 ms: +3.9 ms, 0.24 frame.
  - From the view: opened at 1.4 to 1.8 ms, first frame at 7.6 to 8.1 ms.
  - Memory with the popup open: +1.2 MB on lavapipe, +0.36 MB on the CPU painter.
  - Every check passes on both painters except T560's and the rows step on the CPU painter, which opened the menu late after the desktop press took the window's focus (fixed in the check).
  - The part (470-overlay-surfaces.sh, shard 2) took 35 s.
- 2026-12-22T19:36Z The overlay-surfaces switch also covers macOS now, where the renderer already makes a non-activating child NSPanel. Asked the coordinator how to build on the macOS test VM: there is no toolchain in my reach there, and installing one would be a third-party download.
- 2026-12-22T19:37Z The same-frame size (P3) is written and measured: a menu in its own surface now opens 1.6 ms later than one drawn in the window on the software GPU (it was 29.6 ms), 3.9 ms on the cpu painter. The coordinator read the three popup patches and the surface accessor whole; the fork carries the four as pin-2026-12-22m. The checks are a part in a shard (35 s). Next: the pin's own run, the feature built by default with its switch off, then macOS.
- 2026-12-22T19:38Z The coordinator accepted P3 and put the accessor, P1, P0 and P3 into the renderer's fork at pin-2026-12-22m; the coordinator lands the pin.
  - The spike now always sets a fitted popup's content the ordinary way, so a popup opened under an id open_fitted did not predict still shows its content.
  - Next: remote run 20261222-193802-0466 confirms the rows step. After the pin is on main, the backend's feature goes on by default, with the run-time switch still off.
  - macOS: the native module will come from the workflow's macOS job, on the coordinator's word. No toolchain goes on the VM.
  - C: the small app in a window of its own, with a select and a context menu.
- 2026-12-22T19:43Z Remote run 20261222-193802-0466 (commit 74902df4): the rows step passes on both paths and both painters (130 to 226 pt, open the whole time).
  - The popup's first frame comes +3.5 ms after the in-window menu's on lavapipe and +4.4 ms on the CPU painter.
  - The part passes with exit 0 in 27 s; os.window.desktop is UNJUDGED (T560).
  - 60 PASS. The only FAILs are T560's, in the non-part runs.
  - C: the spike's app gets a select and a context menu with a submenu (b19c744d). The next run checks that the checks still pass with them.
- 2026-12-22T19:48Z Remote run 20261222-194317-5212 (b19c744d): the spike's app with its new select and context menu keeps all 60 checks passing; the part passes in 32 s.
  - Found: a submenu was not yet in the popup path, a limit the spike named. The design's section 7 says a submenu is a popup of its menu's popup.
  - Built it: the backend now knows which overlay one is built inside. One inside a popup's overlay opens in a popup of that popup, with no grab, anchored to its item's place there and sized by its own runtime (P3). The window keeps no copy of it.
  - New checks os.<path>.submenu and os.<path>.submenu-press use the context menu at the window's right edge. Run 20261222-194832-d048.
- 2026-12-22T19:51Z The coordinator's rulings:
  - On the macOS test VM, the check may run with a Node build already in the project's folder there, by its path, only to run.
  - The safe triangle across surfaces is required before the default, with a check that moves through the triangle. It goes after macOS.
- 2026-12-22T19:55Z Remote run 20261222-194832-d048: the nested-popup backend compiles and the old checks still pass. The new submenu checks failed on both paths: the check's right-click sent 'pressed' where the compositor's test button takes 'press', so no context menu opened. Fixed.
  - Once, on the CPU painter, os.surface.desktop failed: the popup stayed open after a press on the desktop. It passed on lavapipe and in the part. Watching it in the next run.
  - Wrote the macOS check, overlay_surfaces_mac.py, with the same steps under the same names. Gave macpointer a right-click and a Command key whose flag rides on the key's own events.
  - Run 20261222-195540-bf79.
- 2026-12-22T19:59Z Remote run 20261222-195540-bf79 never ran: slot 2 of the remote machine was broken by another job. The coordinator holds all new remote jobs until it is repaired. My job script runs no git worktree, gc or prune; it only clones and checks out its own renderer copy.
- 2026-12-22T20:04Z Remote run 20261222-195940-960e (5f3edbfb): on the window path the submenu checks pass, opening flipped inside the window and picking Make Upper Case.
  - On the popup path the context menu stayed in the window: only node-anchored overlays went to popups, and a context menu is placed against a point. Now a point-placed overlay opens in a popup against its stand-in.
  - The popup-path submenu check had passed on the edge menu's place, so it now requires the step's own popups.
  - os.surface.desktop failed again on the CPU painter only (2 of 2 runs today), so the job now keeps that run's popup trace.
  - The coordinator agreed to the macOS check as a step of the workflow's macOS job, in the commit that turns the feature on. UNJUDGED there is a warning with its reason.
  - Run 20261222-200422-11e9.
- 2026-12-22T20:11Z The safe triangle across surfaces needs the window's invisible copy of the menu to go: the copy and the popup report the same items in two frames of reference. Ruled by the coordinator: go ahead on the switched-on path only, with what the copy gave shown by checks (keyboard use, the accessibility tree with each item once in window points, a menu that changes size, the anchor followed, a menu the compositor moved at the screen's edge), and open time and memory measured again. With the switch off nothing changes.
- 2026-12-22T20:14Z The coordinator approved removing the window's copy on the switched-on path, so the safe triangle can work across surfaces.
  - Conditions: with the switch off, nothing changes.
  - With it on, checks show that keys, the inspect and accessibility trees (each item once, with rects in window points), size changes, an anchor that moves with the window, and the compositor's repositioning all still hold.
  - One place converts between frames of reference, with a unit test.
  - P3's figures are measured again.
  - os.<path>.triangle and its opposite are added.
- 2026-12-22T20:25Z Built the copy's removal on the switched-on path:
  - The window keeps only a zero-size watch placed against the anchor. The popup reports its content's size from its own layout.
  - A popup node's pointer points and rects are moved into window points by surface_to_window, the one place that does it, with a unit test. The popup's origin comes from Placed or Repositioned.
  - The context menu's submenu is now its first item, and a Wider button grows its labels.
  - New checks: typeahead, focus-back, triangle, triangle-out, wider, follows.
  - Run 20261222-202513-bbef.
- 2026-12-22T20:25Z The renderer pin with this task's patches (pin-2026-12-22m) is on main as 9fe20931, from run 51151275230 read by the coordinator: every job green on both architectures, the same counts as main, no failure, and its 808 pictures identical to main's byte for byte. Nothing on main uses the new calls yet.
- 2026-12-22T20:26Z With the switch on, a popup menu's items are in no inspect or accessibility tree (they never were: the window's copy was inert), so a screen reader cannot read such a menu. Recorded by the coordinator as a condition of the default, with the safe triangle: the items come into the tree, once and in window points, before the switch can be on by default. The copy is gone on the switched-on path; new checks: type-ahead, focus back, the triangle and its opposite, a menu that widens, a menu that follows a resize.
- 2026-12-22T21:33Z Run 20261222-202513-bbef (commit 7243e4eb, no copy in the window), on the GPU, the CPU painter and the part:
  - Pass on both paths: typeahead, focus-back, keys, hover, press, escape, outside, closing.
  - Fail on the popup path: longer (the popup no longer grows when rows are added), submenu, triangle, triangle-out and wider (the context menu's right-click does not open it), follows.
  - Fail on the window path: wider (the in-window submenu grows 6 pt, the check wants 20).
  - Part: exit 8 in 73 s.
  - The merge of main with pin m is in progress, uncommitted. The feature default and the macOS step are staged in the index.
- 2026-12-22T22:45Z The agent stalled a second time: 70 minutes with nothing written, no command running, and the coordinator's message unable to reach it. The coordinator stopped its turn and resumed it; nothing in its worktree was touched (a merge of main, resolved and not committed, with its own edits on top in 8 files).
  - Its first step on resuming is a written note of where the work stands, so that another agent can take over if it stalls a third time.
- 2026-12-22T22:45Z Where T535 stands (for anyone who picks it up):
  - Built and pushed: 7243e4eb [skip ci]. With the switch on, the window keeps no copy of a popup's overlay. Points and rects go through popups::surface_to_window. New checks: typeahead, focus-back, triangle, triangle-out, wider, follows, tree.
  - Last remote job, 20261222-202513-bbef: the part gave 28 of 36 PASS and exit 8 in 73 s.
  - window path, PASS: opens, escape, inside, keys, typeahead, focus-back, hover, press, outside, longer, submenu, submenu-press, triangle, triangle-out, follows, closing.
  - window path, FAIL: wider (the submenu grew 160 to 166 pt and the check wants more than 20: its labels are too short).
  - surface path, PASS: bound, opens, escape, leaves, keys, typeahead, focus-back, hover, press, outside, desktop, closing.
  - surface path, FAIL: longer (the popup stays 130 pt: the size from its own layout does not reach the reposition).
  - surface path, FAIL: submenu, submenu-press, triangle, triangle-out, wider (the right-click on the window opens no context menu after a popup closed).
  - surface path, FAIL: follows (the menu is not open after the resize).
  - The tree check was not in that commit.
  - The worktree is in a merge of origin/main 1c84921a8 (pin m, T560), not committed.
  - Careful: the INDEX holds the merge plus my unfinished edits. In the WORKING TREE, 7 of these 8 files were set back to the branch's HEAD copy by a command of mine that went wrong; the README holds the merge's resolution. The edits are in the index only:
  - kit/crates/backend-rune/Cargo.toml: overlay-surfaces in default features.
  - .github/workflows/kit.yml: the macOS step os.mac, and the plan's macos list.
  - kit/docs/ci.md: the macOS list and the os.mac paragraph.
  - kit/docs/proposals/overlay-surfaces.md: section 16, what the default waits for (P2 sentence).
  - kit/packages/components/test/overlay_surfaces.py: the os.surface.tree check, the P2 note.
  - kit/packages/components/test/overlay_surfaces_mac.py: exit 1 on failures, 2 for UNJUDGED.
  - kit/packages/components/test/parts/470-overlay-surfaces.sh: the P2 sentence in its header.
  - kit/patches/rune/README.md: the conflict resolved, PIN m in the build lines, the feature bullet generalized.
  - Remains: fix longer, the right-click and follows on the popup path, and wider's labels; then merge main, one remote job, then the default as its own commit.
- 2026-12-22T22:46Z The merge of origin/main 1c84921a8 is committed alone: 9bd5ac97, [skip ci]. It brings pin m with the popup patches, and T560.
  - Then 489d2a8f: the check's tree step, the design's section 16 (what the default waits for, P2 first), and the macOS check's exit codes.
  - Both are pushed. Nothing under .github is pushed.
  - Held, uncommitted, as a patch under the worktree's build/: the feature default (Cargo.toml), the macOS workflow step with the plan's list, and their ci.md lines. They wait for the popup path to pass whole and for the coordinator's answer on the step.
- 2026-12-22T22:49Z Fix and merge, pushed:
  - 5534366a: the window's loop is woken after a popup's new content (set_content) and after a follow that could not run. The cause of longer and of the late context menu: a popup lays new content out only at the window's next poll, so it waited for the next input.
  - The same commit gives the submenu longer wide labels (wider), and traces why an open waits (no-anchor, no-parent, follow deferred).
  - 144b96eb: a merge of origin/main. Conflict in view.rs's focus handler: T560's close on focus loss kept, with no close when the keyboard went to one of the window's own popups (popups::has_popups).
  - Waiting from now on remote run 20261222-224936-4987, in the background. It also measures the native module with and without the feature, and removes its scratch at the end.
- 2026-12-22T22:50Z The held macOS step now times npm ci and the bundle apart: the summary line gives npm ci's seconds on their own, and an npm ci failure prints FAIL os.mac: its app does not build. It stays held as a patch, uncommitted, with the feature default.
- 2026-12-22T22:57Z Run 20261222-224936-4987 (5534366a and the merge): 31 of 36 PASS in the part.
  - Now passing: longer and tree on the popup path.
  - Still failing on the popup path: submenu, submenu-press, triangle, triangle-out, wider, follows. Still failing on the window path: wider.
  - Cause found: a popup opened from inside the window's layout callback was asked for only when the next input came, about 3 s later. The display server then refused its grab (GrabRejected).
  - The window path's wider is capped by the room the window leaves beside its menu (160 to 166 pt), so the check now allows that.
  - Measures: the module is 38,340,736 bytes without the feature and 38,865,152 with it (+524,416 bytes, +1.4%).
  - Popup against window, press to first frame: lavapipe 50.6 against 23.3 ms (+27.3); CPU painter 32.2 against 22.5 ms (+9.7). RSS with the menu open: +1.2 MB on lavapipe, +0.3 MB on the CPU painter.
  - Fix f
  - ollowing (anchors followed at the next poll): run 20261222-225721-5411, waiting in the background.
- 2026-12-22T22:57Z Correction to the entry above: its last line reads "Fix following". Also seen in run 20261222-224936-4987: on lavapipe the press to the view takes 39.1 ms on the popup path against 19.0 in the window (P3's run had them about equal). To be explained once the checks pass.
- 2026-12-22T22:58Z The agent's job on the popup path: 31 of 36 lines pass; the remaining five (submenu, the triangle, the wider menu) have one cause, a popup opened from inside the window's layout, asked for only at the next input and then refused its grab; a fix is under test. The module grows by 524 KB (1.4%).
  - Measured, press to the menu's first frame, popup against in-window: 50.6 against 23.3 ms on the software GPU, 32.2 against 22.5 ms on the CPU painter. The coordinator asked for the cause before the default changes, and for a check that a window truly losing focus still closes its menu while the menu is a popup.
- 2026-12-22T23:06Z Run 20261222-225721-5411: 32 of 36 in the part (exit 6 in 73 s).
  - Window path: wider now passes; every window line passes.
  - Popup path, still failing: submenu, submenu-press, triangle, triangle-out, wider, follows. The context menu's popup is asked for about 3 s after its anchor is known, even when followed at the next poll.
  - Press to view, popup path against window: lavapipe 39.7 against 20.1 ms; CPU painter 19.4 against 19.7.
  - Pushed since: has_popups documented, and the focus-away step (a second app window given the keyboard: the menu closes).
  - The trace also prints the window's focus changes and when a popup is asked for. The check notes its first clicks' times.
  - Waiting from now on remote run 20261222-230556-a9b1, in the background.
- 2026-12-22T23:13Z Run 20261222-230556-a9b1 found the cause of the context menu's late open:
  - The view reuses an unchanged subtree (its memo), so want() is not called again for an overlay inside it. A later view then dropped the context menu from the wanted list before its anchor was known. It opened only at the next view, after the next input, and the display server refused the grab.
  - Fix: an overlay stays wanted while its node is in the tree with its overlay, and a node's popup owner is kept across views.
  - The new focus-away line failed on the popup path: when the keyboard goes from a popup of ours to another app's window, the window gets no focus event. Fix: poll watches the popup losing the keyboard and closes what a press outside would (overlay::window_left).
  - Waiting from now on remote run 20261222-231340-7e67, in the background.
- 2026-12-22T23:19Z Where the press's extra 20 ms on lavapipe comes from (run 20261222-230556-a9b1, the app's focus trace against the check's click times):
  - When the popup takes the keyboard, the window gets focus=false and is drawn whole in its inactive look.
  - After Escape the keyboard does not come back to the window. Our compositor (Smithay's popup grab) gives it back only at the next input.
  - So the next click first sets focus=true (0.1 ms after the click). The window is drawn whole again in its active look, about one lavapipe frame, before the press reaches the view: 34 to 41 ms against 19 to 21 in the window.
  - On the CPU painter the restyle is cheap, so no gap shows there.
  - Cure in the backend: while its popup holds the keyboard, the window keeps its active look, as on macOS. Committed, to run next.
  - Open: the compositor's late return of the keyboard is a desktop/compositor matter; I have not touched it.
- 2026-12-22T23:23Z Run 20261222-231340-7e67: 34 of 38 lines in the part (focus-away and tree included), exit 6 in 67 s.
  - Now passing: the context menu opens with its press (the memo fix), and follows.
  - Failing on the popup path: submenu, submenu-press, triangle, triangle-out, wider. The cause: the nested popup is refused with InvalidPlacement, because the submenu's overlap is a negative gap and the positioner takes none. Fix: the anchor is narrowed instead, with a unit test.
  - Failing: focus-away on the popup path. The keyboard trace was added to see why.
  - Waiting from now on run 20261222-232322-86a2, in the background.
- 2026-12-22T23:29Z Run 20261222-232322-86a2 has been waiting for a remote slot for about 8 minutes (first in line). The wait is still running in the background.
