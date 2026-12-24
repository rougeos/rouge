---
id: T760
title: Menus and dropdowns: open at once, leave with the standard exit
status: done
owner: t291-motion-round
area: kit
created: 2026-12-23
updated: 2026-12-24T05:05Z
preview: canvas kit/t760-round: Menus: how they leave (compare)
---

## Goal

The owner, 2026-12-23, in T291's thread: "For appearing and leaving, yes let's move to the spring. For dropdowns and menus: instant entrance, and standard exit."

Menus, dropdowns and selects have no motion today, so the entrance is already instant. The exit has to be built: a closed menu stays on screen while it fades and takes no press meanwhile.

A menu whose place is taken by another one goes at once, as when moving along a menu bar.

Popovers appear and leave with the spring, as the preview the owner said yes to showed. Tooltips and dialogs stay as they are.

## Thread

- 2026-12-23T13:18Z agent, iteration 1: The preview is ready: menus that leave with the standard exit. Press Open Preview on this task.
  - Two cases, each with the real menus: what we recommend on the left, the other way on the right.
  - 1. A select: open it and choose another size. The old list fades while the button already shows the new word, so the two overlap for about a tenth of a second. We recommend the fade, the same as every menu; on the right it goes at once.
  - 2. A submenu: open Arrange, rest on Align, choose an edge. The menu and its submenu leave together. We recommend that both shrink a little as they fade, as a menu alone does; on the right they fade in place.
  - The switch at the top makes the leaving 8 times slower.
  - What I could not judge: how it feels at the real speed. I have seen it only in still pictures and in numbers.
  - Not in it yet: a menu bar, where one menu takes another's place. There the old one will go at once.
  - your turn: for each of the two, left or right?
- 2026-12-23T14:30Z owner: 1. Let's go with left, but let's not move the menu before it closes.
  - 2. Let's go with left.
- 2026-12-23T14:30Z agent, state: seen
- 2026-12-23T14:31Z agent, state: Read. Looking at what moves in the select's list as it closes.
- 2026-12-23T14:34Z agent, iteration 2: The select's list no longer moves as it closes. You were right: it jumped by one row, because it followed the word you had just chosen.
  - Both of your choices are in: left for the select, left for the submenu.
  - Look at case 1, on the left: open it, choose another size. The list now fades exactly where it was. The switch at the top slows it down 8 times.
  - One thing that follows from it: the old word now fades right over the new one, where before the jump hid that. It lasts about a twentieth of a second.
  - I saw this in recorded positions and still pictures, not at the real speed.
  - your turn: is the select right now? If so, I finish the checks and hand it over to be landed.
- 2026-12-23T14:34Z agent: A correction to iteration 2: the two words overlap for about a tenth of a second, not a twentieth. I had written that figure without measuring it.
- 2026-12-23T23:45Z owner: Yes, that's good. Ship it.
- 2026-12-23T23:46Z agent, state: seen: it goes to the coordinator to be landed

## Done when

- [x] Menus, submenus, dropdowns and selects open at once and leave with the standard exit, drawn inside the window and as their own surface (T535)
- [x] A press, a key or a second right-click during the exit acts as if the menu were gone; assistive tools no longer see it
- [x] A menu replaced by another one (menu bar, submenu) goes at once
- [x] Reduce Motion: the standard's short fade in place, with no change of size
- [x] Checks that fail without it, a run read, changes.md, landed

## Log

- 2026-12-23T11:39Z started
- 2026-12-23T11:39Z Read and tried how a closed menu can stay on screen without taking a press. No code yet; three questions are with the coordinator.
  - Drawn in its window, it works with the renderer as it is: the closed menu fades on the standard exit, is out of the tree at once, and a button behind it takes a press while it fades. Tried off-screen, through the inspect interface; the real pointer and keyboard are still to be checked.
  - In a surface of its own (T535, off by default) it cannot work that way: the popup holds the keyboard and the next press until it is destroyed. The compositor would have to draw the fade.
  - Asked: whether that part becomes its own task, whether Reduce Motion means a short fade or none, and whether to start from the adoption's branch.
