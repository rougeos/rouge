---
id: T3162
title: Terminal: store split pane sizes as ratios so window resize preserves proportions
status: done
owner: apps-coordinator
area: apps
created: 2027-01-02
updated: 2027-01-02T08:27Z
parent: T507
---

## Goal

Store and pass Terminal split pane sizes as ratios (SplitView's built-in share prop) rather than fixed pixel widths, so resizing the Terminal window preserves each pane's proportional ratio.

Today apps/terminal/src/workspace.tsx:375,430,514 computes fixed pixel widths (starting from Math.floor((800 - 8) / tab.columns.length)) and persists column.width in pixels, so widening or narrowing the Terminal window leaves earlier columns fixed while only the last column grows/shrinks.

The owner, 2027-01-01: "Also, the way we should store the size of panels should be as a ratio, this way resizing the window keeps the ratio (terminal still)."

Migrate Terminal's saved layout (layout.ts / windowState.ts / workspace.tsx) cleanly to store proportional shares/ratios (accepting/migrating any existing saved width values gracefully without crashing), and verify resizing the Terminal window keeps pane proportions cleanly across 2+ panes and restores them after reopen.

## Done when

- [x] Terminal uses SplitView share ratios instead of fixed pixel widths for split panes and persists ratios in its saved layout state
- [x] Resizing a multi-pane Terminal window preserves pane ratios cleanly, and reopening Terminal restores the saved ratios (with backward-compatible handling for any older pixel-width saved layouts)
- [x] Covered by Terminal layout/resize tests on both architectures

## Log

- 2027-01-02T00:28Z Read: the library’s split view takes a share for one panel only, and the last takes the rest. Enough for two columns, not for three. So there is a small change in the library first (several panels with a share), proposed to Kit, then Terminal.
  - A divider changes the two panels beside it; the others keep their share.
  - Panels above each other have equal heights and no divider today; that stays.
- 2027-01-02T00:28Z started
- 2027-01-02T00:37Z Library commit fa3f0a9318 on kit/t3162-panel-shares (several shares; Kit's rules for odd saved values). Unit and component tests pass; the window check runs in the kit run.
- 2027-01-02T00:39Z Terminal's part is committed locally (shares kept and saved; an older Terminal's widths are turned into shares at the first layout, drawing the same). 102 Terminal tests pass. It is pushed once the library commits' run is green, so that the run is not cancelled.
- 2027-01-02T01:17Z Run 53223976206 on the library commits: the new split checks pass on arm64. Reds: the new canvas entry was taller than its picture (fixed, two entries), and lock.no-password-in-the-log (the lock is untouched; passed on main's last run). Pushed 82b09a364c with Terminal's commit; kit run with x86_64 started.
- 2027-01-02T01:25Z Hosted run 53228847488 on b8dfc9f468 (arm64): the new split view and Terminal window checks all pass. Without the change (run 53228337448) the library's checks stop at two shares and Terminal's drag, resize and reopen checks fail. Full kit run with x86_64 started.
- 2027-01-02T02:06Z Run 53229251967 (b8dfc9f468): every behaviour job passed, the lock one too; the one red was the list of readers of apps/ lacking the new check. Listed, pushed, and run again with x86_64.
- 2027-01-02T02:07Z Terminal’s part is read by the coordinator: yes to the code at e5df043bdb. The behaviour jobs pass on arm64. Before it joins desktop 97, built files that came in with the test are taken out, and the check runs on x86_64.
- 2027-01-02T02:14Z x86_64 hosted (gh-53233703074, d3db993b6e): the split view's parts and Terminal's window part all pass; the pictures step had no compositor left after them and is run again alone. Trial merge with kit/apps-97 had four conflicts, committed as f7c789fd4b: types pass, 119 Terminal tests pass. imports_test is red on kit/apps-97 by itself, with the same two lines.
- 2027-01-02T02:28Z x86_64 hosted on the merged head f7c789fd4b (gh-53234708500): Terminal's window part passes, and the split view's seven entries pass the picture checks at both scales. terminal-keys (T3156/T3158's own) was not judged there: no compositor in that job.
- 2027-01-02T02:28Z checked: Terminal uses SplitView share ratios instead of fixed pixel widths for split panes and persists ratios in its saved layout state
- 2027-01-02T02:28Z checked: Resizing a multi-pane Terminal window preserves pane ratios cleanly, and reopening Terminal restores the saved ratios (with backward-compatible handling for any older pixel-width saved layouts)
- 2027-01-02T02:28Z checked: Covered by Terminal layout/resize tests on both architectures
- 2027-01-02T02:28Z Done on the branch and joined on kit/apps-97 (f7c789fd4b) for desktop 97, with T3163. The split view’s and Terminal’s window checks pass on both processors (arm64: run 53229251967; x86_64: gh-53233703074 and gh-53234708500).
  - Left: Kit’s full run for 97, then a look at it on an installed image with real shells.
  - Not handled: dragging a divider where the language is read from the right.
- 2027-01-02T03:46Z On main with desktop 97 (6dded88ba7), which comes with image 47. Left: a look at it on that image.
- 2027-01-02T07:58Z Installed images 46 and 47 (x86_64 VM, run 53266990704): PASS. A divider dragged to 29/71 stayed within half a point of a percent of it in a wider window, a narrower one, wide again and after closing and reopening.
- 2027-01-02T08:27Z done

## Result

Done. Seen on installed images 46 and 47 with real keys (x86_64 virtual machine, desktop 97), and its tests pass on both processors. The coordinator read the report and looked at pictures of the run. Not seen: an arm64 image and a real Apple keyboard.
