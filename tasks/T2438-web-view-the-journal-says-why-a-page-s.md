---
id: T2438
title: Web view: the journal says why a page's process ended
status: done
owner: t2418-web-door
area: kit
created: 2026-12-28
updated: 2026-12-29T00:03Z
parent: T2435
---

## Goal

When a page stops by itself, the web view shows that it stopped, but throws away the reason the engine gives for it.

The app's journal then says nothing. Nobody can tell later on a person's computer whether the page crashed, was ended for want of memory, or was killed.

The engine hands both a status and an error code to `on_render_process_terminated` in `kit/crates/web-cef/src/view.rs`. They go to the app's journal in one line, and nothing of the page does.

Asked for by the base system's coordinator on 2026-12-28, beside T2435.

## Done when

- [x] When a page's process ends, the app's journal has one line with the engine's status and error code, and no address of the page
- [x] Seen on Linux with a page's process ended by a check, for an end by itself and for a kill

## Log

- 2026-12-28T16:57Z started
- 2026-12-28T16:57Z assigned: t2418-web-door
- 2026-12-28T16:58Z Read: the engine program's error output is thrown away unless a trial switch is set, so a line printed there would not reach the journal. Proposed to kit-coordinator that the engine says it over the line and the app prints it; waiting before building. No other engine backend exists.
- 2026-12-28T16:58Z The brief's place does not work: the engine's error output is closed on purpose, so the engine says the reason over the line and the app prints it (go from kit-coordinator: closed list and a number, one line a stop, a bound of 20 a minute).
- 2026-12-28T17:17Z Widened with the base's finding in T2435: the engine's main program can end by itself soon after its first picture. First its own end goes to the journal, then a page's; and a trial that starts it many times is to show the cause.
- 2026-12-28T17:18Z Grown by kit-coordinator (T2435's finding): first the engine program's own end goes to the app's journal (signal or exit code, how long it ran), then the page's end; why 'the web engine is gone' is not in an image's journal; and hosted rounds to make the end happen.
- 2026-12-28T17:25Z Built on kit/t2438-page-ended (106f35671): a page's end said over the line and written by the app (20 a minute at most), and the engine program's own end written by its minder with signal or code and how long it ran. Found: kit-run unsets KIT_WEB_ENGINE_ERRORS, so DL7's engine errors went nowhere (told os-coordinator). Three hosted jobs started: checks on arm64, 40 starts on arm64 and x86_64.
- 2026-12-28T17:51Z Hosted: clippy clean; kit-web 78 and 19 passed. 40 starts of web-probe with a plain page, under our compositor, software drawing: the engine ended by itself in 0 of 40 on arm64 (gh-52349184060) and 0 of 40 on x86_64 (gh-52349215037); an end made on purpose was seen in both (signal 6). Not reproduced. The real engine's check failed on my job's way of finding page processes; repaired and running again.
- 2026-12-28T18:12Z Checks on arm64 (gh-52351775725, 9ad3242e3), PASS: clippy clean; kit-web 78 and 19 passed. Real engine: a kill of the pages' processes wrote 'killed, code 9', chrome://crash wrote 'crashed, code 139', an abort of the engine 'signal 6, after 3.3 s', one line each and nothing of the page. Part web-view 39 passed, 0 failed. With the two prints taken out: those lines gone, web.killed.journal and web.list.journal red, the unit test red; with the bound taken out its unit test red.
  - An older engine and an older app were seen by unit tests only, not by running old programs: a state without the reason reads as none and writes no line; a field this side does not know is ignored.
  - No line can be written for a page the app does not have: such a message already ends the line.
  - Where 'the web engine is gone' goes: it is in the unit's journal (t-page-stops saw it); the first read was too early. A macOS run of kit-web is going (gh-52355349071).
- 2026-12-28T18:15Z Journal lines ready: kit/t2438-page-ended 9ad3242e3. macOS kit-web 49 and 20 passed (gh-52355349071). Exact form sent to os-coordinator; report and a proposal for software drawing sent to kit-coordinator, nothing built for it.
- 2026-12-28T18:15Z The journal's lines on an engine and on pages' processes that end by themselves are read and accepted for the 66th build (kit/t2438-page-ended 9ad3242e3). Drawing in software where the app itself does is the proposal for the cause; it is proven on the image first, then built.
- 2026-12-28T18:18Z Proposal (software drawing): cost and 80 interleaved starts, with a card without 3D (vgem), running: gh-52356385283 arm64, gh-52356404984 x86_64, trial branch kit/t2438-software (never for main).
- 2026-12-28T18:46Z T2438 cost of --disable-gpu, measured (hosted, virtual card with no 3D = vgem as card0+renderD128, not the image's virtio; 3 runs each way, in turns; gh-52356385283 arm64, gh-52356404984 x86_64, both PASS). Medians, as is -> disabled.
  - Scrolling a long page: 60 frames/s both; frame to frame 16.9->16.7 ms (arm), 17.0->17.0 (x86); app's callback to submit 7.1->7.8 and 8.5->8.7 ms; one wheel step to its frame 6.2->7.6 (arm), 6.2->5.5 (x86): noise or near it.
  - Processor, the engine's programs while scrolling: about 30-40% of a core both ways (ps counts whole seconds, so steps of 10%); the other ~300% is our own painter on llvmpipe.
  - Memory, all programs: less when disabled. Heavy page 917->850 MiB (arm), 676->645 (x86); animating 868->747, 593->564.
  - WebGL: the page is told it has none (webgl2 and webgl both null), BOTH ways on this card. So on such a machine the switch takes nothing away; it does not 'go on slowly'.
  - 40 starts each way in turns, per architecture: 0 ended in either. The early end does not show on this card, so this is no proof for or against; that is still the image's run.
  - Limit: without the switch this card already gives the engine no 3D, so this compares software with software. A machine with a real card is untouched by the proposal. Nothing built in the product. Trial branch kit/t2438-software (ee9d6da21) changes box.sh: never to be merged.
- 2026-12-28T18:52Z Next, a trial on the image, 40 starts each: as is, and with a page drawn without shared textures where the computer draws in software.
- 2026-12-28T18:54Z A page is drawn without shared textures where the computer draws in software: commit 4929649496 (engine only, for the image's proof) sent to OS. Cost of it measuring: gh-52362850857, gh-52362867057.
- 2026-12-28T19:10Z A page is drawn without shared textures: 4929649496 builds and costs nothing measurable on a hosted runner (both processors), where pictures already came as memory either way; the image run decides.
- 2026-12-28T20:50Z Waiting on OS's image run of 4929649496 (a page drawn without shared textures against as it is today); nothing to do on this side until its answer. The journal lines (9ad3242e3) are accepted and ready to land.
- 2026-12-28T20:50Z Joined for the 66th build of the desktop: the journal's lines on why a page's process ended. Nobody works on it until that build is on main; what the journal then says decides the next step.
- 2026-12-28T21:03Z The image's trial is read: a page is drawn without shared textures where the computer draws in software. It is made for real now, for the 67th build.
- 2026-12-28T21:05Z The real change (a page is drawn without shared textures where the computer draws in software): kit/t2438-software-pages c79de0d0ed; checks running (gh-52385488225, gh-52385503994 and the branch's kit run).
- 2026-12-28T21:45Z Both steps on kit/t2438-software-pages b4a37465d4, proven with the real engine on hosted runners (gh-52385488225, gh-52385503994, gh-52389907414); the branch's kit run 52389895490 is going.
- 2026-12-28T22:01Z Both steps are on the tree of the 67th build (b4a37465d4), read by the coordinator. One line of the macOS job is still to be explained (os.window.hover), and is run again.
- 2026-12-28T22:45Z The one red on the Mac (a menu's hover, no web view in it) was green on the rerun of the same commit.
- 2026-12-28T23:09Z In the 67th's joint tree (kit/joint-67), whose whole runs are going; closed once it is on main.
- 2026-12-29T00:03Z checked: When a page's process ends, the app's journal has one line with the engine's status and error code, and no address of the page
- 2026-12-29T00:03Z checked: Seen on Linux with a page's process ended by a check, for an end by itself and for a kill
- 2026-12-29T00:03Z done

## Result

On main with the sixty-seventh build (d3b0f05777). When a page's process or the engine ends, the app's journal has one line with the status and the code, and nothing of the page.

Pages are drawn without shared textures where the computer draws in software. The base's trial on an image chose this.
