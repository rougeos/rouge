---
id: T591
title: Image test: a sandboxed app's launch to a kit app is refused
status: in-progress
owner: os coordinator
area: os
created: 2026-12-23
updated: 2026-12-23T02:50Z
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

- [ ] The image's test asserts the sandboxed caller's Activate refused with com.rougeos.Launch.Sandboxed and no window opened, with Files running
- [ ] The same with Files not running: its unit is started by the bus, the call is refused, no window opens
- [ ] The session's own Activate is taken in the same session
- [ ] The kit coordinator is told the run and its lines, so that T584 can close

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
