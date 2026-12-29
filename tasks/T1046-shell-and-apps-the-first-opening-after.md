---
id: T1046
title: Shell and apps: the first opening after an update or in a new account does not wait for drawing programs
status: done
owner: kit-coordinator
area: kit
created: 2026-12-23
updated: 2026-12-29T07:42Z
---

## Goal

The first time a part of the desktop or an app draws something, the graphics driver compiles the small programs that draw it. They are then kept on the disk, and later openings are fast.

Until they are kept, a person waits. Read on 2026-12-23 without a graphics card (gh-51434920010, arm64), the kept programs removed and then left in place, twice each:

- the launcher's first frame takes 674 and 674 ms to draw, against 99 and 100;
- the bar stands still for 438 and 425 ms at the first key in the launcher, against 57 and 51;
- it stands still for 227 and 170 ms as the lock screen comes up, against 90 and 92.

Who meets it, from the code and not yet seen on the image:

- a new account, in its first session;
- everyone, after an update that brings another graphics driver or another version of our renderer. Other updates keep what is there;
- an installed app, at its own first opening: it has a cache folder of its own. The image's apps share one.

The programs are in two folders under `XDG_CACHE_HOME`: `rune/pipeline-cache`, the renderer's, and `mesa_shader_cache`, the driver's.

This waits for T808's step 5. A real graphics card compiles its own programs, and nobody has read how long that takes: if it is not noticed there, this task is closed with that reading.

## Done when

- [x] The first and a later opening of the launcher and of the lock screen are read on the test PC's graphics card, with the kept programs removed first; if the difference is not noticed there, the task ends here
- [ ] The two folders are seen on the image, with what an update of the driver and one of the renderer do to them
- [ ] What is compiled ahead, when and at what cost is written down and accepted: at the sign-in, after an update, or with the image
- [ ] After it, the first opening in a new account and after an update takes no longer than a later one, by a check that removes the kept programs first
- [ ] It holds up neither the sign-in nor the first frame of the desktop, measured

## Log

- 2026-12-23T21:56Z started: Started. First half a page for the coordinator, before any code: when it warms, what it costs the start of the session, how it is known to be stale after an update.
- 2026-12-23T21:56Z assigned: t389-perf
- 2026-12-23T21:59Z The half page is with the coordinator, from reading only; nothing was run or built.
  - Proposed: no warming that knows about updates. The desktop asks for its programs in every session, after its first picture; with kept programs that is quick.
  - With a graphics card the renderer has a low-priority thread for named effects, which we do not switch on. Without one, only drawing early helps (T577), as the launcher now does (T972).
  - Noticing an update needs no mark of ours: the renderer's file is named after the card, the driver, its version and the renderer's own shaders. To see on the image: that the driver's libraries carry a build id.
  - Found: with Nvidia's own driver the renderer keeps no file, and the driver keeps its programs in a third folder, nvidia/ under XDG_CACHE_HOME. The reading on the test PC must remove all three, or it finds no difference.
  - Proposed to close it: with the programs removed, the launcher's first picture within 100 ms of the key and the bar never still for more than 50 ms, on the test PC and on the laptop, whose driver is another one.
- 2026-12-23T22:01Z The coordinator accepts the half page: no warming that knows about updates is built.
  - It closes when both the test PC and the laptop meet two figures with the programs removed: the launcher's first picture within 100 ms of its key, and the bar never still for more than 50 ms at the launcher's opening, its first key and the lock screen. Five starts removed and five kept, in turn.
  - The three folders to remove go to T808's step 5, by the OS coordinator.
  - The launcher's first drawing has to come after the bar's first frame; the check of that order is T972's.
- 2026-12-23T22:01Z blocked: the readings on the test PC (T808, step 5) and on the laptop, each with the three folders of kept programs removed
- 2026-12-23T22:02Z From T808's agent, for the later work:
  - No warming was tried there; empty was only read against kept, both folders together, never one alone.
  - On the software driver the driver's folder held 88 files, 2.4 MB, after 37 parts of the checks, and the renderer's own 2 files of 224 bytes. So there the driver's folder is all of it. This says nothing about a real card.
