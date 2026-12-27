---
id: T591
title: Image test: a sandboxed app's launch to a kit app is refused
status: done
owner: os coordinator
area: os
created: 2026-12-23
updated: 2026-12-24T07:32Z
---

## Goal

Asked by the kit coordinator, 2026-12-23, and agreed by the OS coordinator as a task of its area.

An app built on the framework refuses a launch that a sandboxed app sends to its bus name. Whether the caller is sandboxed is read from the caller's process: its mount namespace and root, then /.flatpak-info under its root. Neither kit's build machine nor a hosted runner can make a caller with a mount namespace of its own, so this case is judged nowhere but on the image, where it is the real one.

The smallest example, in one session of the image's test:

- A sandboxed app (the tests' own Flatpak app, granted a session-bus talk to com.rougeos.Files for this test only) calls org.freedesktop.Application.Activate on com.rougeos.Files, at the object path /com/rougeos/Files, with an empty platform-data dictionary.
- It is answered with the D-Bus error com.rougeos.Launch.Sandboxed, whose message is: a sandboxed app cannot launch another app this way; it opens files through the portal.
- No window of Files opens for it, and nothing of the call reaches the app's code.
- The same call from the session itself is taken: an empty reply, and Files' window opens.

The refusal must hold in both states of Files: running, and not running. Not running is the case that matters most: the bus starts Files' unit for the sandboxed caller, the start serves the name with none of the app's code, refuses the call, and then (Files being kept) goes on with no window at the end of its quiet time, or ends if the app is not kept.

It rides with the image pin that holds the first step of T584.

## Done when

- [x] The image's test asserts the sandboxed caller's Activate refused with com.rougeos.Launch.Sandboxed and no window opened, with Files running
- [x] The same with Files not running: its unit is started by the bus, the call is refused, no window opens
- [x] The session's own Activate is taken in the same session
- [x] The kit coordinator is told the run and its lines, so that T584 can close

## Log

- 2026-12-23T02:36Z Coordinator: the desktop's first step of its launch bounds is on main as aaa818af (kit T584 step 1: a launch whose caller cannot be examined in 200 ms is refused as com.rougeos.Launch.Stalled; at most four such examinations at once). This test rides with the pin to that commit or later, which also takes the compositor's menus fix (ef3e554d) and the hardened sound helper (ed7230fc)
- 2026-12-23T02:37Z started
- 2026-12-23T02:37Z Pin agent: started. aaa818af is on origin/main's first-parent history (main at a53cb45e). Worktree build/worktrees/desktop-pin2 on base/desktop-pin2 from origin/main next.
- 2026-12-23T02:38Z Pin agent: aaa818af checked. Its kit part equals kit/t584-serving-bounds at 327376c4, whose kit.yml run 51222974688 passed. Its desktop part equals kit/t583-popup-keyboard at 00b4854c, whose desktop run 51225636591 passed. No later kit, desktop or apps commit on main.
- 2026-12-23T02:39Z Pin agent: the seven refs are set to aaa818af. bst source track gave the same three vendored digests (node-host f981c87e, compositor f917fd48, kit/system 5f501f5b), and no Cargo or npm lock changed in the range. kit/system/README still lists 58 built and 23 others (81). Next: bst show, then a local build of kit/system.bst on aarch64.
- 2026-12-23T02:42Z Pin agent: kit/system.bst is building locally on aarch64 (node-host first, since nothing in the local cache holds it). Meanwhile the test: the TEST ceiling has no talk line for com.rougeos.Files, so the plan is a grant file for the test app inside the VM for that one run, plus --talk-name on the flatpak run line. The ceiling itself is not changed.
- 2026-12-23T02:44Z Pin agent: G10 written in os/tests/integrity.py (t_play, G8's second session), with docs rows in os/docs/ci.md and os/docs/apps.md. Local Python checks pass. Waiting on the local build of node-host and kit/system (the heavy lock), then a check of gdbus's error format in the image's glib.
- 2026-12-23T02:46Z Pin agent: still waiting on the local build of node-host (the native module's cargo build, started 02:40 UTC); kit/system is built after it. The push words will be [integrity:graphics] [lint], and ci-plan show gives the image, products, x86_64 lint and the G1/G3/G6/G7 group.
- 2026-12-23T02:50Z Pin agent: pushed base/desktop-pin2 at 3ed31ce5 (two signed commits: c80e0723, the pin to aaa818af; 3ed31ce5, G10 with docs and the branch on base.yml's push line), words [integrity:graphics] [lint].
  - kit/system.bst built locally on aarch64: 81 vendored, 58 compiled as listed, 1,842,792 bytes, NEEDED libgcc_s, libm, libc, the loader.
  - bst show of the seven elements and oci/test/stack.bst on both architectures.
  - Waiting on base run 51231885539 with os/tools/ci-wait (at most 90 min).
- 2026-12-23T03:00Z Pin agent: waiting on base run 51231885539 (image, lint, graphics group).
- 2026-12-23T03:04Z Coordinator: a note for the pin after this one, from the desktop coordinator: at or after 61507078 (the player family) the helper's lock file gains one package of the desktop's own (a stand-in for its checks, a third workspace member), no outside crate; the 58 built and the vendored set are unchanged, but the lock's digest that our element pins changes, and the element's comment naming one stand-in is then one short. The pin in progress (aaa818af) is before it
- 2026-12-23T03:10Z Pin agent: base run 51231885539 still in progress; waiting.
- 2026-12-23T03:21Z Pin agent: base run 51231885539 still in progress; waiting.
- 2026-12-23T03:22Z Coordinator: a second note for the pin after this one, from the desktop coordinator: at 310bd8ab (kit T584 step 2) an app that is not kept and is started by its unit with no launch at all opens no window and ends with status 0 after its quiet time; a kept app (Files) goes on with no window; and the quiet time of a start whose calls were refused runs from the first refused call. To check at that pin: how the play set's windows are started at sign-in (G7 expects Tasks and the demo to open by themselves) and what G10 records of Files' unit after a refused start
- 2026-12-23T03:26Z Coordinator: a third note for the pin after this one, from the desktop coordinator: at c42f49d1 (T555 step 2) the menu bar reads sound.output and handles the volume keys through the system helper, which the bar starts at its own start and keeps (one more process of the session, about 3.5 MB). To check at that pin: the bar's unit finds the helper and the sound server's tool, the memory test's count of session processes, and a test that a volume key moves the default output's level and the pill shows it
- 2026-12-23T03:29Z Pin agent: base run 51231885539 still in progress; waiting.
- 2026-12-23T03:29Z Pin agent: base run 51231885539 is still in its x86_64 image job after 40 min, building the desktop's elements at the new pin; the products job is waiting on it. Lint and the graphics group come after.
- 2026-12-23T03:32Z Coordinator: a fourth note for the pin after this one, from the desktop coordinator: at 3cc024bd (T530) the compositor offers every client one more protocol global, the material (blur behind a window), with bounds each frame and a self-turn-off after three failing frames; one accepted limit, an app with a material can tell from frame timing when something behind it changes. Asked of the desktop coordinator: whether a sandboxed client is offered it before the owner has ruled (D184). To check at that pin: the global in what a sandboxed client sees, and the bounds in the graphics test
- 2026-12-23T03:33Z Coordinator: the desktop coordinator's answer on the material: the question for sandboxed apps is in the owner's inbox on its task T609, and the compositor cannot tell a sandboxed client apart today (no security-context protocol), so until T609 every global is offered to every client. T609 builds that; its base side is expected to be a test only (Flatpak asks the compositor for the app's own socket by itself when the global is there; not yet seen against ours). Asked of the desktop coordinator: the list of every global offered today with its rule. The pin is not held and the blur stays on
- 2026-12-23T03:36Z Pin agent: run 51231885539: the x86_64 image job passed; integrity graphics and the products job are running.
- 2026-12-23T03:45Z Pin agent: run 51231885539: the products job passed; integrity graphics and the x86_64 lint are running.
- 2026-12-23T03:54Z Pin agent: run 51231885539: the x86_64 lint passed; integrity graphics is still running.
- 2026-12-23T03:58Z Pin agent: run 51231885539 (65 min) passed image, products, x86_64 lint, and G1 to G9. G10 passed every check but one.
  - Files running: the sandboxed Activate got exactly 'Error: GDBus.Error:com.rougeos.Launch.Sandboxed: a sandboxed app cannot launch another app this way; it opens files through the portal' (gdbus exit 1). No window for 10 s. Same MainPID 3867, NRestarts 0.
  - Files stopped: the same error. The bus started the unit (new MainPID 5589, owning the name). No window for 10 s.
  - That start was still active and running at 15 s after the refusal, and inactive (dead, Result=success) at 75 s.
  - Files' journal shows two refusal lines. Each caller is the proxy in app.slice/app-flatpak-com.rougeos.test.Wayland-<n>.scope.
  - The session's Activate: busctl exit 0 and one window (MainPID 6078). The failed check was my parse of the empty reply (rcrun prints rc=0 with no line after).
  - Fixed in bb744800 (test code only, with G10's measured 100 s in os/docs/ci.md), pushed with [integrity:graphics].
- 2026-12-23T04:07Z Pin agent: waiting on base run 51242477122 ([integrity:graphics], bb744800).
- 2026-12-23T04:16Z Pin agent: still waiting on base run 51242477122.
- 2026-12-23T04:25Z Pin agent: run 51242477122: image passed (from cache); integrity graphics is running.
- 2026-12-23T04:33Z Pin agent: still waiting on run 51242477122's graphics group.
- 2026-12-23T04:37Z Pin agent: base run 51242477122 ([integrity:graphics], bb744800) is green: G1 to G10 PASS, graphics job 20.0 min, G10 99 s.
  - Files running and Files stopped: both refused with 'Error: GDBus.Error:com.rougeos.Launch.Sandboxed: a sandboxed app cannot launch another app this way; it opens files through the portal', and no window.
  - The bus-started unit (MainPID 6143) was active at 15 s and inactive (dead, Result=success) at 75 s.
  - The session's Activate: an empty reply and one window.
  - The earlier run 51231885539 passed the image, products and x86_64 lint at this pin.
  - Not done: a final full run, and telling the kit coordinator (the coordinator's call).
- 2026-12-23T04:38Z Coordinator: the agent's report is read, with the three commits and G10's code whole. Base run 51242477122 on base/desktop-pin2: G1 to G10 green at the pin aaa818af; G10's lines sent to the desktop coordinator (this task's fourth item). The grant file the test writes is ruled fine: the ceiling's own mechanism for a grant by the system, root's, on the test machine for one run; the ceiling's file is not changed. Recorded by the test and passed on: a Files that the bus starts for a refused call is inactive 75 s later at this pin. The merge waits for one combined full run with T265's branch. The agent goes on with the first aarch64 reading of G7 to G10 in the Mac's VM (T519)
- 2026-12-23T04:38Z checked: The image's test asserts the sandboxed caller's Activate refused with com.rougeos.Launch.Sandboxed and no window opened, with Files running
- 2026-12-23T04:38Z checked: The same with Files not running: its unit is started by the bus, the call is refused, no window opens
- 2026-12-23T04:38Z checked: The session's own Activate is taken in the same session
- 2026-12-23T04:38Z checked: The kit coordinator is told the run and its lines, so that T584 can close
- 2026-12-23T04:41Z Pin agent: still waiting on run 51242477122's graphics group.
- 2026-12-23T05:03Z Coordinator: on the combined branch base/next-1223 with T265's second stage and the Mac VM tool; full run 51252427430. For the pin after this one, a fifth note from the desktop coordinator: at ed451b36 the bar names Files by its name and reads each shipped app's id from the app's own declaration; nothing an image check sees changes
- 2026-12-23T06:03Z Coordinator: the next pin after aaa818af is named by the desktop coordinator: 96c35739, with the framework's 'first-commit' and 'first-frame' trace lines (printed only with KIT_TRACE_LAUNCH set), beside ed451b36 and 5e019449 noted before. It moves after the combined run lands; then G8 prints the lines and Files' cold first frame is read on the lab PC
- 2026-12-23T06:05Z Coordinator: the combined run 51252427430 is read: green on every job in 60.5 min (graphics: 10 results, 0 failed; going back's part B: 7 results, 0 failed). The pin aaa818af lands on main as its own merge (e06afbdd), on a tree whose image inputs are those of the run
- 2026-12-23T13:30Z done
- 2026-12-24T07:32Z Seen on the test PC (desktop b6fe0bf4): a launch of Files by a program that ends at once (gio launch) is refused, since its process can no longer be read. A caller that waits for the answer gets through. Told to the kit coordinator.
