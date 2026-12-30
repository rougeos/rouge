---
id: T2435
title: Web engine: a page stops by itself in the image test, and the view says so
status: done
owner: os-coordinator
area: os
created: 2026-12-28
updated: 2026-12-30T14:39Z
---

## Goal

DL7 opens a test app with a web view. In the nineteenth's full run (52330790450) the page was drawn and said its title, and then its process was gone before the test did anything to it. The view said "This page stopped." with its Reload button, as it should.

On `main`'s run of the same day (52310576446) the same test passed. Between the two lies the desktop's sixty-second version, in which the web view was reworked.

No app of the image has a web view yet, so nobody meets this today.

## Done when

- [x] What ends the page's process in DL7 is known from the machine's own log, or DL7 has passed 5 times on the same image and the one case is written down with what is known
- [x] If the fault is the web view's, Kit has the smallest example; if it is the test's, the test is repaired and was seen red for a real crash
- [x] DL7, when it fails, prints what the system's log says of the engine's processes

## Log

- 2026-12-28T16:52Z started
- 2026-12-28T16:52Z Branch base/page-stops: DL7 now prints what was said and done when a page process goes away by itself (test only).
- 2026-12-28T16:56Z Five runs of DL6 to DL8 started on the image of run 52330790450: 52341824765, 52341838866, 52341852568, 52341865634, 52341878341. Waiting for them.
- 2026-12-28T17:14Z What a person would meet: the web engine's program, not the page's process, stopped by itself about a second after the page was drawn, so the view said the page stopped. Memory was free. Seen 2 times in 6 on the nineteenth's image. No app of the image has a web view. The cause is being looked for.
- 2026-12-28T17:16Z Seen with records on: it is the web engine's own program that ends, about a second after its first picture, in 2 of 6 tries; memory is not the cause. No app in the image shows web pages yet, so nobody meets it today. Ten more tries say whether it is new, and give the whole record.
- 2026-12-28T17:23Z Kit: the app's start script unsets the variable that keeps the engine's errors, so they were thrown away. DL7 is being changed to start the app with that one name kept.
- 2026-12-28T17:30Z Ten more tries, all good: in all 2 of 11 on the image where it was first seen, and 0 of 6 on the one people have now. Too few to say whether it is new. The next tries keep what the engine itself says when it ends.
- 2026-12-28T17:33Z Ten more starts all passed: now 2 of 11 on the nineteenth's image, 0 of 6 on main's, too few to say it is new. Four runs that keep the engine's errors started: 52348498295, 52348511516, 52348525327, 52348539151.
- 2026-12-28T17:51Z The four runs passed (2 of 15 now), and the engine's error output still went nowhere in them. DL7 on the branch now opens the page up to 40 times and reads the dump's memory too; one run on each image started.
- 2026-12-28T18:08Z Seen on the nineteenth's image and on main's alike, with the same engine build: it is not brought by the nineteenth. The stack and the engine's error line are sent to Kit.
- 2026-12-28T18:14Z DL7's record of the engine's dumps is on base/page-stops, ready for a run when the machines are free. A commit without the many starts, that may land, is on base/page-stops-record (not pushed).
- 2026-12-28T18:15Z Run 52355884699 started to read each of the engine's dumps (image of the nineteenth).
- 2026-12-28T18:15Z base/page-stops-record (0ea0b1567, local only) does not land for now, by the coordinator: too much record for one fault. Once the cause is known, about 60 lines land: the reading of the dumps and the short list of page processes, no tracing.
- 2026-12-28T18:36Z Run 52355884699 read and sent to Kit: it shows which of the engine's programs stopped and where, not yet why. No further run; the record's branch stays local.
- 2026-12-28T18:52Z Found where it ends.
  - The app asks for shared textures also on a computer that draws in software, which does not need them. Kit decides on turning them off there; then the page's test runs 20 times by hand on one image.
- 2026-12-28T19:01Z Proof branch base/page-stops-proof made (local): a page drawn without shared textures where the computer draws in software, in turns with the page as it is. Waiting for the coordinator's word.
- 2026-12-28T19:02Z A page drawn without shared textures where the computer draws in software is being tried against the page as it is, 60 starts each.
- 2026-12-28T20:42Z Waiting for three runs, 40 starts each, where a page is drawn without shared textures where the computer draws in software: 52364177239, 52381526493, 52381542277.
- 2026-12-28T21:01Z Tried on the test machine, 60 starts each: a page is drawn without shared textures where the computer draws in software, against the page as it is. All 120 pages were drawn; the result is with the coordinator.
- 2026-12-28T21:03Z 60 starts each: 2 pages stopped as it is, none without shared textures where the computer draws in software; the first frame takes the same time. Kit was asked to take it in for real, with a restart in software as the second step.
- 2026-12-28T22:43Z Waits for the desktop's sixty-seventh version, which takes the change in: a page is drawn without shared textures where the computer draws in software.
  - Then the page test runs 40 times on an image that has it. Nobody works on this until then.
- 2026-12-29T00:18Z blocked: The repair is in the desktop's sixty-seventh version. The check runs forty times on the first image that holds it, the twenty-third joint branch's.
- 2026-12-30T02:17Z started
- 2026-12-30T02:21Z On base/page-stops-check: a page is drawn without shared textures where the computer draws in software; 3 hosted runs of 20 starts each on main's image of run 52635222414 (desktop 73rd): 52661893087, 52661903684, 52661914558.
- 2026-12-30T02:21Z Found on the way: at the 75th pin (base/joint-30, run 52635974972) the web engine does not compile (web-cef view.rs lacks the frame's new field form); Kit's to repair.
- 2026-12-30T03:17Z 80 starts on main's image with the repaired framework: all drawn, none stopped by itself. A page is drawn without shared textures where the computer draws in software.
- 2026-12-30T03:17Z DL7 now records what the view said and checks its line on a page's process ended on purpose (crashed, code 139); a planted fault turned it red and printed the lines (run 52665047252). Three test commits on base/page-stops-check await reading.
- 2026-12-30T03:18Z checked: What ends the page's process in DL7 is known from the machine's own log, or DL7 has passed 5 times on the same image and the one case is written down with what is known
- 2026-12-30T03:18Z checked: If the fault is the web view's, Kit has the smallest example; if it is the test's, the test is repaired and was seen red for a real crash
- 2026-12-30T03:18Z 80 pages were opened on image 29, one after another: all 80 were drawn, and none stopped by itself. Before the repair 2 in 60 stopped.
  - The cause was the web engine's own main program, which ended. The repair is in the desktop that the images have.
  - When a page does stop, the test now prints what the computer's log says of it. That comes with image 31, and closes this task.
- 2026-12-30T03:39Z The stricter test is in image 31's branch: a page now fails when the web engine stopped by itself during its start. Clean run green (52669834890); with one planted stop the same test is red (52669897078).
- 2026-12-30T03:39Z DL7 now also fails when the web engine stopped by itself during its start: green without a planted end (52669834890), red with one (52669897078).
- 2026-12-30T04:53Z assigned: os-coordinator
- 2026-12-30T04:53Z In image 31, whose full run goes since 04:35Z. Nobody works on it meanwhile.
- 2026-12-30T14:39Z checked: DL7, when it fails, prints what the system's log says of the engine's processes
- 2026-12-30T14:39Z done

## Result

On main with image 31 (302c7af90c); every test of its full run is green (52733309392). 80 pages in a row were drawn and none stopped; a page that stops now prints what the log says.
