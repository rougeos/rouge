---
id: T128
title: Messages and Tasks: content to the top under a translucent header, the scroll bar's top, the Tasks app in the new style
status: in-progress
owner: apps agent
area: kit
created: 2026-12-18
updated: 2026-12-18T03:19Z
---

## Goal

The owner, 2026-12-18: "In the messages app, the scroll bar at the top is not aligned with the first item in the list. I'm not sure why, but this is kind of weird." "Also for the Messages app, let's have the content go all the way to the top, and then let's have a translucent header in the content that has the name of the currently selected contacts, and that's it for now." "Let's also update the Task app to support the new style that we have for the other apps."

## Done when

- [ ] Each point made, with a check or a picture that holds it
- [ ] Shown in the canvas; the workflow run read by the coordinator; landed on main

## Log

- 2026-12-18T02:04Z started
- 2026-12-18T02:16Z Point 1, cause measured (Messages test app, Linux, scale 1): the conversation list's top is at y 106 and its first row's top at 106 (List rows start at the scrolling element's edge, no content inset), while the scroll bar's track keeps its own 3 pt gap (--scroll-bar-inset) from the element's edge: the knob's top is at 109 at position 0, 3 pt below the selected row's fill. Nothing let a content inset move the bar: padding on a list does move its rows (checked: pt 3 puts the first row at 109; pt 44 on the thread puts it at 108) but the bar stayed at 3 (thread: 4.5, its 1.5 corner inset). General rule, changed in kit-backend-rune scroll_bar::insets: the track's room at each end is at least the element's padding there less the bar's own 3 pt, so the knob's tip is level with the first row at rest, as AppKit's scroller follows content insets. Rust change: macOS type-check needed when landing.
- 2026-12-18T02:37Z Pushed 28976c9 on kit/t128 (points 1 and 2). Messages: the card starts 8 pt below the window's top (built in the prototype: a column with -mt-[52px] pt-2 drawn over the frame's bar, which keeps only the lights over the sidebar); a 44 pt header at the card's top in the desktop example's default chrome material (chromeMaterial('a'), or the WindowChromeContext material when a desktop gives one), the conversation's name on the lights' line; the thread's content insets 44 top and 12 bottom. Local prototypes behaviour: 106 PASS, 0 FAIL (new: messages.header-*, content-to-the-top, first-message-below-header, thread-scrolls-under-header, thread-bar-starts/ends-with-*, list.bar-starts/ends-with-*). Knob at rest: thread 44 = first row 44, end 503 = last row 503; List 3 = row 3, end 479 = 479. Rust change in kit-backend-rune (scroll_bar.rs): needs the macOS type-check on landing. For the coordinator, a WindowFrame change to replace the workaround: a prop that lets the content take the bar's place beside the sidebar (the bar over the sidebar only, the card inset 8 at the top), with the bar's height exposed so the header and its content inset are not hard-coded 44/52; the header should move the window (the bar's onTrack) and pass wheel and trackpad scrolling to the content under it.
- 2026-12-18T02:41Z Point 3 committed locally (6b64760, not pushed yet, so as not to cancel the run of 28976c9). Differences found and changed: TasksWindow used WindowFrame's divided layout (now unified, WindowContent card); the real app's strip was 52 pt surface-2 with a line under it (now on the chrome tone, no line, ps-3 pe-2) and its content had no card (now a card copying WindowContent's unified classes: the layout cannot be set without a WindowFrame; Window.tsx would need an exported layout provider, or a frame that fills a platform window); sidebar 188 pt on surface-2 with an edge (now 200 pt on the window's background, as Files); task list pane on surface-2 with an edge (now on the card with a line at its end); details on surface-1 (now on the card; the scroll bar clear of its corners with scroll-bar-inset-y-[1.5px]); task list rows 3 pt in (py-[3px]) as the List. Toolbar, rows, inbox and answer controls, empty states, text sizes: already the components', unchanged; no colours local to the app besides the status marks' tokens. Local: Tasks behaviour 90 PASS 0 FAIL (no check changed); Tasks unit tests 27 pass, 2 fail on main's tree too in that copy (they need the repository's tools/task).
- 2026-12-18T02:52Z Waiting on the workflow: run 50210909657 (28976c9) has its x86_64 jobs done (behaviour shards 1 to 3, unit, macOS build all passed) but the arm64 build was still running 27 min after the push (queued for a runner, by the look of it). Also: another session's 'pkill -f tests/tools/ci wait' killed this task's ci wait; restarted.
- 2026-12-18T03:19Z Run 50210909657 (28976c9): every job passed (behaviour shards 1 to 3 on both architectures, prototypes and tasks parts included; conformance; unit; macOS build) except pictures: the Messages entry's longer note reached 6 pt past its stage (checks.prototypes-messages--messages). Fixed in b0ce2f5 (the entry 30 pt taller; local checks.mjs passes at scales 1 and 2), pushed alone so the Messages part gets its own run; the Tasks commit (3c0fcd3) follows once that run ends. The pictures job's 14m42s was waiting, not work (its stages: snapshots 45 s, restart 21 s, switches 22 s); the arm64 build took 16 min, likewise queueing.
