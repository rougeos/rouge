---
id: T539
title: Sidebar: the scroll fade in every sidebar
status: done
owner: scroll bar agent
area: kit
created: 2026-12-22
updated: 2026-12-23T08:54Z
---

## Goal

The owner, 2026-12-22, in T298's thread:

"Let the app coordinator know that we should scrollfade in all sidebars."

The library's part: the scroll fade (the list fading out at the top and bottom of its scroll area, with the two values settled in T298) becomes the Sidebar's own behaviour, with no prop to ask for it, so that every app gets it by updating.

What it meets, from the agent's reading: today the fade is a prop, off by default, on in no real app. Turning it on moves the list onto the panel's lines and assumes the caller gives no padding above the list, so the Sidebar must take that padding over. About 30 entries draw a Sidebar, roughly 120 pictures.

One thing is the owner's own: in the Tasks app the sidebar's first row is aligned with the first row of the task list (T150, at the owner's request). That alignment is kept; if the fade cannot keep it, the two are shown to the owner before anything lands.

The canvas's own list and the Messages prototype do not use the Sidebar; a fade there is said, not built here.

## Thread

- 2026-12-22T17:37Z agent, iteration 1: Every sidebar now has the scroll fade, with the T298 values. Two entries: Tasks and Files, each with a switch against today and a shorter window below so the sidebar scrolls.
  - Look at:
  - Tasks: at rest its sidebar is unchanged; the first row stays level with the task list's.
  - Files: every row is 4 pt higher, and the Favorites title sits on the panel's top line (the 0 you chose).
  - Tasks' switch shows the one catch. On the line, the 4 pt of fade at rest softens the top edge of a selected first row's highlight (Inbox here; also the code examples and the launcher's list). First row clear puts that row 4 pt down, under the fade. Files doesn't show it, because Favorites has its title above it.
  - Not decided: in the library's Sidebar cards (Components / Sidebar), the bar's top end meets the card's rounded corner while scrolling. The apps' own Files is checked after this lands.
  - your turn: for Tasks, level with the list, on the line, or first row clear; for the other apps, clear or on the line; or what to change
- 2026-12-23T07:14Z owner: Your defaults here look good. ship it.
- 2026-12-23T07:14Z agent, state: seen
- 2026-12-23T07:15Z agent: Thank you. The defaults it is: Tasks level with its list, every other sidebar with its rows on the panel's top line. That keeps the soft top edge on a selected first row where a sidebar has no title above it. Next come the checks, then the coordinator lands it.

## Done when

- [x] The fade is the Sidebar's behaviour; the prop is gone; a caller's own top padding is taken over by the Sidebar
- [x] The Tasks app's first-row alignment (T150) holds, shown by its check
- [x] A design round with the owner on the Tasks app and the Files prototype with the fade, before the checks
- [x] Pictures and the behaviour checks that read sidebar positions brought to the new values, each argued; changes.md; the apps coordinator told

## Log

- 2026-12-22T17:23Z started
- 2026-12-22T17:23Z Started on branch kit/t539-fade-default from main at 1574610a. First step: counting which entries and apps draw a Sidebar and how far each one's first row moves, for the coordinator before any picture changes.
- 2026-12-22T17:35Z The count (off-screen pictures at scale 2, main against the change, byte for byte; first rows read from the trees):
  - 336 pictures, 92 changed in 46 entries; none without a sidebar.
  - Files prototype and the entries that show its window (36 entries): first row 4 pt up, the pane's padding taken over with no room (T298's value).
  - Tasks app (15 entries): no move and no picture changed; its first row kept level with the task list's (T150) by a room of 7 pt inside the list.
  - Code examples, the launcher's list, the Sidebar entries (11): no move; the fade itself shows (the 4 pt rest fade over a selected first row, the bottom fade where rows overflow).
  - Sent to the coordinator with two points for its call. Branch at 97a31572 ([skip ci]), compare entries for the round added.
- 2026-12-22T17:36Z The agent's count before any picture changes (off-screen, scale 2, light and dark; 336 pictures on main and with the change): 92 change, in 46 entries, none outside a sidebar.
  - The Files prototype's first row moves up 4 points (its pane's padding taken over, inset 0 as settled in T298), alone and inside 30 desktop entries. The Tasks app does not change at rest: a top inset of 7 keeps its first row level with the task list's (T150). In the code examples and the launcher the rest fade lies over the top 4 points of a selected first row's highlight.
  - The coordinator's calls: the bar's end in a rounded card is left and named as not decided; the top inset prop stays for the Tasks app; the faded highlight of a selected first row is shown to the owner with a second choice beside it.