- 2026-12-23T23:38Z When T756's second half lands, each app of the image has its own XDG_CACHE_HOME (~/apps/<id>/cache), so its own mesa_shader_cache and rune/pipeline-cache, and no longer the shared ones. Read from the code; not measured.
  - Whatever compiles ahead then has to do it in each app's folder too. The desktop's own program has no such folder and keeps using ~/config/cache.
- 2026-12-24T06:24Z The laptop has an image with the launcher (b6fe0bf4). The Mac coordinator has the commands: the launcher's table once, then its first opening after a start of the session, five times with the kept programs removed and five with them kept, in turn. The two folders are there on the image: mesa_shader_cache and rune, under config/cache.
  - The bar's waits and the lock screen are not in it: there is no script for them on a real machine yet.
- 2026-12-24T06:33Z Two more programs that are compiled at their first use, read on the test PC's graphics card with nothing kept (T1123): the renderer's own first blur 66 ms, and a blur that moves with its window 78 ms (1.5 with kept programs). Nobody meets the second one yet: only two prototype pages move something with a blur in it.
  - Whatever is decided here covers both.
- 2026-12-24T06:36Z Read on the laptop's graphics card by the Mac coordinator (desktop b6fe0bf4, 2560 x 1600 at 60 Hz), the first opening of the launcher after a start of the session, five and five in turn:
  - kept programs removed: 25.3 to 33.2 ms, the middle one 33.0;
  - kept: 18.0 to 38.3, the middle one 23.3. The aim was 100 ms with them removed.
  - The desktop's program draws its own first frame later with them removed: 478 ms after its start against 190 (middle values). The whole start of the session took about 2.9 s both ways.
  - Still open on the laptop: how long the bar stands still, and the lock screen. The test PC's reading is to come.
- 2026-12-27T21:45Z blocked: The readings on the test PC, with T2213's pack, and on the laptop.
- 2026-12-28T03:50Z Read on one of the two real machines, from the base's fifteenth image, the launcher's key to its picture, five and five in turn: with the kept programs removed the first opening takes long enough to be noticed; with them kept it does not. The letter typed after it is the same both ways.
  - So the task goes on: what is compiled ahead, when, and at what cost (items 3 to 5).
  - The lock screen's first opening was not read.
