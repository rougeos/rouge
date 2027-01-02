---
id: T3210
title: Terminal: the first open starts a shell instead of showing the list
status: in-progress
owner: apps-coordinator
area: apps
created: 2027-01-02
updated: 2027-01-02T10:21Z
blocked: On kit/apps-99 for desktop 99, then a look at it on an installed image
parent: T507
---

## Goal

Opening Terminal for the first time gives a shell, not a list to choose from.

On installed images 46 and 47 the first open shows Development Environments with the button New Shell, every time. The code only chooses a session that exists already; with none it waits.

The owner, 2026-12-30, on T507: "When opening a new terminal, we just either start a new terminal in the first session, or we restore where you were last time."

- With an environment there and no session, a shell starts in it, also when the environment is stopped.
- A download is large, so it still needs a press.
- The list stays for choosing another environment, and for when something went wrong.

## Done when

- [x] With no session yet, opening Terminal starts a shell in the first environment, with no press
- [x] An environment that first has to be downloaded, and a start whose outcome is not known, still wait for a press, and nothing is started twice
- [x] With sessions there, Terminal opens where it was, as today
- [ ] Tested on both processors, and seen on an installed image

## Log

- 2027-01-02T08:30Z started: Agent began on branch kit/t3210-terminal-first-shell: T3210 first, then the second step of T3128
- 2027-01-02T08:32Z Built: with nothing saved and no shell in any environment, the first list read starts one shell in the first environment, by the same path as a press. Not for a download, Developer Mode off, a saved layout, or a saved state that cannot be opened (a second Terminal). Types pass; 144 Terminal tests pass here, 11 of the new ones fail without the change.
- 2027-01-02T08:35Z Hosted jobs started on both processors at e20d9c7ea8: Terminal tests and types (53273010590 arm64, 53273016720 x86_64), window checks of keys and columns (53273023241 arm64, 53273029452 x86_64).
- 2027-01-02T08:35Z For OS: the installed-image check of Terminal (os/tests/integrity_play.py) presses New Shell. It still holds while the first environment (Development) is not downloaded; with it downloaded, Terminal opens a shell there by itself and that step would fail.
- 2027-01-02T08:46Z checked: With no session yet, opening Terminal starts a shell in the first environment, with no press
- 2027-01-02T08:46Z checked: An environment that first has to be downloaded, and a start whose outcome is not known, still wait for a press, and nothing is started twice
- 2027-01-02T08:46Z checked: With sessions there, Terminal opens where it was, as today
- 2027-01-02T08:46Z Hosted checks at e20d9c7ea8 pass on both processors: 154 Terminal tests and types (53273010590, 53273016720); keys and columns in real windows, 57 checks each (arm64 53273272392, x86_64 53273760577). The first x86_64 window run (53273277661) stopped in the close-at-once check: the test did not expect the app to be gone already; it passed on the rerun. Left: seen on an installed image. Ready for the coordinator.
- 2027-01-02T08:47Z Read by the coordinator: good, with one change asked. After a restart of the computer the old shells have ended and the list would show again; a shell is to start there too, as the owner said. OS is told of a step in its own test that depends on the list.
- 2027-01-02T08:47Z OS changes its own test step in the image that takes desktop 99. It is to be told when this lands.
- 2027-01-02T08:49Z Changed as asked: a new shell also when everything kept has ended (after a restart, a failed or abandoned first start), in the environment of the shell that was in front, else the first. The key check's close race is repaired. cb346c01b9 and c7bc3854be pushed; 163 tests and types pass here. Hosted jobs running on both processors, the key check six times in each.
- 2027-01-02T09:06Z Hosted checks at c7bc3854be pass on both processors: 163 Terminal tests and types (53274415065 arm64, 53274419640 x86_64); window checks, the key check six times in a row and the columns once, no failure (53274424318 arm64, 53274429047 x86_64). Left: seen on an installed image. Ready for the coordinator.
- 2027-01-02T09:06Z Read by the coordinator and taken for desktop 99: kit/t3210-terminal-first-shell at c7bc3854be. After a restart of the computer a new shell starts too, in the environment that was in front.
  - 163 tests and the key checks, six times in a row, pass on both processors (53274415065, 53274419640, 53274424318, 53274429047).
  - One rare case stays: a shell in a running environment that does not answer within half a second is missing from the list. Were it the only one, a new shell starts beside it. Nothing is lost: it shows again at a later reading.
  - Left: a look at it on an installed image.
- 2027-01-02T09:06Z checked: With no session yet, opening Terminal starts a shell in the first environment, with no press
- 2027-01-02T09:06Z checked: An environment that first has to be downloaded, and a start whose outcome is not known, still wait for a press, and nothing is started twice
- 2027-01-02T09:06Z checked: With sessions there, Terminal opens where it was, as today
- 2027-01-02T09:06Z blocked: On kit/apps-99 for desktop 99, then a look at it on an installed image
- 2027-01-02T09:07Z The rare case has a task of OS's: the list will say when it is not whole (T3216), and Terminal then waits instead of starting a shell. Not done until then: asking a second time after a second, which OS offered. It would make every first open after a restart a second slower, for a case in which nothing is lost.
- 2027-01-02T10:21Z On main with desktop 99, 8cc0762e0b. Left: seen on an installed image that has it.
