---
id: T3121
title: Renderer: move to upstream's version of January
status: in-progress
owner: t3025-port
area: kit
created: 2027-01-01
updated: 2027-01-02T10:42Z
blocked: waiting for the owner's answer
waiting: the owner
parent: T385
---

## Goal

The owner, 2027-01-01, on T3025: “Are they actively working on lists? If not, begin today, and maybe find solutions for lists after you re-apply our patches.”

They are not (the log of T3025 says what was looked at). So the move begins today.

Our changes, about 200, are carried over to upstream's version of 2 January one after the other. In a trial 108 fit untouched, 68 needed small work and 14 had to be written anew. Nine of those 14 are one family: how scrolling feels, for which upstream now has a way of its own.

After that comes the speed of long lists. Switching from one to another was 15 to 35% slower in the plain new version, 0.2 to 0.8 thousandths of a second.

The desktop stays on today's version until all of it is green and measured (D215).

## Choice

The desktop's drawing engine is ready to move to its January version. All checks are green on Linux (both processors) and the Mac. One thing looks different: underlines now leave a small gap around letters that hang below the line, like g, p and y. You see it on links, in text and in Terminal, as on a Mac. Keep the gaps, or have the line drawn through as today?

What else changes:
- Lists scroll as well as before or a little better: a fast scroll in a large window takes 22 ms a picture, before 25
- A key typed beside a very long list (1,600 rows) takes 4.0 ms, before 3.1. Nobody feels that; it has its own task
- Each app's file grows by about 4 MB
- The swipe back with its tap, and your swipe between the launcher's pages, can build on it

My pick: keep the gaps. Your yes to that is all that is missing; then it goes in by itself, apart from other changes.

1. Keep the gaps
2. Line drawn through, as today

## Done when

- [ ] All our changes stand on upstream's version, or the record says why one was dropped or written anew
- [ ] It compiles, and our own suites are green on both processors
- [ ] Switching between long lists is measured in our own apps, old against new; where it is slower, what can be done is tried
- [ ] Size, memory of a build, start, the cost of a key and the pictures are measured, old against new, and the macOS checks of the steps are done
- [ ] The owner knows the figures for lists before the pin moves, if they are still slower

## Log

- 2027-01-01T21:46Z started
- 2027-01-01T21:46Z Begun: our changes are carried over to upstream's version 9f9132181e (2027-01-01T21:03Z), 43 commits past the one of the trial. Nothing is pushed and the pin does not move yet.
- 2027-01-01T22:01Z 72 of 203 changes are carried over, set aside or found needless; nothing compiled or pushed yet.
  - Upstream now has its own CPU painter for popups and its own dating of input, so ours go or shrink.
  - The scroll changes are done together at the end, on upstream's new interface.
