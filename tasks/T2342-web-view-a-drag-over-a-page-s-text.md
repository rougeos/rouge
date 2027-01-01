---
id: T2342
title: Web view: text copied in a page reaches the clipboard on Linux
status: done
owner: kit-coordinator
area: kit
created: 2026-12-28
updated: 2026-12-30T10:08Z
parent: T2054
---

## Goal

In a real web page a drag over plain text selects nothing, and a press on a link to a place in the same page is not followed when the page is a data: address.

Both were seen while T2239 was checked, on Linux and on macOS, in a window that was in front, with and without that change. So they are older faults of the web view.

For the link there is only a guess: the engine may refuse to go to a data: address from a page. It is to be tried with a page that a server gives.

## Done when

- [x] A drag over text in a page selects it, and Copy takes it, on Linux and on macOS
- [x] A link to a place in the same page is followed on a page from a server; what holds for a data: page is known and written down
- [x] A check with the real engine that is seen red without the repair

## Log

- 2026-12-29T10:36Z assigned: t2342-page-select
- 2026-12-29T10:37Z started
- 2026-12-29T10:38Z Job gh-52502793859 started: a server page in the real engine, drag, Copy and in-page link, as built and with the press carrying its own held button.
- 2026-12-29T11:02Z Findings (gh-52502793859, gh-52504772569, gh-52504784175; Linux arm64, real engine).
  - A drag selects plain text, on a server page and a data: page. No repair made. T2239's check listened for selectionchange on the window, where it is not fired: its red line was most likely the check.
  - A link to a place in the same page: followed from a server, not on a data: page. Written in kit/docs/web-view.md.
  - Real fault: after Control+C the desktop's clipboard holds nothing (also with the Wayland ozone flag). Not repaired: told to kit-coordinator.
- 2026-12-29T11:02Z Read by the coordinator. Dragging over a page's text works, so the fault of the title is not there; the old check most likely listened in the wrong place.
  - What is broken is Copy on Linux: after Control+C in a page the clipboard is empty. Paste into a page, a page's own copy buttons, macOS and x86_64 were not tried.
  - The likely repair is that the app, and not the engine, writes to the clipboard. Three rules for it: only when the person presses Copy or Cut; a page never reads the clipboard by itself; a password field gives nothing.
  - It needs new messages between the app and the engine, so it follows T2054. On main only our demo and our screenshot tool show web pages today.
  - The check and the page of the documentation are on kit/t2342-page-select (69af5bbfa4).
- 2026-12-29T11:02Z assigned: kit-coordinator
- 2026-12-29T11:02Z blocked: T2054: the repair of Copy needs new messages between the app and the engine
- 2026-12-29T11:02Z reworded the title; it was: Web view: a drag over a page's text selects it
- 2026-12-29T15:23Z The check of a real page and the note on what does not work are on main (038043d043). Left: Copy on Linux, and the same on macOS.
- 2026-12-30T02:12Z unblocked
- 2026-12-30T02:12Z It waited for T2054, which is done: the messages between the app and the engine can be extended. Begun again.
- 2026-12-30T02:13Z started
- 2026-12-30T02:23Z Built on kit/t2342-web-copy: the app (backend and framework, not the engine) does Copy, Cut and Paste in a page at the person's key or Edit menu; one new message each way, with a ticket. Unit, stand-in and real-engine checks written. Next: hosted runs on Linux arm64, x86_64 and macOS.
- 2026-12-30T02:44Z Hosted arm64 (run 52662962563): module and engine build, web-view part over the stand-in 0 failed, real-engine page check 0 failed (select, copy, cut, paste, password fields, unasked, link). One unit test read a long text too early; repaired, rerun pending. macOS (run 52663708621): engine and module build, kit-web tests pass; the page check used Linux-only helpers, repaired and rerun.
- 2026-12-30T03:24Z Hosted x86_64 (52667447309): web-view part 0 failed, real-engine page check 0 failed. Before the change (52667492087, x86_64): copy, cut and paste between a page and the desktop all fail; the page pastes only its own. Guards taken out one at a time are each seen red by their unit test, and the password ones by the real-engine check too. macOS: builds and copy work; cut and paste checks into a text box still fail, being looked at.
- 2026-12-30T03:59Z macOS green on hosted (52673561355): select, copy, cut, paste, passwords, link. The earlier misses there were a dialog of the runner's over part of the page. First full kit run (52671772128): all behaviour shards, pictures and conformance green; a lint finding of mine (repaired) and a disk test that joint-78's newer head already repairs. joint-78 joined; full run 52675169660 in progress.
- 2026-12-30T04:21Z Handing over at head 2425c2148a (pushed). Real-page check 0 failed on Linux arm64 (52675229786) and x86_64 (52675255106) at head, macOS 52673561355. Full run 52675169660: finished arm64 jobs green, six behaviour shards and x86_64 still to be read.
- 2026-12-30T04:53Z The four pieces of the web view (T2342, T2685, T2686, T2692) are being joined into one branch, kit/engine-line, on top of the 79th build. They are checked and landed together.
- 2026-12-30T05:04Z Run 52675169660 read job by job: 40 jobs on arm64, x86_64 and macOS, no failure.
- 2026-12-30T05:05Z checked: A drag over text in a page selects it, and Copy takes it, on Linux and on macOS
- 2026-12-30T05:05Z checked: A link to a place in the same page is followed on a page from a server; what holds for a data: page is known and written down
- 2026-12-30T05:05Z checked: A check with the real engine that is seen red without the repair
- 2026-12-30T06:22Z Joined with the other three web view pieces on kit/engine-line (a797838ef0). The real-engine checks of all four passed on hosted arm64 and x86_64. The branch is not landed.
  - One strokes check failed on x86_64 in the branch's own run; a fix to the check (4fb0ef731b) is being rerun.
- 2026-12-30T10:08Z done

## Result

Text copied in a web page reaches the clipboard, and a paste reaches the page. On main with the 80th build of the desktop (2ccd649152).
