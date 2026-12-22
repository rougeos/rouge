---
id: T128
title: Messages and Tasks: content to the top under a translucent header, the scroll bar's top, the Tasks app in the new style
status: done
owner: apps agent
area: kit
created: 2026-12-18
updated: 2026-12-18T06:15Z
---

## Goal

The owner, 2026-12-18:
- "In the messages app, the scroll bar at the top is not aligned with the first item in the list. I'm not sure why, but this is kind of weird."
- "Also for the Messages app, let's have the content go all the way to the top, and then let's have a translucent header in the content that has the name of the currently selected contacts, and that's it for now."
- "Let's also update the Task app to support the new style that we have for the other apps."

## Done when

- [x] Each point made, with a check or a picture that holds it
- [x] Shown in the canvas; the workflow run read by the coordinator; landed on main

## Log

- 2026-12-18T02:04Z started
- 2026-12-18T02:16Z Point 1, cause measured (Messages test app, Linux, scale 1):
  - the conversation list's top is at y 106 and its first row's top at 106 (List rows start at the scrolling element's edge, no content inset), while the scroll bar's track keeps its own 3 pt gap (--scroll-bar-inset) from the element's edge:
  - the knob's top is at 109 at position 0, 3 pt below the selected row's fill.
  - Nothing let a content inset move the bar: padding on a list does move its rows (checked: pt 3 puts the first row at 109; pt 44 on the thread puts it at 108) but the bar stayed at 3 (thread: 4.5, its 1.5 corner inset).
  - General rule, changed in kit-backend-rune scroll_bar::insets: the track's room at each end is at least the element's padding there less the bar's own 3 pt, so the knob's tip is level with the first row at rest, as AppKit's scroller follows content insets.
  - Rust change: macOS type-check needed when landing.
- 2026-12-18T02:37Z Pushed 28976c9 on kit/t128 (points 1 and 2).
  - Messages: the card starts 8 pt below the window's top (built in the prototype: a column with -mt-[52px] pt-2 drawn over the frame's bar, which keeps only the lights over the sidebar);
  - a 44 pt header at the card's top in the desktop example's default chrome material (chromeMaterial('a'), or the WindowChromeContext material when a desktop gives one), the conversation's name on the lights' line;
  - the thread's content insets 44 top and 12 bottom.
  - Local prototypes behaviour: 106 PASS, 0 FAIL (new: messages.header-*, content-to-the-top, first-message-below-header, thread-scrolls-under-header, thread-bar-starts/ends-with-*, list.bar-starts/ends-with-*).
  - Knob at rest: thread 44 = first row 44, end 503 = last row 503; List 3 = row 3, end 479 = 479. Rust change in kit-backend-rune (scroll_bar.rs): needs the macOS type-check on landing.
  - For the coordinator, a WindowFrame change to replace the workaround: a prop that lets the content take the bar's place beside the sidebar (the bar over the sidebar only, the card inset 8 at the top), with the bar's height exposed so the header and its content inset are not hard-coded 44/52;
  - the header should move the window (the bar's onTrack) and pass wheel and trackpad scrolling to the content under it.
- 2026-12-18T02:41Z Point 3 committed locally (6b64760, not pushed yet, so as not to cancel the run of 28976c9).
  - Differences found and changed: TasksWindow used WindowFrame's divided layout (now unified, WindowContent card);
  - the real app's strip was 52 pt surface-2 with a line under it (now on the chrome tone, no line, ps-3 pe-2)
  - and its content had no card (now a card copying WindowContent's unified classes: the layout cannot be set without a WindowFrame; Window.tsx would need an exported layout provider, or a frame that fills a platform window);
  - sidebar 188 pt on surface-2 with an edge (now 200 pt on the window's background, as Files); task list pane on surface-2 with an edge (now on the card with a line at its end);
  - details on surface-1 (now on the card; the scroll bar clear of its corners with scroll-bar-inset-y-[1.5px]); task list rows 3 pt in (py-[3px]) as the List.
  - Toolbar, rows, inbox and answer controls, empty states, text sizes: already the components', unchanged; no colours local to the app besides the status marks' tokens.
  - Local: Tasks behaviour 90 PASS 0 FAIL (no check changed); Tasks unit tests 27 pass, 2 fail on main's tree too in that copy (they need the repository's tools/task).
- 2026-12-18T02:52Z Waiting on the workflow: run 50210909657 (28976c9) has its x86_64 jobs done (behaviour shards 1 to 3, unit, macOS build all passed) but the arm64 build was still running 27 min after the push (queued for a runner, by the look of it).
  - Also: another session's 'pkill -f tests/tools/ci wait' killed this task's ci wait; restarted.
- 2026-12-18T03:19Z Run 50210909657 (28976c9): every job passed (behaviour shards 1 to 3 on both architectures, prototypes and tasks parts included; conformance; unit; macOS build) except pictures: the Messages entry's longer note reached 6 pt past its stage (checks.prototypes-messages--messages).
  - Fixed in b0ce2f5 (the entry 30 pt taller; local checks.mjs passes at scales 1 and 2), pushed alone so the Messages part gets its own run; the Tasks commit (3c0fcd3) follows once that run ends.
  - The pictures job's 14m42s was waiting, not work (its stages: snapshots 45 s, restart 21 s, switches 22 s); the arm64 build took 16 min, likewise queueing.
- 2026-12-18T04:18Z Prepared the change for T126's toolbar height on a local branch merged with kit/land38 (not pushed: waiting for T126 on main):
  - Messages' column goes up by barMetrics' height, the header is the bar's part over the card (36 pt, ends with the bar at 44), the name level with the lights (new check messages.header-title-level-with-lights);
  - Tasks' real strip takes barMetrics' height and the 8 pt inset at its end, no pt-px.
  - On that merged tree, in the Linux build machine:
  - prototypes behaviour 132 PASS 0 FAIL, Tasks behaviour 90 PASS 0 FAIL, checks.mjs on the Tasks
  - and prototypes pictures pass except desktop--desktop-a-menu-bar-menu-open (a land38 entry, T125: the open File menu covers the Files window's close light, and the icon centring check measures the menu; nothing of T128's in it).
  - Run b0ce2f5's CI still in progress.
- 2026-12-18T04:27Z Run 50216322153 (b0ce2f5): every job passed but pictures on both architectures: window-layout.messages-unified.{light,dark}.rounded-card.
  - The check took the card's top as the bar's bottom; Messages' card now starts at the window's top, so its 'top corners' fell inside the header.
  - Fixed in the check (74a7cff: the card's top found on the pixels for Messages unified, and a new check that it is 8 in);
  - passes on this branch's pictures at scales 1 and 2. Pushed 74a7cff with the Tasks commit 3c0fcd3.
- 2026-12-18T05:01Z Merged origin/main (T126, T123 stage 4c, T125, T134 on it) into kit/t128 (a36cd59) and put the toolbar-height change on it (b0b67af);
  - one conflict, an import line in the prototypes' behaviour.py, resolved to main's. T127's look line untouched.
  - Pushed; the run on the merged tree follows. Rebuilding the native module on the Linux build machine to rerun Messages and Tasks there meanwhile.
- 2026-12-18T05:05Z Run 50224734217 (74a7cff) was cancelled by the merge push, but its x86_64 pictures job had already reported blur.desktop.bar-shows-other-window: it compared Messages' bar over Files with Messages' bar over the wallpaper at the window's end, which is now the content header over the thread.
  - Rewritten (6 lines in blur.mjs): Messages' bar over its side pane (over Files) against Files' bar over the wallpaper, the same material;
  - passes before and after, light and dark, scales 1 and 2 (gap 19.5 light, 66 dark; an opaque chrome would give 0).
  - Also seen, not mine: in the Materials desktop, Messages at 700 wide cuts a long bubble at the card's start edge, in the before pictures too. Pushed; the run on the merged tree follows.
- 2026-12-18T05:06Z On the merged tree (main 47735a7 + T128, native module rebuilt at the new renderer pin), Linux build machine: typecheck clean; prototypes behaviour 132 PASS 0 FAIL; Tasks behaviour 90 PASS 0 FAIL.
  - Waiting on the workflow run of 01228eb.
- 2026-12-18T05:24Z Merged origin/main again with T127 on it (43c4646);
  - one conflict, the Messages canvas entry: main's Looks switches and LOOKS_NOTE kept, the first note T128's (its tail identical to main's), the stage 990 tall (main's 960 plus the 30 for the longer note).
  - Messages keeps main's look="accent". Pushed; the run of 01228eb is superseded.
- 2026-12-18T05:29Z On the tree merged with T127 (43c4646), Linux build machine: prototypes behaviour 137 PASS 0 FAIL, Tasks behaviour 90 PASS 0 FAIL;
  - snapshots of apps/tasks (8 entries) and apps/prototypes (27) at scales 1 and 2 with no failures; pictures under build/t128/final/ in the main checkout.
  - Waiting on the run of 43c4646.
- 2026-12-18T05:39Z Run 50231998631 on 43c4646 (kit/t128 merged with main after T126, T125, T123 4c, T134 and T127) passed: all 16 jobs on both architectures, including pictures and the macOS build of the native module (the Rust change in scroll_bar.rs).
  - Shard 3 on arm64: components (prototypes part) 185 PASS 0 FAIL, tasks 90 PASS 0 FAIL, worker 11 PASS. Ready for the coordinator; not marked done.
- 2026-12-18T05:42Z Landed on main as f2efa275; run 50231998631 on the branch with main merged read by the coordinator, all 16 jobs passed;
  - the landed files equal the tested ones; the agent's pictures of the Messages header and of the Tasks app looked at.
  - The scroll bar change is in the backend, so the Mac's native module is rebuilt and the canvas and the Tasks app restarted with the next landing that needs it (drag following, T135 step 2).
- 2026-12-18T06:15Z checked: Each point made, with a check or a picture that holds it
- 2026-12-18T06:15Z checked: Shown in the canvas; the workflow run read by the coordinator; landed on main
- 2026-12-18T06:15Z done

## Result

On main as f2efa275; main's run 50234058768 on that commit passed in full; rendered from main with the Mac's renderer and looked at.

The owner's feedback on the header's material, the name's place and the Tasks panels is T150.
