---
id: T1441
title: Files — Identify the presented frame that first shows the requested rows
status: done
owner: kit-coordinator
area: kit
created: 2026-12-24
updated: 2026-12-25T10:44Z
parent: T1438
---

## Goal

Apps needs to distinguish the first frame of an installed Files window from the first frame with the right folder contents. On 80 x86_64 activations the G8 summary recorded timing and a renderer label. Neither reveals the visible rows.

In a generated Home, arm a test observation before cold activation and follow a current marker and an old marker. The drawn row record lacks a renderer frame sequence. Checking the visible rows only after the window appears can miss the first frame.

## Done when

- [x] Provide a test-only way to match the first drawn rows to actual presentation feedback by frame and to the activation clock. Document where the times start and the limits of the measurement. Keep ordinary launches and their timing unchanged.
- [x] Demonstrate a cold and a warm open with generated entries. Show that an initially absent or old row would be distinguished from an immediate correct listing. Tell Apps and OS how to reuse the observation without recording personal paths.

## Log

- 2026-12-25T08:49Z assigned: t1441-first-rows
- 2026-12-25T08:49Z Handed out by the coordinator. It is built as a record that is off unless a test asks for it, over what already names a frame and its presentation (present.rs).
- 2026-12-25T08:53Z started
- 2026-12-25T09:03Z First hosted runs: the record joins rows to the presented frame on our compositor. A cold start's four cases are told apart (run 51759221653, both painters drew on the processor there). Warm opens failed on the check's own side (the app was kept off the bus); run 51759839445 repeats it.
- 2026-12-25T09:09Z Run 51759839445: 54 PASS, 0 FAIL (cold and warm, processor and graphics painters, four cases each). Faults put back in run 51760605688; the full kit run is started.
- 2026-12-25T09:31Z Ready to land: kit/t1441-first-rows at ef7535aba (the last commit is documentation only).
  - Kit run 51760621320 on 521a5983e9 (arm64 and macOS) passed; its logs: 6157 PASS, 0 FAIL, 4 UNJUDGED (launches, as on main), first-rows 54 of 54. x86_64 was not run.
  - Faults in run 51760605688, each seen red: opacity ignored 4, clip ignored 4, frames with nothing seen left out 8, first three frames left out 26, wrong clock 16, hook always registered 2.
  - Read it: kit/docs/backend.md, "Which frame first showed the rows".
- 2026-12-25T09:31Z checked: Provide a test-only way to match the first drawn rows to actual presentation feedback by frame and to the activation clock. Document where the times start and the limits of the measurement. Keep ordinary launches and their timing unchanged.
- 2026-12-25T09:31Z checked: Demonstrate a cold and a warm open with generated entries. Show that an initially absent or old row would be distinguished from an immediate correct listing. Tell Apps and OS how to reuse the observation without recording personal paths.
- 2026-12-25T09:31Z Accepted by the coordinator on kit/t1441-first-rows at ef7535aba: the code and the page are read, run 51760621320 is read job by job (arm64 and macOS, 0 FAIL, main's counts and 54 new checks), and so is the fault run 51760605688. Not run on x86_64 yet: it lands together with T100 and T1529 on one tree that has both whole runs.
- 2026-12-25T09:31Z assigned: kit-coordinator
- 2026-12-25T09:32Z In one hosted run (51759839445) the first graphics frame of the whole run was presented 2.0 s after it was encoded; every later one, and the same case in the full run, took about 12 ms. It was the first program to draw with that driver on a fresh runner, so an empty shader cache is the likely reason (T465). Not proven.
- 2026-12-25T09:52Z On the joint tree `kit/joint-r` (0ca825699), with x86_64 this time. The whole kit run is 51766002857.
- 2026-12-25T10:44Z done

## Result

On main in d579a27c3: with KIT_FIRST_ROWS=FILE a window writes its first frames, each with the rows it drew and when it reached the screen. A right first frame, an empty one, one with an old list and one whose row is not visible are told apart, on a cold and a warm open; kit run 51766002857 and desktop run 51766005923, read job by job.
How to read it: kit/docs/backend.md, "Which frame first showed the rows". For generated folders only.
Not shown: a real screen and a graphics card, and what another window covers.
