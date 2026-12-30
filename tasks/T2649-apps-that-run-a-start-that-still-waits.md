---
id: T2649
title: Apps that run: a start that still waits for the person's answer is not running yet
status: done
owner: kit-coordinator
area: kit
created: 2026-12-29
updated: 2026-12-30T00:34Z
parent: T2412
---

## Goal

Task Manager shows an app as running while the desktop still asks whether it may start (seen on image 28, job 52584505153: 2.2 MB, which is Flatpak's own program waiting for the answer).

The session's service manager calls such a unit running, as Flatpak's program does run. `apps.runs` and `apps.copies` pass that on. They should say `starting` until the app itself has been started in its sandbox.

To find out first: what says so reliably and cheaply. The candidates are Flatpak's own record of a sandbox that is up, and the permission service, which knows each start that waits.

## Done when

- [x] A start that waits for the person's answer is starting in apps.runs and apps.copies, and running once the app is there; a no ends it with no word of a fault
- [x] An app that is no Flatpak is as before, and nothing is read again and again to know it
- [x] A check is red without it; tried on an image by Apps

## Log

- 2026-12-29T19:28Z The contract, agreed with the Apps coordinator: a launch that still waits for the answer is in neither `apps.running` nor `apps.copies` until the app has started, also when another copy of the same app runs. `apps.runs` alone has a state, and says `starting`.
- 2026-12-29T19:33Z started
- 2026-12-29T19:33Z Choice, before building. What says it: the start's main process. Our Flatpak (patch 0014) asks and waits before it makes any sandbox: no scope and no instance record exist while the question stands, and the same process stays the unit's main process.
  - So the units helper judges a service's start as not started while its main process is 'flatpak run' and in no Flatpak scope. It looks once when the run is new or becomes active, and again when a scope appears, which is a signal it already follows.
  - Not the permission service: it has no list of waiting starts and cannot tie one to a unit. Not the instance record: it is another folder to watch and still needs tying by process.
  - Nothing is hidden for ever: only the unit that 'flatpak run' still sits in is left out; once it is in its scope the scope shows itself. A terminal launch has no app unit while it waits. Anything else that is the main process (no Flatpak) is as before.
- 2026-12-29T19:51Z Built on kit/t2649-waiting (8fe2e129e9): the units helper marks a waiting start, apps.runs says starting, apps.copies and apps.running leave it out.
  - Hosted arm64 gh-52598159426: cargo test 24, 180 and 23 pass; units.py 61 pass, 0 fail; Node tests of appCopies, runningApps, sources, quit and family 63 pass, 1 skipped (no service manager there).
  - Seen red in that run: flatpak run not recognised (3 Rust, units.py 3 fail), a waiting run told as running (2 Rust, 3), not looked at as it comes up (1 Rust), the executor not waited for (2 Rust). On the Mac: the filter in appCopies, the skip and the wait in runningApps, the field in sources, each red once.
  - clippy failed on one byte string in a new test; fixed, run again.
- 2026-12-29T19:58Z Done on kit/t2649-waiting (5e60fa9511), not landed.
  - gh-52600764020 (x86_64, 3c30d465b0): clippy with warnings as errors clean; cargo test 24, 180 and 23 pass; units.py 61 pass, 0 fail.
  - On the Mac at 5e60fa9511: types clean; packages/system 557 pass, 0 fail, 52 skipped.
  - Not verified: a real 'flatpak run' of ours with the question standing, a no and a closed question on an image (items 1 and 3: Apps). No full kit or desktop workflow run.
- 2026-12-29T19:58Z checked: An app that is no Flatpak is as before, and nothing is read again and again to know it
- 2026-12-29T19:59Z Read by the coordinator: right as built, with one change. Flatpak is known by its program's file and not by the name a program gives itself, so that nothing can leave itself out of Task Manager that way. Then it goes into the 76th build.
- 2026-12-29T20:08Z The waiting start is now told by the program's file (e2a96516a1, with kit/joint-76 merged): the image's own flatpak by the file /proc/PID/exe leads to, then 'run' on its command line, both of one process; systemd's executor the same way. A program that only calls itself flatpak run is running at once.
  - gh-52602199121 (arm64) and gh-52602218495 (x86_64): clippy clean; cargo test 24, 181, 23 pass; units.py 62 pass, 0 fail. With the file not looked at: 2 unit tests and 1 units.py check fail on both.
  - Mac: types clean; packages/system 557 pass, 0 fail, 52 skipped.
- 2026-12-29T20:09Z In the 76th build, read by the coordinator. Flatpak is told by the file that runs, compared with the image's own, and whatever cannot be read is shown as running. Both processors: 24, 181 and 23 unit tests, 62 checks of the helper (gh-52602199121, gh-52602218495); red with the file check off. Left: a real question standing on an image, by Apps, once the build is in one.
- 2026-12-29T20:10Z Apps tries it on the first image that has the 76th build, with T506: a second launch beside a running copy, a first question that is closed, and an answer after a minute with the time to the first row.
- 2026-12-29T21:36Z An early trial by the Apps area with the 76th's desktop on arm64: a waiting copy has no row for over a minute, "Don't Open" leaves nothing, and a copy that opens has its row within 0.89 s.
  - One fault: with one copy running, a second start is counted for about 0.1 s ("2 processes"), before the helper knows that it waits for an answer. Repaired in the 77th.
- 2026-12-29T21:40Z Cause seen on a real service manager (OrbStack, systemd 259, the helper itself with a probe): at the first look the main process is in the middle of running flatpak. Its exe is already /usr/bin/flatpak and its command line is still empty (2 of 5 starts), so the look said it is not 'flatpak run'. Repairing in the helper.
- 2026-12-29T21:58Z Repair on kit/t2649-first-event (6ed56132ca): flatpak with an empty command line is being run. A unit not up is not started until it comes up; one that is up has its arguments looked for, 50 times 1 ms apart at most.
  - 300 starts on a real manager: 24 had the empty line at the first look, none at the second.
  - Local: 26 unit tests of the helper's units family pass, clippy clean. Hosted: gh-52622621455 (arm64), gh-52622636161 (x86_64).
- 2026-12-29T22:09Z On main with the 76th (cbe2a7b0b6). Open: the first 0.1 s of a start that waits (kit/t2649-first-event, for the 77th), and the try on image 31 by Apps.
- 2026-12-29T22:25Z First told event repaired on kit/t2649-first-event (6ed56132ca), not landed.
  - gh-52626240894 (arm64), gh-52626257065 (x86_64): clippy clean; cargo test 24, 182 and 23 pass; the 2 new assertions red with the look of before. units.py 61 pass, 1 fail: the-bus-goes.
  - the-bus-goes is flaky without this change too: 4 of 6 runs failed with the old look and 4 of 6 with the new, in an OrbStack machine. It needs its own look.
  - Real manager, 200 starts: first told line without waits in 11 with the old helper, 0 with the new.
  - apps.running and apps.copies unchanged: both already leave out a launch told with waits.
  - Not verified: a real question standing on an image.
- 2026-12-29T22:26Z The first told line is repaired and joined into kit/joint-77 (6ed56132ca), read by the coordinator. What stays: a real question that waits, on an image.
- 2026-12-29T22:56Z Apps tried the repair on a test image with the early 77 build: the first told line still says nothing of waiting, 102 ms long, at both starts.
  - What the person sees is right: no early row, and Cancel works.
  - So the image has another cause than the one repaired. A recording of the first process of a start has been asked for.
- 2026-12-29T22:59Z The recording shows the cause: until the program itself is run, about 20 to 30 ms, the helper may not look at the start's process on the image, and it took that for 'does not wait'. The repair goes by what the service manager says of the unit. It is being built for the 77th.
- 2026-12-29T23:16Z Second cause, from the image's record: a child of the manager has CAP_WAKE_ALARM until its exec, so /proc/PID/exe cannot be read.
  - Repair (9000a46ca0): Type=exec at activating/start waits, without asking /proc. Type is asked for and the line held until the answer.
  - Real manager with the capability (OrbStack, test user, removed after): first line without waits in 150 of 150 starts with the old helper, 0 of 150 with the new. 100 ordinary starts all listed.
  - Some ordinary starts (9 of 100) are now told running up to 0.1 s later (the helper's line gap).
  - Hosted runs: gh-52635124229 (arm64), gh-52635139565 (x86_64).
- 2026-12-29T23:20Z gh-52635124229 (arm64) and gh-52635139565 (x86_64): clippy clean; 24, 184 and 23 unit tests pass; 4 go red without the two rules. units.py 64 pass on arm64; on x86_64 63 pass and the known flaky the-bus-goes. Not landed; Apps repeats it on the image.
- 2026-12-29T23:28Z Second repair read and joined into kit/joint-77 (9000a46ca0): the helper goes by the manager's word until the program is run. On a machine set up as the image is: 150 of 150 first lines wrong before, 0 of 150 after. Apps repeats it on the image.
- 2026-12-29T23:40Z In the desktop's 77th build (7e3426ed22 on kit/joint-77), whose final runs are going.
- 2026-12-29T23:58Z Apps repeated it with the 77th (7e3426ed22) on a test image, arm64: it holds.
  - Five starts were told as waiting from the first line, also over a wait of 64 s. No early row, and no count of two while one copy was open.
  - What stays: the same on an image with this build, on both processors.
- 2026-12-29T23:58Z checked: A start that waits for the person's answer is starting in apps.runs and apps.copies, and running once the app is there; a no ends it with no word of a fault
- 2026-12-29T23:58Z checked: A check is red without it; tried on an image by Apps
- 2026-12-30T00:34Z done

## Result

An app that is being started, or that waits for the person's answer, is told as starting from its first line and never as running too early. On main with the desktop's 77th (904a450a45). Apps tried it on a test image: five starts of five, one of them waiting for 64 seconds. The same on an image with this build is in their own list.
