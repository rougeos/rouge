---
id: T1046
title: Shell and apps: the first opening after an update or in a new account does not wait for drawing programs
status: in-progress
owner: t160-cursors
area: kit
created: 2026-12-23
updated: 2026-12-29T02:53Z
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

- [ ] The first and a later opening of the launcher and of the lock screen are read on the test PC's graphics card, with the kept programs removed first; if the difference is not noticed there, the task ends here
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