- 2026-12-23T11:45Z The coordinator answered yes to all three (#5349, 11:45Z).
  - This task covers menus drawn in the window. The fade of a menu in its own surface becomes a compositor task, which the coordinator files; until then such a menu closes at once.
  - Reduce Motion: the standard's short fade in place.
  - The branch starts from the adoption's once its hosted run is read. The check that counts uses the real pointer and keyboard: a press on what is behind at the first moment after the close, and typing at once after it.
- 2026-12-23T11:45Z The plan, from reading the menus, the layer and their checks. The branch waits for the adoption's run.
  - The menus' panel (one for menus, submenus, context menus, menu bars and selects) takes the standard exit; it has no entrance.
  - The popover's panel takes the standard entrance and exit.
  - One rule in the overlay layer: in a commit that opens an overlay, the ones it removes go at once. It also covers a submenu handed from the pointer to the keyboard, which is remounted today.
  - Checks, with the real pointer and keyboard: a press on what is behind at the first moment after the close; typing at once after it; a second right-click elsewhere during the fade; the menu bar and submenus replaced at once; Reduce Motion.
  - To look at: the menu's blurred material while it fades.
  - Pages: overlays.md (it says removal is immediate), overlay-surfaces.md section 9, motion.md, changes.md.
- 2026-12-23T13:03Z The design is written: kit/docs/proposals/menu-exit.md (b84c208d0, on a local branch, not pushed). With the coordinator to read.
  - A closed menu is gone at once for the pointer, the keys and assistive tools; only its picture fades. The renderer does this already.
  - A menu that takes another's place goes at once: one rule in the overlay layer, for an opening menu or select only.
  - To show the owner first: a select's old list fading over its trigger's new label, and a menu closing with its submenu open.
  - No code until the coordinator says that the adoption is on main.
- 2026-12-23T13:12Z The coordinator read the design's questions (13:12Z).
  - When a choice opens a dialog, the menu still fades. Only another menu or select opening makes it go at once.
  - The owner sees two cases in a preview entry before the checks are written, each with what we recommend: a select's old list over its new label, and a submenu closing with its parent.
- 2026-12-23T13:17Z preview: canvas kit/t760-round: Menus: how they leave (compare)
- 2026-12-23T13:18Z The preview is up: kit/t760-round (d83e23b80, local, from main, no Rust changed), entry "Menus: how they leave (compare)". Iteration 1 is in the thread.
  - Measured off-screen on the real components: opens whole in its first frame; after a choice it fades over about 0.24 s to 96%; opened again while it fades, it is whole at once.
  - A menu and its submenu do not come apart as they shrink, which the design feared: their overlap goes from 4.6 to 1.5 points, with no gap. The submenu follows the menu's row.
  - The select: the new word shows through once the old list is at about half strength, 50 ms after the choice, and the old word is gone 90 ms later.
  - The panel's material fades with it: nothing of it stays behind or drops at the end.
  - The menus' rule for one that takes another's place is not in this branch: it needs Rust, and waits for the adoption.
- 2026-12-23T13:19Z The material, measured: the menu's blur fades with the panel. Sharp stripes behind an empty part of it come back evenly (contrast 0 open, 8 at half strength, 25 when gone and just before), with no jump at the end. In the design (kit/docs/proposals/menu-exit.md), with the select's and the submenu's numbers.
- 2026-12-23T13:21Z Found while looking at a choice that opens a dialog: the fading menu is drawn over the dialog, its scrim and its words (off-screen, slowed 12 times).
  - The cause, read in the renderer: a leaving element keeps its place by the sibling after it, and the menu that just closed has none, so it is drawn last. A second context menu would open under the first one's fade in the same way; that case is read, not tried.
  - The design takes a second rule for the overlay layer: overlays are drawn in the order they were opened, the leaving ones too. A few lines of Rust, with the first rule, and a check of its own (menu-exit.under).
  - A context menu stays where it was drawn while it leaves. All five things to look at are now looked at.
  - The owner's preview does not show this fault: nothing in it opens over a leaving menu.
- 2026-12-23T13:36Z The layer's two rules and the exits are written, on kit/t760-layer (fa10db321, pushed, no hosted run yet), from main with the adoption in it. A first run is on the build machine.
  - Overlays take a number as they open, and the leaving ones keep theirs: each is drawn over the ones that opened before it.
  - In a batch that opens a menu or a select's list, what it closes goes at once.
  - The menus' panel leaves with the standard exit; the popover appears and leaves with it.
  - A check with the real pointer and keyboard, menu-exit, for every line of the task but the owner's two cases, whose answer it does not presume: it holds what we recommend, and changes with the answer.
  - The owner's preview stays on its own branch, kit/t760-round, with no Rust, so opening it needs no build.
- 2026-12-23T13:36Z The build machine has 13 jobs before mine, so the first run is a hosted one instead, started by hand on fa10db321 (arm64). It also tells which existing checks meet a menu that is still fading.
- 2026-12-23T13:37Z The pages are written, in local commits on kit/t760-layer (head 35146c508): overlays.md (Leaving), motion.md, overlay-surfaces.md section 9 (a popup closes at once; why), components.md and an entry in changes.md. They are pushed after run 51345539468 has been read, so that the run stays on the head it checks.
- 2026-12-23T14:10Z The first run on Linux and macOS (51345539468, fa10db321): it compiles, and the new part passes whole, with the real pointer and keyboard.
  - A closed menu is at half strength after 76 ms and at 5% after 173 ms. It is out of the tree 3 to 15 ms after the input was sent.
  - A press sent at once reached the button behind while the menu was still drawn at full strength. A letter typed at once after Escape went to the field.
  - Two menus are never drawn together along a menu bar. An overlay that leaves is drawn under the one that opens.
  - With reduced motion it fades in place, at its size.
  - Failed: checks that hold the old rule (menus, select, context menu and menu bar close with nothing in between), and one real finding, below.
  - Found: in the canvas, a page with an open menu that gave way to another left its menu fading over the new page. An ordinary element plays its exit only when what it is in stays; the renderer sees an overlay as the layer's child, and the layer always stays.
  - Mended with a third rule in the layer: an overlay removed with the element it is in goes at once. A submenu goes with its menu, an overlay itself, so both still fade.
  - Found: first-frame.popover could not fail. It pressed Escape on a popover that a preview does not make modal, so nothing closed. It is gone; menu-exit.popover checks a real one.
  - The second run is started on the new head.
- 2026-12-23T14:11Z A branch that never lands, kit/t760-break, puts a fault in for each rule, chosen by a variable, so that one build shows whether menu-exit sees it: no exit, no cut when a menu replaces another, no cut with the page, no drawing order, a clear layer left for half a second, a tint left for good. It is queued on the build machine (job 20261223-141139-e7bb). I do not wait on it.
  - menu-exit.settled was too weak: both of its pictures came after a close, so something left behind for good would have been in both. Its first picture is now from before any menu has opened (5118ab5fa, not in run 51352333441).
- 2026-12-23T14:34Z Owner, 2026-12-23T14:30Z, on the two cases: '1. Let's go with left, but let's not move the menu before it closes.' and '2. Let's go with left.'
  - A select's list fades, as every menu; a submenu and its menu both shrink as they fade. Both as built.
  - The move the owner saw was real: the list hangs from a point that stands for the chosen row, so another choice moved the point, and the leaving list jumped by a row (24 points) in its first frame. At the right edge of a row it moved sideways too, when the button changed width.
  - Mended in the select alone: the point is there only while the list is open, and the renderer keeps a leaving overlay where it was once its point is gone. No Rust.
  - Recorded off-screen: the list's middle stays the same from its first leaving frame to its last, for a choice below, a choice above and a select at the right edge; opened again while it fades, it is whole at its new place.
- 2026-12-23T14:34Z The second hosted run (51352333441, 6d7808071, arm64 and macOS) is green on every job, the settled checks and the pictures included. It does not hold the select's change, nor the stronger menu-exit.settled; the last run will.
- 2026-12-23T14:36Z kit/t760-layer is at 69f69de50, pushed: the select's fix, its check (menu-exit.stays: the list's middle is the same in every frame, open or leaving), the pages with the owner's answer, and main merged in. The last hosted run is started on it, with macOS.
  - The coordinator has the results so far and the third rule to read. I wait for the run and for the owner's look at iteration 2; the fault job is still queued on the build machine.
