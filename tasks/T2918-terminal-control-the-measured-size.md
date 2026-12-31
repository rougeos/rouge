---
id: T2918
title: Terminal control: the measured size before a session is attached
status: done
owner: kit-coordinator
area: kit
created: 2026-12-31
updated: 2026-12-31T16:42Z
parent: T2916
---

## Goal

Terminal connects to a session at 24 rows and 80 columns and tells the real size only afterwards. The program in it draws itself twice, which can be seen, and an older session is redrawn at the wrong width (T2916).

The control knows its size as soon as it is laid out, but does not say it before the session is live, on purpose: during a replay nothing may reach the program.

This adds one call for the app: the view's size at its first layout. The app then connects with it. The other half, the order of sizes in a session's kept output, is T2917.

## Done when

- [x] An app is told the columns and rows of a terminal's view at its first layout, before it connects to a session, and nothing of it reaches the program
- [x] A replay stays as it is: it tells no size, answers no question and rings no bell
- [x] Checked on both processors, red without the change

## Log

- 2026-12-31T09:57Z From the apps coordinator: a tab that was saved and is not shown has no size until it is visited; the call must end when its tab is closed, and must never connect late by accident.
- 2026-12-31T10:00Z started
- 2026-12-31T10:00Z Built on the branch kit/terminal-first-size: the handle has measured(), and after a replay the program is told the view's size only when the session did not say the same one. A view change during a replay now waits for its end. Unit tests of the handle: 4 red without the change, 25 pass with it. Hosted checks on both processors next.
- 2026-12-31T10:01Z Pushed decb0bef62. Hosted checks started on both processors (gh-52944274003 arm64, gh-52944299207 x86_64), and a red run with the two new rules taken out (gh-52944330759).
- 2026-12-31T10:17Z Checks on both processors: everything passed but one older test that did not expect the new notice (fixed; the whole core tests are green on x86_64 since). Window check: the shell gets one size; with the old rule put back it gets two, and three core tests are red. A replay with 256 sizes is being measured for the sessions work (T2917).
- 2026-12-31T10:22Z Replay with 256 size changes over a full history: 0.2 s (arm64) to 0.36 s (x86_64) until read, against 5 ms with one size; the window waits 2 ms at most for a drawing meanwhile. About 1 ms a change, so up to about 70 changes stay under 100 ms. Final checks green; docs and change note written. Ready for the coordinator.
- 2026-12-31T10:22Z checked: An app is told the columns and rows of a terminal's view at its first layout, before it connects to a session, and nothing of it reaches the program
- 2026-12-31T10:22Z checked: A replay stays as it is: it tells no size, answers no question and rings no bell
- 2026-12-31T10:22Z checked: Checked on both processors, red without the change
- 2026-12-31T10:28Z Red run on x86_64 too (gh-52947370806): with the two rules taken out, the same three core tests and the one-size window check fail. Head b9a6ba3168.
- 2026-12-31T10:29Z Red run on x86_64 too (gh-52947370806): with the two rules taken out, two core tests and the one-size window check fail (the third failure of the arm64 red run was the older test, since fixed). Head b9a6ba3168.
- 2026-12-31T10:44Z Read by the coordinator and accepted for the 86th build.
- 2026-12-31T11:50Z assigned: kit-coordinator
- 2026-12-31T11:50Z The work is finished and joined with the other pieces of the next desktop build (86). It waits for that build's full runs and its landing; no agent is at work on it.
- 2026-12-31T16:42Z done

## Result

A terminal says how many columns and rows it has before what runs in it is started.
On main in build 86 (77bfc5ef59); its whole runs were green on both processors (desktop 52989870705, kit 52989867073).
