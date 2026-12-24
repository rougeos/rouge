---
id: T624
title: macOS: menus as the system's own menus (a trial)
status: done
owner: t535-overlay-surfaces
area: kit
created: 2026-12-23
updated: 2026-12-23T16:32Z
preview: page Mac menus: three ways
---

## Goal

The owner, 2026-12-22, on the two faults of our own popup menus on macOS (T621): "If macOS support is so annoying, could we use native menus on mac? They're close enough that they should be compatible no?"

Read by the coordinator: they are compatible. A menu of ours is plain data (a label, an icon, a shortcut, disabled, checked, destructive, a submenu, separators, group labels), and the renderer already has a native popup menu on macOS with the same parts, placed over an item as a pop-up button does.

A trial, behind a switch: on macOS, a menu, a context menu and a select's list are shown as the system's own menu. Linux keeps our drawn menus, which are the product's; the canvas on the Mac keeps them too, since that is where the owner judges their design.

## Choice

You were right: the Mac's menus do have icons and red items. Our first trial had left them out, and what we told you was wrong. They work now, with our icons, red for Delete, and the width and gap of our own menus. Open Preview shows the new pictures.

When our apps run on a Mac, whose menus should they use?

The Mac's own are better in three things. Command-W works while a menu is open. A press on the desktop no longer moves your windows aside. Keys and typing are exactly the Mac's.

What you give up is our look there: the rows, the text and the blue highlight are the Mac's.

On our own desktop nothing changes: menus stay ours.

1. The Mac's own menus, on a Mac
2. Ours, able to leave the window
3. Ours, inside the window, as today

Lean: 1

## Answer

- 2026-12-23T14:02Z option 1: The Mac's own menus, on a Mac

## Thread

- 2026-12-23T11:10Z agent: You are right, and the question was wrong. Mac menus do support icons, and an item's text can be red.
  - Our trial lost both because the layer that opens the Mac's menus for us does not pass them on yet. I had taken a limit of our trial for a limit of the Mac.
  - We are adding icons, red, the right width and the gap under the button. Then you get new pictures and a corrected question. What you would really give up is only our own design of the menu: its rows, text and spacing.

## Done when