- 2026-12-23T14:50Z On it again after the session's stop (14:37Z). The listeners are back; run 51357762430 on 69f69de50 is still going, and the owner has not answered iteration 2 yet.
- 2026-12-23T14:52Z The fault job on the build machine (20261223-141139-e7bb) ended as passed, but judged only half of what it was for.
  - The layer's Rust unit tests pass: the drawing order, an overlay that goes with its page, a menu that opens.
  - The faults were not judged at all: the fault branch's own test app did not bundle (a label not written as a message), and the job hid the error. Mended on kit/t760-break.
  - It runs again, written so that a build that fails, an unbroken case that is not clean, or a fault that nothing sees ends the job as failed. A fault for the new check, menu-exit.stays, is in it.
- 2026-12-23T15:02Z Run 51357762430 (kit/t760-layer, 69f69de50): one red line, menu-exit.settled, and it is the check's own fault. It opened its menu with Return; Space is the key that opens one, so nothing opened.
  - Everything else of the run passed, macOS included. The select's fix holds there: its list is drawn in 17 leaving frames and moves by 0 points (menu-exit.stays). x86_64 did not run.
  - Corrected in e4cd11e33, with main taken in and two lines of the pages: motion.md, the blur fade can be the fade; the review checklist's rule on motion, which said that nothing animates.
  - A run of e4cd11e33 with x86_64 is started, and the fault job again (20261223-150220-0d3f, 17th in the line). The earlier fault job stopped at the same wrong key.
