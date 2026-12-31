---
id: T2918
title: Terminal control: the measured size before a session is attached
status: in-progress
owner: terminal-first-size
area: kit
created: 2026-12-31
updated: 2026-12-31T10:01Z
parent: T2916
---

## Goal

Terminal connects to a session at 24 rows and 80 columns and tells the real size only afterwards. The program in it draws itself twice, which can be seen, and an older session is redrawn at the wrong width (T2916).

The control knows its size as soon as it is laid out, but does not say it before the session is live, on purpose: during a replay nothing may reach the program.

This adds one call for the app: the view's size at its first layout. The app then connects with it. The other half, the order of sizes in a session's kept output, is T2917.

## Done when

- [ ] An app is told the columns and rows of a terminal's view at its first layout, before it connects to a session, and nothing of it reaches the program
- [ ] A replay stays as it is: it tells no size, answers no question and rings no bell
- [ ] Checked on both processors, red without the change

## Log

- 2026-12-31T09:57Z From the apps coordinator: a tab that was saved and is not shown has no size until it is visited; the call must end when its tab is closed, and must never connect late by accident.
- 2026-12-31T10:00Z started
- 2026-12-31T10:00Z Built on the branch kit/terminal-first-size: the handle has measured(), and after a replay the program is told the view's size only when the session did not say the same one. A view change during a replay now waits for its end. Unit tests of the handle: 4 red without the change, 25 pass with it. Hosted checks on both processors next.
- 2026-12-31T10:01Z Pushed decb0bef62. Hosted checks started on both processors (gh-52944274003 arm64, gh-52944299207 x86_64), and a red run with the two new rules taken out (gh-52944330759).