- [x] A table: each field of a menu entry and each kind of menu (menu, context menu, menu bar menu, select), what it becomes natively, and what has no native form (our icons as images, a group's label, anything with a custom row)
- [x] Behind a switch, on macOS: Menu, ContextMenu and Select open the system's menu; a chosen item arrives as the same event as today; the canvas keeps the drawn menus
- [x] Judged on the hosted macOS job: opens, chooses, a submenu, the press outside is consumed, a Command chord with the menu open; the two faults of T621 gone on this path
- [x] The owner is asked, with pictures of both, whether macOS takes native menus by default; a decision record follows the answer; T621 is then closed or kept for what is not a menu

## Log

- 2026-12-23T05:38Z started
- 2026-12-23T05:38Z Started from the coordinator's word (#3704), before any code. I read our menu data (menu-entry.ts, menuList.tsx, menu.tsx, contextMenu.tsx, select.tsx) and the renderer's native pop-up menu at our pin (rune-el popup_menu, rune-shell popup_menu/macos.rs, rune-objc NSMenu). The table of the first item goes to the coordinator now.
- 2026-12-23T05:39Z Sent the coordinator the table and where the switch goes (agentcom #3704 reply).
  - Each entry field maps natively, but for: icons (no form at the pin), group labels (no form at the pin), destructive (drawn plain on macOS).
  - Menu, ContextMenu and Select map; menu bar menus are not on this path.
  - The switch: MenuList hands the entries as data through a new core protocol message, and only kit-backend-rune turns it into the renderer's native menu, under KIT_SYSTEM_MENUS=1 on macOS.
  - Waiting on the coordinator for icons, groups and alignment.
- 2026-12-23T05:43Z The agent's table, read by the coordinator. What maps as it is: an item's value, label, disabled, checked, shortcut (shown, registers nothing), a submenu, a separator; a context menu at the press; a select with its chosen item placed over the trigger, as a pop-up button does.
  - No native form at the renderer's pin: our icons (it takes a system symbol's name only), a group's label, a destructive item's red, a menu aligned to its trigger's center or end, a select's sizes (the system has one row height).
  - Not part of this: the menu bar (on macOS an app's menu bar is the system's main menu, another piece), popovers, tooltips, anything with custom content, and the canvas's previews, which keep the drawn menus.
  - It brings the system's material, keys, type-ahead and VoiceOver for menus.
  - For the trial: icons dropped and a group's label as a disabled item, both shown to the owner beside our own; the two faults of T621 judged on the hosted job, not assumed.
- 2026-12-23T05:45Z The coordinator ruled on the trial (#3721): icons dropped, a group's label as a disabled item, start alignment only, no renderer patch.
  - Sent where the switch goes: one backend file, system_menus.rs, under KIT_SYSTEM_MENUS=1 on macOS; a protocol message; only menuList.tsx changes.
  - Pictures: the hosted job's helper captures our own process's windows only, with the test VM as the fallback.
  - The patches a real version would want, with a size each.
  - Building waits for T535's run to be read.
- 2026-12-23T05:49Z Wrote the proposal kit/docs/proposals/system-menus.md on branch kit/t624-system-menus (from kit/t535-built-in).
  - It covers the table, where the switch is, the check, and the pictures.
  - It also says what the system's tracking loop means for our frames and timers: by the renderer's source, its observers in the common modes keep redraws, ticks and wakes going; the check measures it.
  - Code waits for T535's run to be read.
- 2026-12-23T05:49Z The proposal 16cac065b is sent to the coordinator; code waits for T535's run to be read.
- 2026-12-23T06:29Z Code still waits for the coordinator's word that the train has landed; its run is in progress. The branch kit/t624-system-menus holds the proposal only (16cac065b).
- 2026-12-23T06:53Z The train landed (074ec8af). Merging main into kit/t624-system-menus, then the macOS check's reveal, the protocol message and the backend file.
- 2026-12-23T07:04Z The trial is written and pushed (63292d1e5, no workflow run): the protocol message, the backend file, menuList, the macOS check's system path and its pictures.
  - Found while writing: the hook that dismisses the renderer's own menus would have taken ours too, so it is left out while the switch is on. A text field's own right-click menu is then the system's as well.
  - Found while writing: the system's menu takes a held press from its trigger, which our menus read as canceled and closed. Fixed inside the library.
  - The press on the desktop is now the check's last group, each in an app of its own, and one unjudged group no longer stops the others.
  - The Linux side (types, unit tests, menus and popups drawn as before) waits for a place on the remote build machine.
- 2026-12-23T07:04Z Waiting on the remote build machine: run 20261223-070442-dbdf, about the ninth in line when submitted. Reading my own code again meanwhile.
- 2026-12-23T07:17Z The Linux side, remote run 20261223-070442-dbdf at 63292d1e5:
  - passed: the type check, kit-core's tests, the backend's 2 tests of how a menu is built, the React package's 37 tests, and this change's own tests of what Menu, ContextMenu and Select ask for (fake host).
  - passed: the parts menus, menubar, focus-dismiss and overlay-surfaces, 116 PASS and no FAIL; and overlay-surfaces with KIT_SYSTEM_MENUS=1, which Linux ignores, 44 PASS.
  - not judged: 2 of the components package's 67 tests, which need the native module; the job ran them before building it.
  - not seen anywhere yet: macOS. Its code, its two Swift helpers and its check have not been compiled or run there. The hosted run is asked of the coordinator.
- 2026-12-23T07:18Z Asked the coordinator for the hosted run at 63292d1e5, and for a word on a text field's right-click menu becoming the system's while the switch is on. Nothing is pushed to the branch until that run is read.
- 2026-12-23T07:18Z The coordinator started the hosted run on 63292d1e5, its macOS job alone; the full run comes once that is green. Waiting for it from now.
  - Ruled: a text field's right-click menu being the system's is fine for the trial, to be counted as a gain or a loss in the verdict.
  - The Caps Lock pill's known mark (T577) stays: it comes and goes with the machine's load.
  - The pictures go to the coordinator once I have looked at them.
- 2026-12-23T07:49Z Hosted run 51274582400 (63292d1e5) failed for two reasons, both mine; neither says anything about the system's menus.
  - macOS, every group 'timed out': no press was ever posted. The first call of each app (idle) timed out after 10 s, the inspect socket's path being too long. The check now names its sockets window-steps, system-pictures and so on; in the runner's temporary folder our socket's path is about 99 to 102 bytes, and the renderer's, 9 longer, about 108 to 111, over macOS's limit of 103. The old names came to 102 and 103. The renderer binds a longer path through an alias and says nothing; our connect refuses it at once and was tried again for 10 s, as long as the check waits.
  - The lengths are computed from the source and the usual form of that folder, not read from the run. Each app's log agrees: about 10 s between its first frame and the next app's start.
  - npm-test in the components package: MenuList asks the native module, while it renders, whether the system shows menus. Two tests of pressable.test.mjs render a menu with no module, and failed. I had seen the same two failures on the remote machine and put them down to my script's order; that was wrong.
- 2026-12-23T07:51Z Both causes fixed on kit/t624-system-menus at 9c9f0d75a, main merged in.
  - A menu rendered with no window behind it is told that the system shows none, and loads nothing.
  - The macOS check keeps its sockets in kit/build, which gives short relative paths, and refuses a path that is too long. The backend says at once, with the length, that the renderer's socket path is over the limit. A failed start now stops its app; in the failed run the apps were left open, one after the other.
  - If an open menu takes neither a posted Escape nor a posted press outside it, the group is UNJUDGED with that reason.
  - Waiting for remote run 20261223-075049-0549: npm test as the workflow runs it, with no native module; the module; the Linux parts; the socket's limit reproduced on Linux. No hosted run asked for.
- 2026-12-23T07:52Z The coordinator asked that the guard on the path's length stay general: kitapp.inspect_path now holds it, with macOS's limit on macOS, and the four macOS checks that start an app use it, as the Linux ones do (pushed, [skip ci]).
  - The remote run 20261223-075049-0549 is at the commit before this one, place 9 of 9 in the line; the change to the checks' shared file is not verified by it, only compiled.
- 2026-12-23T08:20Z Remote run 20261223-075049-0549 on 9c9f0d75a is read: not green (exit 1).
  - Good: tsc; cargo tests of kit-core; the backend's 2 tests; the four Linux parts 116 PASS, 0 FAIL; overlay-surfaces with the switch on 44 PASS. FIXED menubar.caps-lock-pill.on-time came again (T577, its mark stays).
  - npm test failed, now in the Files app and no longer in components. The cause is not known: my job deleted the output. That job also used the packages left in its slot, where the workflow installs them anew.
  - The socket's limit was not reproduced: my script was named socket.py and hid Python's own module.
  - Main merged in, addd1abe1. Remote run 20261223-082048-60d4 is queued on it: the Files tests before and after a clean npm ci with their output kept, npm test whole, the Linux parts, the socket's limit.
- 2026-12-23T08:45Z Remote run 20261223-082048-60d4 on addd1abe1 (main merged in) is read. The branch is ready for its second macOS run.
  - npm test: every workspace passes (components 67 of 67 with no native module, by the counts), but for one Files test, 'Linux byte names retain selection...'. It fails the same before and after a clean npm ci: the remote machine's folder is a Mac-backed mount that makes one of two undecodable names (kit/docs/remote.md; T530's log has it failing on main there too). It passes on the hosted runs, the failed 51274582400 included.
  - The rest: tsc, kit-core's tests and the backend's 2 pass; the four Linux parts 116 PASS, 0 FAIL; overlay-surfaces with the switch on 44 PASS.
  - The socket's limit reproduced on Linux, where it is 107: with the renderer's path at 107 bytes the app answers; at 109 it is refused at once with its length. Before the fix the same refusal was tried again for 10 s (read in the source, not run).
  - Still unmeasured: everything about the system's menus on macOS.
- 2026-12-23T08:45Z The build machine's run on addd1abe1 passes: 116 checks in the four Linux parts, and 44 with the Mac's own menus switched on. The coordinator started the macOS run.
- 2026-12-23T08:58Z Hosted run 51289986829 on addd1abe1, the macOS job read: 36 PASS, 1 FAIL, 1 KNOWN (T621), 0 UNJUDGED. The hosted machine does take posted input inside the system's open menu, so the test VM is not needed for that. The socket's path was the cause of the first run's timeouts.
  - Measured with the system's menus, all PASS: opens past the window's edge; Escape; keys; typing a letter; a press; press, drag and release; the press outside is consumed; a press on the desktop is consumed too and does not reveal it; the select opens over its button, the chosen item checked; Command-W closes the window with the menu open. The app's timer and frames go on (19.1 a second closed, 19.5 open). Command-C with Copy in the open menu picks Copy.
  - FAIL os.system.submenu is the check's: with the pointer on the first item, the system had already opened the submenu, and the check took the front window for the menu. The submenu opens; a pick from it is not proven yet.
  - Pictures, 18, looked at. Light: whole and as expected. The system's menus stay light in the app's dark look, because the check forces the look inside our app and the system stays light; so the dark pictures of that path are not what a person in dark mode sees. The context pictures of the system's path and of the popups' path show no submenu.
  - On the popups' path that is T535's fault, seen live: the trace has the pointer's submenu replaced on Right, and the new one 'no-anchor', never opened.
  - Also seen, not from this branch: a square blue focus ring around our own context menu after a key. Its list takes the focus and does not turn the renderer's default ring off.
- 2026-12-23T09:02Z The three losses of the system's menus (look, width, 5 points over the button), read in Apple's public pages and the renderer's source: AppKit can do all three (an appearance on the menu, a minimum width, the place it is given), but the menu object is the renderer's and nothing of ours reaches it.
  - The coordinator's ruling (#4641): no renderer patch before the owner has said whether the Mac takes the system's menus. The note says what one small patch would fix; the one macOS job goes now, for the submenu and the pictures.
- 2026-12-23T09:03Z 98df0b32b, not pushed yet: the note begins with the verdict so far (the two T621 faults gone first; what one patch of about 30 lines would fix; what stays lost). The check takes every picture even when one submenu is missing.
  - Corrected: a light menu on a dark app is met by nobody today. Only our tests and the canvas can give an app a look of its own; an app and the system's menu both follow the system.
  - Waiting for behaviour-2 of run 51289986829, then the one macOS job.
- 2026-12-23T09:10Z Run 51289986829 has ended: every job passed but the macOS one, whose one FAIL (os.system.submenu) is the check's own fault, fixed in 615a164e1.
  - 98df0b32b is pushed and its one macOS run started: 51294537311. It should prove a pick from a submenu and give the submenu and dark pictures.
- 2026-12-23T09:16Z Corrected: with the system's menu open, a press on the desktop closes the menu and leaves the windows where they are, but Finder comes to the front (run 51289986829, os.system.desktop). I had written that it only closes the menu. So of T621's two faults one is gone (Command-W) and one improved. One run so far; 51294537311 gives the second reading.
- 2026-12-23T09:22Z macOS job of run 51294537311 (98df0b32b): 37 PASS, 0 FAIL, 0 UNJUDGED, 1 KNOWN (os.surface.closing, T621).
  - A pick from the system's submenu is proven. The press on the desktop reads as before: the menu closes, the windows stay, Finder comes to the front.
  - The nine light pictures are right. The system's three dark ones are not: a light menu on a dark app; AppKit's menus did not follow the dark argument given to the app's process.
  - Asked the coordinator between giving the application the look in our backend (about 15 lines, no renderer patch) and setting the hosted machine to dark.
- 2026-12-23T09:30Z The coordinator's ruling (#4704): the light sheet is enough for the owner's question, no more macOS job. The application's look set by our backend goes in only if the owner takes the system's menus, with the width and the gap. The branch stays unlanded until the answer.
  - The note is brought up to the second run, locally; pushed when run 51294537311 has ended.
- 2026-12-23T09:33Z preview: page Mac menus: three ways
- 2026-12-23T09:33Z asked: Should our apps use the Mac's own menus when they run on a Mac? You suggested it on 2026-12-22. It now works behind a switch, and Open Preview shows our menus and the Mac's side by side. Better with the Mac's own: (a) Command-W works while a menu is open, and a press on the desktop no longer moves your windows aside. These are the two faults ours have there. (b) Menus leave the window at its edges, and keys and typing to find an item are the Mac's own. Lost with them: (c) Icons in menu items, red for a destructive one, and our own design of the menu. The width and the gap under the button also differ in the pictures. A small fix brings both back, and I would make it before turning this on. Our own desktop keeps our menus either way, and so does the canvas, where you judge their design. (1: Yes: the Mac's own menus on a Mac, once the width and the gap are fixed (my pick); 2: No: keep our design on the Mac, in a surface of its own, and go on with its two faults; 3: Not now: leave the Mac's menus inside the window as they are today)
- 2026-12-23T09:35Z Run 51294537311 (98df0b32b) passed whole: every arm64 job and macOS. The note's update is pushed, 2b9d35cfd, [skip ci]. The branch waits for the owner's answer.
- 2026-12-23T11:07Z answered: Are you SURE that mac menus don't support icons and red? Because I definitely see that in mac apps.
- 2026-12-23T11:09Z The owner is right, and the question put to them was wrong on this point: Mac menus do support icons and red. The mistake is the agent's, from its own note.
  - Read in AppKit's public header (NSMenuItem.h): an item takes an image, and its title can carry a color. From macOS 27 the system typically hides these images unless the app asks for them to be shown.
  - What is missing is in our trial. The renderer passes only the system's own symbols by name, so our icons were dropped, and it ignores the destructive mark on macOS.
  - Estimates from reading, nothing written: our icons about 100 to 150 lines in the renderer, red about 20, and a field for each in the protocol.
  - Not seen yet: how either looks in an open menu, and the red on the highlighted row.
  - The note is corrected on kit/t624-system-menus (a3d6b9717, [skip ci]). The question needs new words; sent to the coordinator.
- 2026-12-23T11:10Z blocked: the renderer's patch for icons, red, width and gap in the Mac's own menus, then new pictures; after that the question goes back to the owner
- 2026-12-23T11:10Z The coordinator lifted the ruling of no patch before the owner's answer (#5084). One patch of the renderer, for the owner's new pictures: our icons as template images, red for a destructive item, the menu's width, the gap under the button.
  - Then one compile on the owner's Mac behind the module's lock, and one hosted macOS job, both on the coordinator's word.
- 2026-12-23T11:15Z Looked at on the macOS test VM (macOS 27.0.1), with a small system menu made by a script, light and dark. No code of ours was in it.
  - A menu item takes an image, and the system colors a template image itself: white on the highlighted row, gray when disabled.
  - A red title keeps its red on the highlighted row, where it is hard to read on the blue. AppKit tells the menu's delegate before it highlights a row. Turning the title and the icon white there works, light and dark.
  - A disabled item with a red title turns pale red, not gray. So a disabled destructive item stays plain.
  - A colored title loses the menu's font unless the font is given with it.
  - An empty menu is 10 points tall, twice the 5 points that covered the button in the hosted run. So the gap can be worked out from the system's own number.
- 2026-12-23T11:23Z The patch and our side of it are written and pushed on kit/t624-system-menus (12c4b05cd, [skip ci]); nothing is compiled yet.
  - The patch, kit/patches/rune/proposed/popup-menu-items.patch, on the pin 0a1cf38f6: icons as template images, red that turns white on the highlighted row, a least width, a gap. It applies before and after T593's, checked both ways.
  - The protocol says what an item is (its drawing, that it is destructive) and the menu's width, gap and icon size. No name of the system's is in it.
  - The macOS check has a new line, os.system.place (the gap and the width), and pictures of the destructive row highlighted.
  - The branch needs the patch: it does not compile against main's pin.
  - Remote job 20261223-112344-7330 queued: the tests, a Linux build with the patch, and the parts beside it.
- 2026-12-23T11:31Z Remote job 20261223-112344-7330 on 12c4b05cd, built with the patch.
  - PASS: the packages' tests, the core's, the backend's of the menu's build, 91 check lines of the parts.
  - The patch's macOS code type checks, from the Linux machine: cargo check of the renderer's shell crate for the Mac. So the one compile on the Mac should not be spent on errors of spelling.
  - FAIL os.window.wider, my test app's fault: the icons made the context menu wider, so our in-window submenu had no room beside it to grow. The icons and the destructive items are now behind a button that only the macOS pictures press. To be run again.
  - The type check failed on the build machine only: it sees one file of main's under two paths. It passes in the worktree.
- 2026-12-23T12:01Z The branch is ready for the Mac: 9f453a865, with main merged in, [skip ci].
  - Remote job 20261223-114529-4f90 on 8aabfa8ed, with the patch built in: the parts menus and overlay-surfaces give 92 PASS and no failure. os.window.wider passes again.
  - The merge with main is not run yet (conflicts in changes.md and the macOS check, both sides kept).
  - Proposed to the coordinator: skip the compile on the owner's Mac, since the macOS code type checks from Linux, and go to the hosted macOS job for the pictures. It needs a pinned branch, and the coordinator's word.
- 2026-12-23T12:02Z The coordinator agreed: no compile on the owner's Mac (#5454). The patch is on the fork's work branch popup-menu-items (5156ecd77), and kit/t624-pinned is 9f453a865 with that pin. Its hosted run with the macOS job is started: 51327238859. The pictures go to the coordinator first, light and dark.
- 2026-12-23T12:15Z Hosted run 51327238859 (kit/t624-pinned, the patch pinned): the macOS job passes. The menus' check has no FAIL and no UNJUDGED line, and one KNOWN (os.surface.closing, T621).
  - Measured: the system's menu opens 2 points under its button and is 160 points wide, as ours.
  - Seen in the pictures, light: our icons, Delete in red, white on the highlighted row, a disabled Delete All in gray.
  - In the dark pictures the system's menu is light, since the app's look is not given to the system (the coordinator's ruling).
  - Not seen: our app on macOS 27, whose menus look different. The hosted machine runs macOS 15.
  - The pictures and new words for the question are with the coordinator. The run's Linux tests are still going.
- 2026-12-23T12:17Z unblocked
- 2026-12-23T12:17Z asked: You were right: the Mac's menus do have icons and red items. Our first trial had left them out, and what we told you was wrong. They work now, with our icons, red for Delete, and the width and gap of our own menus. Open Preview shows the new pictures. When our apps run on a Mac, whose menus should they use? The Mac's own are better in three things. Command-W works while a menu is open. A press on the desktop no longer moves your windows aside. Keys and typing are exactly the Mac's. What you give up is our look there: the rows, the text and the blue highlight are the Mac's. On our own desktop nothing changes: menus stay ours. (1: The Mac's own menus, on a Mac; 2: Ours, able to leave the window; 3: Ours, inside the window, as today)
- 2026-12-23T12:17Z The coordinator looked at every picture, updated the page and asked the owner again: the Mac's own menus, ours able to leave the window, or ours inside it (#5585). Nothing more is done here until the answer. The patch goes into the renderer's pin only if the answer is the Mac's own.
- 2026-12-23T12:53Z Hosted run 51327238859 (kit/t624-pinned, 19d9c9550) has ended and passed whole: every arm64 job, macOS, and every x86_64 job. So the branch with the patch pinned is green on both architectures. Only the note changed on the branch since (b67efb1de).
- 2026-12-23T14:02Z answered: option 1 (The Mac's own menus, on a Mac)
- 2026-12-23T14:02Z The owner chose the Mac's own menus on a Mac (option 1, 2026-12-23T14:02Z). Started: the app's look given to the system by our backend, the switch on by default on macOS, the canvas keeping our drawn menus, then the check and the documents.
- 2026-12-23T14:04Z The owner's answer is D231 on main. The renderer's patch goes into the next shared pin, with T668, T593, T684 and T766.
- 2026-12-23T14:07Z The default and the look are written (kit/t624-system-menus, fdcc11e61, main merged in; not compiled yet, the remote job follows T683's):
  - On macOS an app's menus, context menus and selects are the system's own unless KIT_SYSTEM_MENUS=0. Linux as before.
  - The canvas sets that switch for itself, so it shows our menus on a Mac too.
  - The app's look goes to the whole application by the renderer's own call (AppHandle::set_color_scheme), one line and no AppKit code of ours; the inspect interface's appearance now does the same as the app's.
  - The macOS check runs the system path with no switch, which proves the default, and has a judged line, os.system.look: the menu light in a light app, dark in a dark one.
  - Found: with the default on, a right-click in a text field opens the system's menu too, with the renderer's English names (Cut, Copy, Paste). The renderer has a hook for the app's own names; not written.
  - <Menu align="end"> opens at the start on a Mac. No app of ours uses it; one prototype does, on Linux.
- 2026-12-23T14:14Z The coordinator's ruling (#6345): a text field's own menu gets the app's words now, as part of T624. Written:
  - There was no field menu of ours on Linux to take them from (Linux dismisses the renderer's), so they are the same messages as the standard commands' titles: Cut, Copy, Paste; and for a misspelled word Learn Spelling, No Guesses Found.
  - They go with the language request, before the first commit and at each change of language; the backend gives them to the renderer's hook.
  - <Menu align> says in its own documentation that a Mac's menu always opens at the start.
  - Type check passes; the remote job (unit tests, clippy, the parts) is started.
- 2026-12-23T14:51Z Hosted run 51353066209 (ab4735934: this branch at 8dd157a0b, with the renderer's commit for the menu items) read:
  - macOS 15: 41 PASS, 0 FAIL, 0 UNJUDGED, 1 KNOWN (T621). The menus are the system's with no switch set; os.system.look passes (lightness 0.90 in the light app, 0.22 in the dark one). The dark pictures looked at: icons, red, white on the highlighted row, gray when disabled.
  - unit-pictures is red by T624's fault: its stage cargo-test does not compile. Main gave Glyph a field, faint (T676), and the menus' test in kit-core builds a Glyph without it. The other stages of that job pass. The same line was in the backend's test.
  - Fixed in 2fe1a3f94, both tests; only test code. Main merged in, c0492cf7b, pushed; type check only so far.
  - Remote job 20261223-141447-9b72 runs since 14:50Z on the head before the fix, so its kit-core test fails the same way, and the backend's test will. Its parts and the field menu's words still count. A small job for the two tests follows it.
  - The field menu's words have not been in a hosted run yet.
- 2026-12-23T14:58Z Remote job 20261223-141447-9b72 (84e9ce7a0, before the fix of the two tests) has ended:
  - Good: the module with the renderer's patch builds with the field menu's words; the tests of packages/components (104) and packages/react (86) pass; the eight parts on Linux, 272 PASS, no FAIL, KNOWN or UNJUDGED (menus, overlay-surfaces, shell-appearance, material, menu-ring, truncate-fade, caret, drawn-on).
  - Failed as expected: kit-core's and the backend's tests do not compile there (Glyph's new field), fixed in 2fe1a3f94.
  - No verdict: clippy is not installed for the framework's toolchain, and the framework's checks do not use it. FAIL tsc is the build machine's known false error on DecodedImage's two paths; the hosted type check passed.
  - The small job for the two tests is started on c0492cf7b: 20261223-145833-258e.
- 2026-12-23T15:24Z The head for the shared renderer pin is c0492cf7b on kit/t624-system-menus.
  - Its two unit tests pass on Linux now that they build the glyph as main has it: all of kit-core's tests, and the backend's 4 on the system menus.
  - The backend was compiled there against main's renderer plus the menu items' patch.
  - Not proven: no hosted macOS run has had the field menu's words yet, and clippy gave no verdict (it is not installed on the build machine).
- 2026-12-23T16:32Z checked: A table: each field of a menu entry and each kind of menu (menu, context menu, menu bar menu, select), what it becomes natively, and what has no native form (our icons as images, a group's label, anything with a custom row)
- 2026-12-23T16:32Z checked: Behind a switch, on macOS: Menu, ContextMenu and Select open the system's menu; a chosen item arrives as the same event as today; the canvas keeps the drawn menus
- 2026-12-23T16:32Z checked: Judged on the hosted macOS job: opens, chooses, a submenu, the press outside is consumed, a Command chord with the menu open; the two faults of T621 gone on this path
- 2026-12-23T16:32Z checked: The owner is asked, with pictures of both, whether macOS takes native menus by default; a decision record follows the answer; T621 is then closed or kept for what is not a menu
- 2026-12-23T16:32Z done

## Result

On a Mac our apps use the Mac's own menus (D231, the owner's choice). On main with the renderer's pin; the macOS job of run 51367326535 passes, 53 checks.