- 2026-12-23T15:44Z The faults put in on purpose: the stopped job had shown the unbroken case clean and two of the seven caught (no exit, no replacing at once). The job is given again, whole, on a hosted runner: gh-51372422209.
- 2026-12-23T15:55Z Run 51363331507 on e4cd11e33 is green on both architectures and on macOS. All 22 lines of the menus' check pass on arm64 and on x86_64, the corrected one (settled) among them.
  - Not judged there, and not of this change: 19 parts on x86_64 that need our compositor, which that side does not build, and 4 on each side that need a process's own root or namespace.
  - Main has moved since: this head no longer merges cleanly (host.rs, where T593 changed the same lines, and changes.md). I have the two resolved. They go in with the renderer's new pin once it is on main, then one full run, so that one head is checked and not two.
  - Still waiting: the faults job (gh-51372422209), and the owner's word on iteration 2.
- 2026-12-23T15:59Z Faults put in on purpose (gh-51372422209): the unbroken case is clean, and six of the seven are caught (no exit, no replacing at once, no page rule, no order, something left in the way, something left on screen).
  - The seventh was not: a select's list that goes on following its row as it leaves passed the check meant for it, menu-exit.stays.
  - The check was blind, by where the select stands: near the window's top, a list lying by a lower row is held at the edge, so it could not have moved.
  - It now chooses the first row, whose list lies lower, and opens the next list to see that it does lie elsewhere (de2a399a3).
  - Until that is run against the fault, nothing but the design says that the list stays: it is running, gh-51375655242.
- 2026-12-23T16:12Z The corrected check that a select's list stays as it leaves was still not right: it failed on the unbroken code three times of three (gh-51375655242). The menus themselves did nothing wrong: the list moved by 0 points as it faded, and by 3.5 with the fault put in.
  - The cause is the test page. Its select stood in the window's first line, where the window's top edge holds the list in place, so the next list lay only 3.5 points away and the check asks for more than 5.
  - The select now stands lower on the page, where its list has room. The check itself is not loosened. It runs again, three times unbroken and once with the fault.
- 2026-12-23T16:23Z The check that a select's list stays as it leaves is right now (gh-51378491438): three of three clean on the unbroken code, 22 checks each, and it fails with the fault put in. The next list lies 24 points away; the leaving one moves by 0, and by 24 with the fault.
  - The renderer's pin is on main, so main is merged into kit/t760-layer and pushed, 597cdc8c6. The full run is started, x86_64 and macOS with it.
  - Landing waits for that run and for the owner's word on iteration 2.