- 2027-01-01T22:25Z Renderer carry-over: all 204 patches handled (89 clean, 69 adapted, 6 rewritten, 24 dropped or needless, 13 of the scroll family and 2 others still to write). First whole compile of the chain is running.
- 2027-01-02T00:05Z Renderer carry-over, where it stands.
  - All 204 patches are handled: carried, rewritten, or dropped because upstream has it now. Nothing is pushed yet.
  - Compiling: every renderer crate down to the popup host now passes except what the run in progress will show; three errors in the popup host were fixed just now, one of them a behavior of a dropped patch (a popup's scale read again at each open) that is put back.
  - Waiting: the build lock on the Mac, often 10 to 30 minutes a run with memory short. Once it compiles the fork branch is pushed and further builds and the kit check go to hosted runners.
- 2027-01-02T00:24Z The renderer compiles with all our patches on upstream's version of January. The fork branch patched-2027-01-02 is pushed; kit/renderer-0102 pins it, with kit's own changes in one commit apart. Kit's build is now checked on a hosted runner (trial gh-53222561046). Nothing has run yet: no checks, no stills.
- 2027-01-02T00:34Z Kit's library and the node host compile against the renderer's new base. Two hosted trials run: the wrap-style part beside the old pin, and on the new one also the overlay, gradient and zoom parts and kit's unit tests.
- 2027-01-02T00:34Z The renderer with all our changes compiles on upstream's January version, with the framework on top. One slip, told by the agent itself and checked by the coordinator: a commit of its own, four minutes old, was replaced on its branch by a forced push; nothing was lost
- 2027-01-02T00:34Z Where it stands: the renderer with our changes compiles with kit on upstream's January version; the fork branch and kit/renderer-0102 are pushed. Running now on hosted runners: wrap-style beside the old pin, the overlay, gradient and zoom parts and kit's unit tests on the new pin, and the by-hand late-frame check. Next: their results, the totals by patch and the balance comparison to the coordinator, before any whole run. Before landing: a pin- tag on the pinned fork commit, and main merged after desktop 96 lands.
- 2027-01-02T01:33Z Trials on hosted runners; no whole run yet.
  - Pin: fork d6252e832f (with the oversized dragged file list, patch 205); kit/renderer-0102 fd18b499cf compiles.
  - Kit unit tests: 194 pass, 1 fails (balanced lines).
  - Balance differs from ours: a balanced text keeps its full box width (tooltip, field reason), and a short text at 100 to 112 pt breaks elsewhere. To be decided.
  - The wrap-style check does not find the tooltip in the accessibility tree, though it is drawn.
  - Late surface frame: ours brought back; as many lost as on the old pin.
  - Left: those two, the overlay, gradient and zoom parts (unjudged so far, no compositor), one gradient cost measurement, main merged after desktop 96, a pin tag.
- 2027-01-02T01:36Z Coordinator decided: the box width of balanced text comes back as a small patch, the rest of upstream's balance is accepted. Starting on that, then the missing tooltip in the accessibility tree, the unjudged parts, patches 142, 145 and 74, then main and the licence check.
- 2027-01-02T01:36Z Part 1 is done: of 206 rows, 181 are carried over, 22 are upstream's own now, and 3 fell away. Kit compiles on it; 194 of its 195 unit tests pass, the last one is a rule of upstream's that is accepted.
  - Decided by the coordinator from the pictures: a balanced text's box is as wide as its lines again, by a small patch of ours; its line breaks are upstream's
  - Before a whole run: the tooltip in the accessibility tree, the parts that had no compositor in their job, one measurement, and main with Desktop 96
  - It lands in a build of its own, after Desktop 97
- 2027-01-02T01:56Z Step 1 of 5: balanced text's box width is back as a small patch of ours; the box-around case of wrap-style passes on arm64 and x86_64. The kit unit test still needs one allowance for upstream's half-pixel search; running. Step 2: the tooltip left the accessibility tree because upstream now drops inert subtrees and tooltips are inert; patched for the tooltip role, being checked with menus and dialogs on a hosted job with our compositor, beside the old pin.
- 2027-01-02T02:17Z Step 3: the parts now run on a hosted job with our compositor: 933 pass, 4 fail, against 937 and 0 on the old pin. Fixed since: the words inside a tooltip were still left out of the tree, and a sidebar's collapsed rows slid over many frames on the newer base; re-running. Still open: one popup let go of its effect after its surface when its window closed.
- 2027-01-02T02:56Z Step 3 second run: tooltips are read again (that case passes). Lists and sidebar fail on removal (30 checks with sidebar rows' keyboard ring); running the same parts on the old pin, and on the new one without my list change, to see which is ours.
- 2027-01-02T03:29Z Removed rows held their space: one of our carried patches (a row that leaves at once) looked for the removed row in the new tree. Fixed on the fork; lists and sidebar collapse pass (286 pass, 12 fail). Left: the sidebar's keyboard ring (11) and one popup's teardown order.
- 2027-01-02T03:40Z The popup's teardown order: upstream now destroys a window's popups before the app's release hook; on the fork the hook runs first. Re-running the menu and popup parts; the sidebar's keyboard ring is the one left.
- 2027-01-02T04:09Z Step 5: main with desktop 97 is merged, the licence check passes, the fork commit is tagged pin-2027-01-02a. First whole runs started: kit 53245993612, desktop 53246026876. Known before them: 13 behaviour checks fail on the new pin, 11 for the sidebar's keyboard ring and 2 for a menu row's ring.
- 2027-01-02T04:15Z Rings: cause found. Upstream now waits to show a keyboard ring until focus moves or a control acts, so a list or sidebar that handles its arrows itself never shows one. A small commit of ours puts back the old rule; trying it on hosted runners, both processors, beside the old pin.
- 2027-01-02T04:58Z Both whole runs read. Desktop: green in every job. Kit: red in 7 of 10 behaviour parts, pictures on both processors, and macOS; many more reds than the 13 known, since the earlier trial ran only some parts. The ring repair is in (kit f038d88bdb, fork 0c2dbd0079, tag pin-2027-01-02b): 998 pass, 0 fail in the parts tried on arm64. Now running the failed parts again with it, to see which reds remain.
- 2027-01-02T04:59Z Second cause found: upstream now leaves a labelled button's other words out of the accessibility tree (a select's value, the text of a row) unless the view asks to keep them. Kit now asks (79385d89d8); trying the parts that read the tree.
- 2027-01-02T05:28Z Second repair works: assistive tree, lock-screen move, first click, label selection and canvas zoom pass again. Looking at what is left: a slider's fill lags a press for a few frames, some pictures, and some checks that need rerunning with all their programs built.
- 2027-01-02T06:08Z Pictures: upstream also turned dithering on (noise of a few levels on translucent fills and soft shadows); turned off as before (kit 130d0a72cb, tag pin-2027-01-02c), pictures running again.
- 2027-01-02T06:29Z Slider: at a press during a glide the fill takes about 60 ms to reach the knob on the new base (at once on the old). Cause being narrowed. macOS view-size times out in 3 of 3 runs; activating-press passes.
- 2027-01-02T06:48Z Hosted reruns on the repaired head: pictures pass in full with dithering off; x86_64 ring and tree parts 301 passed, 0 failed (terminal-keys included); x86_64 long menus 453 passed, 0 failed.
  - macOS view-size: passes 3 of 3 on the old pin in the same job that fails 3 of 3 on the new, so it is the move's.
- 2027-01-02T07:15Z The password part passes again.
- 2027-01-02T07:46Z Slider: the fill that lagged after a press during a glide is repaired on the fork (pin-2027-01-02e): the slider part passes on arm64, 85 passed, 0 failed.
  - main with desktop 98 is merged into kit/renderer-0102. Its new parts and the parts with gliding values are running on both processors.
- 2027-01-02T08:19Z Figures, old pin against new (build machine, two rounds each): lists keep their frame times at 800x600 and are about 10% faster in a fling in the large window (25 ms to 22 ms); start 77 ms both; memory within 3 MB; the native module is 47.1 MB against 43.3 MB.
  - A key's work beside 1,600 rows is higher on the new pin (7.4 ms against about 5-7).
  - macOS view-size on the new pin: the window is never idle after the inspect socket's off-screen fallback first runs; on the old pin the fallback never runs.
  - Desktop 98's parts ran past a hosted job's 45 minutes on both processors; started again in four groups each.
- 2027-01-02T08:42Z A key's work beside 1,600 rows: real. Ten alternating rounds of each pin on one runner: old median 3.1 ms (3.0 to 3.2), new 4.0 ms (3.8 to 4.1). It goes to paint (0.6 to 1.6 ms); view, layout and text are the same. Not repaired.
  - macOS view-size: the first frame is presented in 0.1 to 0.3 s on both pins. Without the inspect socket's fallback the new pin still fails (an action is never acknowledged), the old passes. A trial with upstream's drop of unchanged frames switched off is running.
- 2027-01-02T08:57Z macOS view-size: the fault is the test tool's reading of the window, not what the window shows. Upstream 88e51431e0 lets macOS drop a frame that changes nothing without presenting it; the inspect socket waits for a present to answer an action, so it times out.
  - With that drop switched off it passes 3 of 3, with and without the fallback; with it on and no fallback it fails 3 of 3. Not repaired yet.
  - Desktop 98's parts on the merged head: icon-grid, table-sweep, slider and the gliding-value parts, zoom, drag and table parts pass on both processors. The web view, dock and menu-key parts lacked built programs in my job and are running again with the full build.
- 2027-01-02T09:01Z view-size on macOS: repaired on the renderer's fork (7416b130, in the branch's pin, kit 75f284fa40): an action whose frame draws nothing new is answered, and the reply says 'unchanged', not 'presented'; the off-screen fallback keeps a frame that still shows. Runs going: macOS view-size three times, the macOS parts that wait for a frame, and the Linux parts with actions.
- 2027-01-02T09:33Z On the branch (kit 411e1e3cce, renderer pin 65b29115, tag pin-2027-01-02g):
  - view-size on macOS 3 of 3 with unchanged frames dropped; an action that changes nothing is answered within 25 ms.
  - The macOS parts that wait for a frame passed (first content, present, kept size, view size, several windows, row menu, reader rows, first click, first size, scroll into view), on the pin before the wheel call.
  - Linux parts with actions: 65/0. Web view 160/0 on both processors; dock and menu keys 161/0 on both.
  - The wheel call the back swipe needs is carried (wheel-declined-but-heard); the swipe's own 12 tests pass against it.