- 2026-12-22T17:37Z preview: canvas kit/t539-fade-default: Tasks: the sidebar's scroll fade (compare); Files: the sidebar's scroll fade (compare)
- 2026-12-22T17:37Z Iteration 1 posted; preview set on the two compare entries (branch at 0efa98ee). The coordinator's calls: rounded-card bar ends left open and named; topInset stays, scrollFade goes after the round; the faded highlight of a selected first row shown, with a 'first row clear' position.
- 2026-12-22T17:37Z Iteration 1 is with the owner: two compare entries, Files (Scroll fade / Today) and Tasks (Fade, level with the list / on the line / first row clear / Today), each with a shorter second window so the sidebar scrolls. The coordinator looked at the off-screen pictures of both, light and dark: in Files the first section's title sits on the card's top line and the selected Home row is clear of the fade; in Tasks the default keeps the first row level with the task list's.
- 2026-12-22T18:37Z No answer yet in the thread an hour after iteration 1 (posted about 17:45Z); the task is in the owner's inbox. Still waiting, nothing else in progress.
- 2026-12-23T06:35Z The session restarted. Thread and file read first at 06:35Z on 2026-12-23: no word from the owner since iteration 1, which was posted at 17:37Z (the entry above says about 17:45Z, wrongly). The waits are running again; the branch is unchanged at 0efa98ee.
- 2026-12-23T07:15Z The owner, 2026-12-23 07:14Z, in the thread, on iteration 1: "Your defaults here look good. ship it."
  - Read as the design being right, with the defaults as they stand on the branch at 0efa98ee:
  - Tasks: the fade, its first row level with the task list's (a room of 7 pt inside the list).
  - Files and every other sidebar: the fade, rows on the panel's top line (room 0), so a selected first row with no title above it keeps the soft top edge at rest.
  - Entries as they stood: "Tasks: the sidebar's scroll fade (compare)" and "Files: the sidebar's scroll fade (compare)".
  - Landing is the coordinator's. The checks, the pictures and the workflow run wait for its word.