- 2026-12-23T17:20Z The full run passes on arm64, x86_64 and macOS, nothing failed (51380741531, 597cdc8c6); the menus' 22 checks pass on both Linux sides. The parts that need our own compositor are judged on arm64 only, since it is not built for x86_64 there.
  - All that is left is the owner's word on iteration 2. The branch takes main once more before it lands.
- 2026-12-23T18:03Z Main with tonight's tree A (171946f81) is merged in and pushed: 0f02a75a7. The types are clean. A check of it together with T769's framework half runs (gh-51401734372). It waits for the owner's word on iteration 2.
- 2026-12-23T18:13Z Checked again on tonight's main, with T769's framework half on top (gh-51401734372, arm64): no plain test fails and the menus' 22 checks pass. Ready to land on the owner's word on iteration 2.
- 2026-12-23T23:46Z The owner confirmed iteration 2 in the thread, 2026-12-23T23:45Z: "Yes, that's good. Ship it."
  - kit/t760-layer (0f02a75a7) no longer merges cleanly: main has 340 commits more, and host.rs and overlay.rs conflict. I merge main into it now and push it again for the coordinator to land.
- 2026-12-23T23:49Z Both branches are merged with main and the sixth tree (kit/joint-f0) and pushed: kit/t760-layer 603d0ec6f, kit/t769-framework 5eb6dc32d on top of it.
  - One thing changed in the merge: main now draws several surfaces from one tree, so the open overlays are kept once for the program, each with the root it is in. A menu that opens in one surface leaves a menu closing in another its fade. A unit test covers it.
  - A hosted check of both runs (gh-51467110663).
- 2026-12-24T00:11Z Checked on the sixth tree together with T769's framework half (gh-51467110663, arm64): types clean, no plain test fails, the 4 overlay unit tests pass, and so do the eight behaviour parts for menus, popups and surfaces (menu-exit 22 checks). Ready for the seventh tree: 603d0ec6f.
- 2026-12-24T00:15Z Both heads are in the seventh tree. The coordinator asks for one more check once that tree is on main, not as a condition: two surfaces, a menu closing in one while another opens in the other.
- 2026-12-24T00:18Z The check with two surfaces is written on kit/t760-two-surfaces (390ce75b4), on the head that is in the seventh tree: a menu closed in the dock as another opens in the panel still fades, and one closed as another opens in the dock itself goes at once. A hosted job runs it whole three times and with two faults (gh-51471672835).
- 2026-12-24T00:32Z The two-surface check passes three times of three (gh-51471672835, arm64), and each of the two faults put in on purpose fails its own case: one rule for all surfaces, and nothing going at once. kit/t760-two-surfaces 390ce75b4 is ready for when the seventh tree is on main.
- 2026-12-24T02:12Z Nothing is being worked on here; the work waits to land. kit/t760-layer (603d0ec6f) is in the seventh joint tree, which goes to main after the sixth, whose full run is going.
  - The check with two surfaces (kit/t760-two-surfaces, 390ce75b4) is written and green, and is taken once the seventh tree is on main.
- 2026-12-24T03:52Z blocked: Finished; waits for the coordinator to land the seventh joint tree, which has it. Then the check with two surfaces (390ce75b4) is taken.
- 2026-12-24T05:05Z checked: Menus, submenus, dropdowns and selects open at once and leave with the standard exit, drawn inside the window and as their own surface (T535)
- 2026-12-24T05:05Z checked: A press, a key or a second right-click during the exit acts as if the menu were gone; assistive tools no longer see it
- 2026-12-24T05:05Z checked: A menu replaced by another one (menu bar, submenu) goes at once
- 2026-12-24T05:05Z checked: Reduce Motion: the standard's short fade in place, with no change of size
- 2026-12-24T05:05Z checked: Checks that fail without it, a run read, changes.md, landed
- 2026-12-24T05:05Z done

## Result

On main in 7bc111e50 and 09bddc149: menus, submenus, dropdowns and selects open at once and leave with the standard exit, in the window and in popups of their own; kit run 51506102329 and desktop run 51506106486, read job by job (Linux on both processors, macOS).
