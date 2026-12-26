---
id: T421
title: Memory: where an app's 85 MB go
status: done
owner: t451-window-align
area: kit
created: 2026-12-22
updated: 2026-12-24T05:05Z
---

## Goal

Know where an app's memory goes before cutting it.

From the weekly performance review (T389): the first app costs 156 MB, each further one 85 to 89 MB, the Tasks app 146 MB; the JavaScript heap is 7 MB of it. A desktop of five shell pieces and two apps is about 670 MB at that rate before anything is open.

A measurement first: one app's memory by mapping (the JavaScript runtime, the renderer, fonts, the accessibility bridge, the text tables), for an app and for a shell piece, then the cuts it shows, ranked.

## Done when

- [x] A table of one app's and one shell piece's memory by what holds it, measured on the image's own build, in kit/docs.
- [x] The cuts it shows, each with what it would save and cost, placed in the plan or left with a reason.
- [x] Checked by the coordinator and on main.

## Log

- 2026-12-22T04:58Z assigned: unassigned
- 2026-12-23T20:21Z assigned: t451-window-align
- 2026-12-23T20:22Z started
- 2026-12-23T20:26Z Started. The plan, and what is taken from others and not measured again:
  - Two readings of the demo, the Tasks app and the desktop's own program: by mapping (what each kind of memory costs), and by holder (a small sampler keeps the call stacks of the allocations still held). The bench is kit/tests/bench/memory.py on kit/t421-memory, first run gh-51430440229 (arm64).
  - From T522: the C library's further pools, with two pools against none, 39 MB of 91 in Messages on arm64, 2 of 52 on x86_64 (runs gh-51425256223 and gh-51425269448).
  - From T581: a node's slot is 3,464 bytes, in a table whose size is a power of two.
  - From T323: on the test PC the graphics drivers are about 108 MB shared out of a piece's 291.
  - Hosted runners' figures are a trial. The table for the page is to come from the image's own build.
- 2026-12-23T20:38Z First reading, a trial on a hosted runner (arm64, gh-51430440229). Private memory at rest: Tasks 148 MB, the demo 69 on the CPU painter, the desktop's own program 146.
  - What holds it, found with the sampler:
  - Freed memory the C library keeps: 33 to 36 MB in Tasks, 38 in the demo, 51 to 52 in the desktop's program.
  - V8's space for new objects: 33 MB in Tasks, 5 in the desktop's program.
  - The software GPU, in use: 50 MB in the desktop's program, under 1 in an app.
  - Next: which settings give it back and at what cost (gh-51432815013), then the same tables on the dev image's own build, which can be read from its registry with no login.
- 2026-12-23T21:07Z The dev image's own build is measured in a job: its Node, module, libraries and apps, unpacked from the registry (gh-51437474434, arm64, image 1.20261223.3842).
  - Private memory at rest, each app with two pools, as decided for T522:
  - Tasks 108 MB. With V8's space for new objects at most 4 MB: 83. With one collection once at rest: 65, a pause of 17 ms on the app's own thread.
  - Files 44 MB, 44 and 39 (9 ms).
  - Tasks as shipped today: 117.
  - Still to come: the desktop's piece of the image, x86_64, and what the smaller space costs on heavy screens.
- 2026-12-23T21:26Z The image's own build read again with the menu bar in it (arm64, 3 starts each, gh-51440016460), private memory at rest in MB.
  - Tasks: 123.5 as shipped, 111.8 with two pools, 87.3 with V8's space for new objects held to 4 MB as well, 68.7 with two pools and one collection at rest.
  - Files: 46.1 with two pools, 46.1, 41.9.
  - Menu bar (a shell piece): 109.9 as shipped, 99.7 with two pools, 99.8, 97.6. The software GPU is in it, as in the desktop's program.
  - The collection stops the app's JavaScript for 9 to 17 ms; the first frame does not change in any arm (Tasks 289 to 313 ms, Files 135 to 141 ms).
  - The build machine has too little disk for a job (14 GB free, a run needs 15). The cost of the smaller space is measured on one hosted runner instead, its arms in turn.
- 2026-12-23T22:02Z What a smaller space for new JavaScript objects costs, and who holds the memory with two pools set (gh-51442321425, arm64, the arms in turn on one hosted runner, 8 rounds of 171 screen switches in the canvas each).
  - Held to 4 MB on the app's own worker: Tasks 117 to 95 MB, the demo unchanged. A switch takes 0.4 to 0.6 ms more at the median and 4 ms more in the slowest tenth; all switches together 4 to 5% more. The worst one went from 26 to 38 ms.
  - Held to 2 MB: Tasks 92 MB, and 6 to 7% more over all switches.
  - The default against itself: within 0.15 ms at the median, so the cost is real.
  - Who holds Tasks' 117 MB, in MB: V8's new objects 33, V8's kept objects 26 (8 in use), the app's own database 11 (it keeps the whole board in memory), freed and not given back 8, our tree and elements 8, the renderer's 6, fonts 3.
  - Who holds the desktop's program's 107: the software GPU 63, V8 17, freed 8, fonts 2.
  - Next: the same on the image for x86_64, and what one collection at rest costs the next switch.