- 2026-12-23T07:16Z The coordinator's go for the verification phase (07:16Z). Main merged (one import conflict in the Tasks body). The round's trial is out of the Tasks app and the Files prototype; next the Sidebar's prop, the checks, changes.md.
- 2026-12-23T07:22Z The final shape is on the branch at 9ecb1198 ([skip ci]); type check passes.
  - Sidebar: the fade is its own; `scrollFade`, `ScrollFadeSizes` and `scrollFadeStyle` are gone; `topInset` stays, for the Tasks app. The round's switches and two entries are out.
  - The three scroll fade entries now show the opaque and the translucent sidebar only, since there is no sidebar without the fade to compare with.
  - Checks: fade.edges gains .drawn (the rows' text nearly gone in the 3 points at each end, whole in the middle) and .level (with a room of 7 only the rows move); .without goes, with the sidebar it read.
  - changes.md (Act), design/components.md and docs/scrolling.md updated.
  - The remote proof is queued (20260223-style id 20261223-072153-ab7a), about tenth in line: build, type check, unit, the parts that draw a Sidebar, the Tasks app's checks, the pictures suite, then the old values put back to see the checks fail.
- 2026-12-23T07:26Z preview cleared
- 2026-12-23T07:26Z The apps' Files: the one line of padding above its sidebar is out, in a commit of its own on this branch, on the coordinator's word (07:26Z); the apps coordinator may ask for it to be dropped. Type check of the app passes.
  - The task's Open Preview is cleared: its two entries were the round's and are gone.
  - The proof waiting in line is of the commit before it; its id is 20261223-072153-ab7a (the entry above has it wrapped in a stray word).
- 2026-12-23T07:27Z The apps coordinator agrees to the Files change on this branch and asks that the sidebar's alignment be checked. Files' own check (files-home) now reads it on the real app, in a commit of its own: the sidebar's list against the content card's top line.
  - Not run yet: it needs Linux, and the first run to have it is the workflow run.
- 2026-12-23T07:35Z On the coordinator's word (07:35Z), T649's fix to one test file rides on this branch's workflow run. After the remote proof is read: merge main, then kit/t649-hold-home (0ec1be09), push, and hand over that head.
  - Waiting on the remote proof, in line since 07:21Z.
- 2026-12-23T08:08Z The remote proof (20261223-072153-ab7a, on 9ecb1198) is read.
  - This change's checks pass at scale 1 and 2: 40 of 40 in the fade part each time. The Tasks app's checks pass, 118 of 118, with its first row level with the list's (51 and 51). The pictures suite passes, 726.
  - With the old values put back they fail as they should: 7 in the fade part at each scale, and the Tasks app's first-row check (44 against 51).
  - Two failures, neither from this branch: the Files app's unit test and files-home both stop where they make file names that are not valid text, which that machine's shared folder does not keep (kit/docs/remote.md). My job did not set FILES_TEST_ROOT. The files-home checks after that point did not run.
  - scroll-points and window-size.ours were UNJUDGED: no compositor there. The workflow judges them.
  - Main and kit/t649-hold-home are merged; one conflict, in changes.md, both sides kept. Type checks of kit and Files pass on the merged head, 5f9ec02a, pushed.
  - Still to do: the workflow run on that head, then a look at its pictures.
- 2026-12-23T08:08Z checked: The fade is the Sidebar's behaviour; the prop is gone; a caller's own top padding is taken over by the Sidebar
- 2026-12-23T08:08Z checked: The Tasks app's first-row alignment (T150) holds, shown by its check
- 2026-12-23T08:08Z checked: A design round with the owner on the Tasks app and the Files prototype with the fade, before the checks
- 2026-12-23T08:10Z The fade's cost while scrolling, read from the remote proof (scroll_fade.py, scale 1, software painter, 2 rounds, on a loaded machine). Processor time per frame, all threads added up, so not the time a frame takes:
  - With the fade 18.31 ms (148 frames), without 14.37 ms (151 frames): 3.94 ms more, 27%. Of that, 3.04 ms is the painter's threads and 0.90 ms the main thread.
  - It does not settle what a sidebar pays. It compares two plain scrollers of solid black, since no sidebar without the fade is left to compare with; 2 rounds are few; scale 2 was not run; and the GPU painter has never been measured.
  - Both sides are about ten times what T149 measured on a sidebar on 2026-12-18 (1.74 against 1.55 ms at scale 1, 2.38 against 1.40 ms at scale 2). Why is not known: the scroller, the page around it, the machine's load and the renderer have all changed since.
  - The workflow run of 5f9ec02a (51283217446) was started by the coordinator and is queued; nothing is pushed until it is read.
- 2026-12-23T08:12Z On the coordinator's word: one remote job measures what the fade costs a real sidebar (20261223-081143-6f3d, on 5f9ec02a, eleventh in line).
  - Three equal sidebars in windows, one with the fade and two without; the second one without shows the noise. 12 alternating rounds each, at scale 1 and 2.
  - It gives each frame's own time (update and encode) and the processor time over all threads. The change that takes the fade out is in the job's copy only.
  - The GPU painter is left out: a figure in ms needs Rust that is not on main, so a compile on the Mac. What needs none is the whole machine's GPU use, too coarse for a difference this small.
  - It does not hold the landing (the coordinator).
- 2026-12-23T08:36Z The workflow run of 5f9ec02a (51283217446): every job that counts passed (arm64 and macOS). In the arm64 logs: 3,429 PASS, 0 FAIL, 20 KNOWN, 3 UNJUDGED. The 3 are launches.serving cases that need a root the runner does not allow, not this change.
  - files-home ran in full, 29 PASS. Its new check, files-home.sidebar-top, reads 44 for the sidebar's list and 44 for the content card, in the real app.
  - The fade part passes, and the Tasks app's first row is level with its list's (51 and 51). The byte-name test that failed on the remote machine passes here.
  - T649's hold part passes, 6 checks. scroll-points and window-size.ours, not judged on the remote machine, pass.
  - Pictures looked at, scale 2, light and dark: the three Sidebar scroll fade entries, the Files prototype, Tasks and Messages. The rows fade at both ends, on the opaque and the translucent sidebar; Files' first title starts at the card's top; Tasks' selected first row is whole and level with its list's.
  - Messages is unchanged, as agreed: its list is its own, and is cut hard at the window's bottom.
  - Not seen in a picture: the scroll bar (only the checks read it) and the real Files app (only its check).
- 2026-12-23T08:36Z checked: Pictures and the behaviour checks that read sidebar positions brought to the new values, each argued; changes.md; the apps coordinator told
- 2026-12-23T08:37Z What the fade costs a real sidebar while it scrolls (remote job 20261223-081143-6f3d on 5f9ec02a, passed): at most about 0.3 ms a frame on the software painter, no larger than the noise of this measurement.
  - A frame's own time, median: scale 1, 1.48 ms with the fade against 1.28 and 1.34 without; scale 2, 2.22 against 2.08 and 1.93. The two figures without are equal lists, so they show the noise.
  - The slow frames (95th percentile): scale 1, 3.99 against 3.92 and 4.36; scale 2, 4.75 against 4.60 and 4.29.
  - Processor time a frame, all threads: scale 1, 1.93 against 1.73 and 1.88; scale 2, 2.91 against 2.87 and 2.65.
  - Round by round, the fade was the slower in 6 of 12 at scale 1 and 9 of 12 at scale 2. 800 to 860 frames a side. All sides slowed together in some rounds, so the machine was not steady.
  - A picture from the job shows the fade on the first list and none on the second.
  - The figure of 3.94 ms logged earlier is two plain scrollers of solid black, not a sidebar. Why those cost ten times as much is not known.
  - Not measured: the GPU painter.
- 2026-12-23T08:42Z Waiting on the landing: the coordinator lands this branch with T590 on one joint run (08:42Z). After it, one line at the top of scroll_fade.py says that its two scrollers are not a sidebar.
- 2026-12-23T08:54Z done

## Result

Every sidebar fades its rows at the top and bottom, on main as 9b02bc86.

- Nothing to ask for: the Sidebar's scrollFade prop is gone. Its list starts on the content panel's top line.
- The Tasks app keeps its first row level with the task list's, through the new topInset.
- Run 51283217446 read job by job: no failure on arm64, x86_64 or macOS. In Files the sidebar's list and the content card both start at 44 points.
- In software drawing the fade costs at most 0.3 ms a frame. On a graphics card it is not measured yet.
- Still to follow: the list of conversations in the Messages prototype is not a Sidebar, so it does not fade yet (T691).