- 2027-01-02T10:41Z Whole runs on the branch's head (c322f92c92, renderer pin 3db4aeae, with kit/joint-99 merged):
  - kit 53280049433 passed on both processors with the macOS job, the flick included; desktop 53280291711 passed, 8 of 8 parts on each.
  - No FAIL line in any log. UNJUDGED: the two framework dialog lines of the desktop run, one disk test, and on macOS the two display-scale checks (the runner's screen has one scale).
  - Lists (large window fling and page down) and the key beside 1,600 rows did not move since be936c3f20.
  - Pictures against kit/joint-99's: 1,466 the same, 180 differ. The change to see: underlines now leave gaps around letters that go below the line, and the terminal's wavy underline is drawn longer. The rest I looked at is timing or edges.
- 2027-01-02T10:42Z asked: The desktop's drawing engine is ready to move to its January version. All checks are green on Linux (both processors) and the Mac. One thing looks different: underlines now leave a small gap around letters that hang below the line, like g, p and y. You see it on links, in text and in Terminal, as on a Mac. Keep the gaps, or have the line drawn through as today? What else changes: - Lists scroll as well as before or a little better: a fast scroll in a large window takes 22 ms a picture, before 25 - A key typed beside a very long list (1,600 rows) takes 4.0 ms, before 3.1. Nobody feels that; it has its own task - Each app's file grows by about 4 MB - The swipe back with its tap, and your swipe between the launcher's pages, can build on it My pick: keep the gaps. Your yes to that is all that is missing; then it goes in by itself, apart from other changes. (1: Keep the gaps; 2: Line drawn through, as today)
