---
id: T153
title: Messages: a compose button at the top end of the sidebar, level with the window's lights
status: done
owner: apps restyle agent
area: kit
created: 2026-12-18
updated: 2026-12-18T07:32Z
---

## Goal

The owner, 2026-12-18: "Let's add a compose icon to the messages app. Top right of the sidebar, aligned with the traffic light buttons."

## Done when

- [x] The Messages prototype has a compose button (the compose icon, an icon button with a tooltip and an accessible name) at the top end of the sidebar, its center on the same line as the window's lights;
  - a check measures the alignment
- [x] It does what the prototype can do today and the entry's note says what that is; keyboard reachable; nothing else in the window moves
- [x] The workflow run read by the coordinator; landed on main; looked at from the Mac's renderer

## Log

- 2026-12-18T06:33Z started
- 2026-12-18T06:34Z On kit/t153 from origin/main (50b7499).
  - New Message button in the Messages sidebar:
  - the toolbar's IconButton at the toolbar's size (large, 28 pt, as Files' bar buttons), squarePen, label and tooltip New Message,
  - in a row drawn up over the bar's stretch above the side pane (negative margin of barMetrics' height), centred on the bar's line (the lights'), end edge at the side pane's px-2.5 (the search field's end).
  - Unified layout without the in-window menu row only (elsewhere the lights' row is not above the sidebar).
  - It does nothing yet: a New Message draft would need a synthetic list row, an empty thread, a header with no person and a send with no recipient, more than a few lines; the entry's note now says so.
  - Checks: messages.compose-level-with-lights, compose-at-sidebar-end, compose-named-and-in-order, compose-by-keyboard. Running the prototypes part and the picture checks locally.
- 2026-12-18T06:37Z Handed to the agent that built the Messages header: the compose icon button at the top end of the sidebar on the line of the window's lights, with a check of the alignment;
  - nothing else in the window changes.
- 2026-12-18T06:41Z Local, Linux build machine (native module current):
  - prototypes behaviour 155 PASS 0 FAIL, including the four compose checks (centre 34 = the lights' 34; end 282 = the search field's 282; 28 pt; named New Message, between the lights and the search field in the tree; Shift-Tab from the search field reaches it, Tab goes back);
  - picture checks at scales 1 and 2 all pass (checks.mjs, layout 10, window-layout 30, blur 32 light and dark). Pictures in build/t153/after (before: build/t153/before).
  - Committed (signed) and pushed kit/t153 at 4f18d22; waiting on its run.
- 2026-12-18T06:41Z Correction to the last entry: the pushed commit is d7e678b (not 4f18d22). It is signed (carries an SSH signature header, as main's commits do).
- 2026-12-18T06:56Z Run 50242045085 on d7e678b (kit/t153) passed: all 16 jobs on both architectures. Ready for the coordinator; not marked done.
- 2026-12-18T06:57Z Landed on main as 0a59ed9c (signed) on run 50242045085, read by the coordinator (16 of 16).
  - Rendered with the Mac's renderer and looked at in light: the button is at the sidebar's top end on the line of the window's lights, its end edge on the search field's.
  - It does nothing yet (the note says so); a real new-conversation draft is not built.
- 2026-12-18T06:57Z checked: The Messages prototype has a compose button (the compose icon, an icon button with a tooltip and an accessible name) at the top end of the sidebar, its center on the same line as the window's lights;
  - a check measures the alignment
- 2026-12-18T06:57Z checked: It does what the prototype can do today and the entry's note says what that is; keyboard reachable; nothing else in the window moves
- 2026-12-18T07:32Z checked: The workflow run read by the coordinator; landed on main; looked at from the Mac's renderer
- 2026-12-18T07:32Z done

## Result

Landed as 0a59ed9c; main's run 50244869252 passed (every job, both architectures and macOS), read by the coordinator. The owner: "compose button looks good". Its spacing followed in T163.