- 2026-12-23T22:14Z The image's own build on x86_64 (gh-51449377715, the same image as on arm64, 3 starts each), private memory at rest in MB.
  - Tasks: 110.5 as shipped, 107.8 with two pools, 83.8 with the 4 MB space as well, 66.4 with two pools and one collection at rest, 65.5 with all three.
  - Files: 44.8 with two pools, 44.6, 40.6, 40.6. Menu bar: 78.1 as shipped, 77.6 with two pools, 77.6, 74.7, 75.2.
  - So once an app collects at rest, the smaller space adds nothing. The collection took 9 to 19 ms.
  - Tasks' first frame came sooner with the smaller space, on both kinds of processor: 302 against 328 ms here, 289 against 305 on arm64. The arms were not taken in turn, so this is a hint and not a result.
  - Running now: what a collection at rest costs the next screen switch (gh-51450733256).
- 2026-12-23T22:21Z From ci-hosted-jobs, seen and not looked into: the same small app (the components' tableOpen fixture, 460 by 420) stands at 68 MB on macOS 27.0.1 and 51 MB on macOS 15.8.3, by the system's own count (its footprint 4 s after the first frame, hosted runners, run 51451543452). The same native module on both.
- 2026-12-23T22:34Z The page is written: kit/docs/records/app-memory.md on kit/t421-memory, with its line in the documents' index and the bench's variables in environment.md. Ready for the coordinator.
  - What a collection at rest costs (gh-51450733256): the first change of screen after it takes 2.2 ms more at the median, and one in ten 5.5 ms more or longer. It stops the canvas's JavaScript for 27 ms at the median, 54 at worst.
  - The cuts, in the order of what they save, with what is proposed:
  - One collection once an app has been at rest for a while: 41 to 43 MB in Tasks, 4 in Files. Build it first.
  - The desktop's surfaces drawn on the processor where there is no card: about 60 MB in the desktop's program. Leave, it helps only machines with no card.
  - A smaller space for new objects: 22 to 25 MB in Tasks, every change of screen 4 to 5% longer. Leave.
  - Already being landed: two pools (T522), the tree's table (T581).
  - Small, left with a reason: the interface's font held once, freed memory given back, the Tasks app's database on disk (the app's own choice).
- 2026-12-23T22:34Z checked: A table of one app's and one shell piece's memory by what holds it, measured on the image's own build, in kit/docs.
- 2026-12-23T22:34Z checked: The cuts it shows, each with what it would save and cost, placed in the plan or left with a reason.
- 2026-12-23T22:34Z unchecked: The cuts it shows, each with what it would save and cost, placed in the plan or left with a reason.
- 2026-12-24T00:14Z Nothing left to do here: the page is read and accepted by the coordinator and is in the sixth tree; the task closes when that tree lands. The collection it proposes is built in T1086, which adds its figures to the same page.
- 2026-12-24T01:54Z No work is under way here. The task is accepted and closes when the sixth tree lands, whose full run on the exact tree is 51486420154 (the coordinator reads it).
  - Its bench, kit/tests/bench/memory.py, needs one repair in the seventh tree: since T891 Files does not start without a data folder of its own. The repair comes with T1086.
- 2026-12-24T02:26Z checked: Checked by the coordinator and on main.
- 2026-12-24T02:26Z The page is on main in ba195bf99. The first cut, two memory pools, is T522; the second is T566.
- 2026-12-24T04:06Z The page and its bench are on main (ba195bf99). No work is under way here.
  - The second item under Done when is still open, and rightly: on main the page says to build a collection at rest first, which T1086 tried and left out. With T1086's page, in the seventh tree (98fa85581), every cut is either landed, being landed or left with its reason. So this can close when that tree lands.
- 2026-12-24T04:20Z blocked: waits for closes with T1086
- 2026-12-24T05:05Z checked: The cuts it shows, each with what it would save and cost, placed in the plan or left with a reason.
- 2026-12-24T05:05Z done

## Result

Closed with T1086: every cut that the table showed is made or has its own task (two memory pools T522, an element's size T566, a list's records T1145, equal class lists T1100, at rest T1086).