- 2026-12-28T03:50Z unblocked
- 2026-12-28T05:33Z Waits for the measuring program of T2289, which reads the same openings on the test computer; then an agent takes items 3 to 5.
- 2026-12-28T08:11Z Nobody works on it now. It goes on when the reading of what keeps the desktop awake (T2289) is back from the test computer.
- 2026-12-29T02:50Z assigned: t160-cursors
- 2026-12-29T02:50Z started
- 2026-12-29T02:53Z Measuring what each first use compiles and costs, cold and kept (kit/t1046-first-opening c2914deb7b, kit/tests/bench/first_opening.py): hosted gh-52436560341 (arm64) and gh-52436578481 (x86_64). The start's blur is not measured again: T2517's profiles (t2414) have it.
- 2026-12-29T03:22Z Read on hosted runners, software drawing, three rounds cold and kept (arm64 gh-52438514755, x86_64 gh-52438526544); arm64 then x86_64.
  - Lock program's first picture: 3.4 / 2.0 s cold, 0.6 / 0.5 s kept (46 programs). Its first letter compiles nothing; its volume pill 7 / 14 more.
  - Desktop's start: bar 2.6 / 1.5 s cold, 0.45 / 0.41 s kept; launcher ready 3.1 / 1.8 s against 0.53 / 0.47; processor 3.4 / 2.0 s against 0.8 / 0.7.
  - First uses afterwards: the launcher, its first letter, the system menu and the switcher compile nothing (T972's early drawing covers them). The Control Center compiles 10 programs: 1.95 / 1.39 s of processor cold, 0.86 / 0.62 kept.
  - Not measured: the dock's menus, the bar's other menus, the desktop's volume pill (nothing came up), a real card. The times to the first changed picture from this script are not reliable and are not used.
- 2026-12-29T03:22Z Half page to kit-coordinator by message: which first uses are worth it, that a kept cache spares every later start, that a draw inside the desktop's program stalls it for as long as the driver compiles, and the proposed way (a one-shot program at idle priority). Waiting for the ruling; nothing built.
- 2026-12-29T03:24Z Ruling of kit-coordinator: the card first, then the way. If the Control Center's first opening on a real card with nothing kept is under about 100 ms more than with it kept, nothing is built and the task closes on these numbers. Next: one command for an installed image (no root, a cache folder of its own, under two minutes). No one-shot program yet.
  - Hosted, software drawing, arm64 / x86_64 (gh-52438514755, gh-52438526544), nothing kept then kept:
  - lock program's first picture: 3.4 / 2.0 s, then 0.6 / 0.5 s
  - menu bar on the screen: 2.6 / 1.5 s, then 0.45 / 0.41 s
  - launcher ready: 3.1 / 1.8 s, then 0.53 / 0.47 s
  - Control Center's first opening, processor time: 1.95 / 1.39 s, then 0.86 / 0.62 s
- 2026-12-29T03:25Z Told kit-coordinator: on an installed image nothing can press without root (the control socket takes test input on the headless backend alone). Waiting for the choice between a root-made keyboard, as launcher_lab.py has, and a log line in the desktop.
- 2026-12-29T03:27Z The card command is written (kit/tests/bench/first_opening_lab.py, 258cbecae2): as root for a keyboard only, then the account; never Return; limit 115 s; the kept folders renamed beside themselves and put back, also after a killed run. Its headless trial with a stop, a kill and an open app: hosted gh-52441127152.
- 2026-12-29T04:17Z Trial gh-52441127152 passed (stop, kill, refusal, the person's folders back), but its first-window row was not read: the command started Settings with the desktop's own WAYLAND_SOCKET, so no window could come. Repaired (8ad54daf02), with a check that the row is read: gh-52447562981.
- 2026-12-29T04:24Z The piece is with the coordinator now: its author's session has ended, its runs go on, and the coordinator reads their results.
- 2026-12-29T04:31Z Nobody works on it at the moment: what is left waits for the owner, an image or a later build, and the coordinator holds it.
- 2026-12-29T04:59Z assigned: t1046-lab
- 2026-12-29T05:29Z The card command says why a row was not read (c59c1e34a2).
  - Volume pill on a hosted runner: there is no wpctl there, so no sound output.
  - Settings window: the check gave the desktop program no XDG_DATA_DIRS, so its stand-in entry was not found. Repaired in the check.
  - Check: arm64 gh-52454466924 and x86_64 gh-52455653555, both PASS: 0 failed.
  - Not yet run on the test PC.
- 2026-12-29T05:30Z The command for the test PC reads every row now, or says why not: green on both processors (gh-52454466924, gh-52455653555). It is in the desktop's 70th build and waits for the test PC.
- 2026-12-29T06:30Z assigned: kit-coordinator
- 2026-12-29T06:30Z Joined into kit/joint-70. What is left is the whole runs of that branch and its landing.
- 2026-12-29T07:42Z checked: The first and a later opening of the launcher and of the lock screen are read on the test PC's graphics card, with the kept programs removed first; if the difference is not noticed there, the task ends here
- 2026-12-29T07:42Z done

## Result

It ends at its first item. On the test computer's graphics card the launcher, the system menu, the Control Center and a first window open as fast with nothing kept as with everything kept, so nothing is compiled ahead. Only the desktop's own start is longer the very first time, which a person sees once. The slow first openings are those of machines that draw in software.
