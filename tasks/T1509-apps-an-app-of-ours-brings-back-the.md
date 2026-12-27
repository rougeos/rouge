---
id: T1509
title: Apps: an app of ours brings back the windows it had (T426, step 4)
status: done
owner: kit-coordinator
area: kit
created: 2026-12-24
updated: 2026-12-26T18:01Z
parent: T426
---

## Goal

After a restart each app of ours is to come back with the windows that were open (T426, D242).

The desktop's half is built (step 3): it keeps which windows were open, and answers an app that asks for its own. This is the framework's half: the question, one launch named `restore`, and the launches that wait for it.

The design is in `kit/docs/proposals/restoring-apps.md`, "What an app of ours writes", "How `restore` reaches it" and "What step 4 finds".

## Done when

- [x] On our desktop an app of ours that is started again brings back the windows it had, by one launch 'restore' that names them, whoever started it
- [x] A launch that comes with the start or meanwhile (a file, a link) waits until the windows are back, 3 seconds at most, and opens nothing twice
- [x] An app that is not told of any window starts exactly as today, and so does every app on another desktop, in a sandbox and on macOS, with no time added
- [x] Files brings back the windows it had open, on its real start
- [x] Each check is seen to fail with its fault put back

## Log

- 2026-12-24T22:31Z assigned: t1509-restore-launch
- 2026-12-24T22:31Z started
- 2026-12-24T22:31Z Started on kit/t1509-restore-launch from 53550531c.
- 2026-12-24T22:37Z Read the design and the compositor's side. Plan: the question on a connection of its own (a windowless start has no window yet), brought after a roundtrip on the windows' connection; the launches held in launches.rs; Files shows its window at its first launch.
- 2026-12-24T22:51Z Built and pushed e347975c0 (Rust not compiled before the push): runs started, hosted job 51681433747 and a whole kit run with x86_64 and macOS.
- 2026-12-24T23:06Z Hosted job 51681433747: the Rust builds, kit-core and launches tests pass, React 184 and Files 660 Node tests pass. It had no compositor, so the new checks were not judged there; kit run 51681437881 is in progress.
- 2026-12-24T23:19Z Kit run 51681437881: restore and Files checks mostly green on our compositor; red were a check that removed the record too late, restore answered before a late handler had it (fixed, with a test), and the base's lock rule (the coordinator's fix merged). Head 2443cd322: new kit run started, and hosted job 51685145475 puts each fault in.
- 2026-12-24T23:55Z Hosted job 51685145475: restore.py 13 of 13 and Files back.py 3 of 3 clean; each of 12 faults put in turned its check red. 20 starts against the base: first frame median 84 ms base, 85 ms branch, same launches. Waiting for the kit run at 2872e158.
- 2026-12-25T00:26Z Built and checked, ready for the coordinator. Kit run 51688593561 on 2872e158 passed on arm64, x86_64 and macOS; the 16 restore and Files restart checks passed on both Linux architectures.
- 2026-12-25T00:26Z checked: On our desktop an app of ours that is started again brings back the windows it had, by one launch 'restore' that names them, whoever started it
- 2026-12-25T00:26Z checked: A launch that comes with the start or meanwhile (a file, a link) waits until the windows are back, 3 seconds at most, and opens nothing twice
- 2026-12-25T00:26Z checked: Files brings back the windows it had open, on its real start
- 2026-12-25T02:06Z Nothing running: the report is with kit-coordinator (agentcom 10138); waiting for it to accept, and for step 3 to land first.
- 2026-12-25T03:46Z blocked: Built and checked; waiting for kit-coordinator to accept (report: agentcom 10138) and for step 3 to land first. No agent work is running.
- 2026-12-25T05:23Z checked: An app that is not told of any window starts exactly as today, and so does every app on another desktop, in a sandbox and on macOS, with no time added
- 2026-12-25T05:23Z checked: Each check is seen to fail with its fault put back
- 2026-12-25T05:23Z Read whole and accepted by the coordinator, with the choices the page had left open: a start by a press gets `restore` and then its `activate`; the windows count as back once `restore` is answered and each open window has its name; `restore` takes the start's `activate` away also when its list is empty.
  - Item 3: where the desktop has nothing to tell (another desktop, a sandbox, macOS), nothing is asked and the launches go out as before. 20 starts: the first frame in the middle at 84 ms before and 85 ms with it, which is no difference.
  - Item 5: 12 faults put back, each caught by its line (51685145475).
  - It lands after step 3 (T426), which waits for its outside reading.
- 2026-12-25T05:23Z assigned: kit-coordinator
- 2026-12-25T06:50Z Two races to look at when this lands, from T1522's agent (read in the code, not run):
  - The compositor goes away during the one question of the thread `kit-restore`, while the renderer closes its own display.
  - The same for the thread `kit-material`, left open since T623.
- 2026-12-26T06:04Z Merged with today's main and with step 3's new head (7051073c9). One conflict, in the list of changes. Plain tests pass.
  - Both whole checks run on this tree, on arm64: the framework's and the desktop's.
- 2026-12-26T06:25Z The framework's whole check on the merged tree (7051073c9, arm64, run 51906731747), read by the coordinator: every job green, 0 red. Every name main has on arm64 and macOS 15 is there, and 16 new ones of this task (`restore.*`, `files-restore.*`). x86_64 and macOS 27 run at the landing. It waits with step 3 for the second outside reading.
- 2026-12-26T17:17Z Files' half (T1684) is on the joint tree kit/joint-hh-2. Types right, the plain tests of the three groups 0 fail; a trial of the restart under our compositor is running on arm64.
- 2026-12-26T17:34Z Two trials on arm64 are green: an app of ours with two windows gets them back in its places, and Files brings back its folder after a restart (gh-51980496030, gh-51981271857). The whole runs are running.
- 2026-12-26T18:01Z done

## Result

On main with the thirtieth build (4f3325d13).

At its start an app of ours is told which of its windows were open when the session ended, and shows them again, each in its place. A file or link that comes meanwhile waits until they are there, three seconds at most, and nothing is opened twice.

Files uses it: it brings back its folder from the first picture on (T1684). Several windows of Files come with T1709.

Checked on both processor types; an app that is told of no window starts as before, also on macOS.
