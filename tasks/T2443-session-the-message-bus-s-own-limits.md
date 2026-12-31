---
id: T2443
title: Session: the message bus's own limits, chosen and measured
status: done
owner: os-coordinator
area: os
created: 2026-12-28
updated: 2026-12-30T14:39Z
---

## Goal

The programs of a signed-in person's desktop talk to each other over one message bus. It starts with the limits its makers chose, which were made for other systems.

This task chooses ours: how much may wait, how many connections there may be, and how much memory the bus may use. Each value is measured with our desktop and its apps, so that nobody notices them in normal use.

It comes after the twenty-second joint branch.

## Done when

- [x] The limits that the session's message bus starts with are written down, each with why it has that value
- [x] The desktop, its services and ten open apps stay well below each of them, measured on an image
- [x] A test on the image compares the running bus with that page

## Log

- 2026-12-29T12:35Z started
- 2026-12-29T12:35Z An agent measures what the bus holds with the desktop and ten open windows, chooses the limits and adds the test.
- 2026-12-29T12:35Z started
- 2026-12-29T13:01Z Measured on a test image: with the desktop and our apps the session bus holds about 60 connections and 3 MB, far below the chosen limits.
- 2026-12-29T13:14Z Limits, their page and an image test are committed locally on base/bus-limits for the coordinator to read; a full image run has not happened.
- 2026-12-29T13:15Z checked: The limits that the session's message bus starts with are written down, each with why it has that value
- 2026-12-29T13:15Z Measured on an image: the desktop alone holds about 43 connections, with five apps' windows about 59. The limits are chosen far above that, written down with their reasons, and a test compares them with the running bus.
  - Two values still change after the coordinator's reading. What one app may use as a whole is a task of its own.
- 2026-12-29T13:23Z Read, corrected and in the twenty-eighth joint branch. The new test runs there on an image for the first time.
- 2026-12-29T18:24Z checked: A test on the image compares the running bus with that page
- 2026-12-29T18:35Z Trial on the test image on a hosted runner begins, for the proof still missing.
- 2026-12-29T19:17Z Measured on the test image with ten windows open: 73 connections, at most 20 match rules, 2 names and 5 waiting calls for one connection, largest message 18 KB; all far below the limits. The page has the figures (base/two-proofs).
- 2026-12-29T19:17Z checked: The desktop, its services and ten open apps stay well below each of them, measured on an image
- 2026-12-29T19:18Z All three points hold: with ten windows open the desktop stays far below each limit (73 connections; at most 20 match rules on one). The figures go into os/docs/session-bus.md with image 31; the task closes when that is on main.
- 2026-12-29T21:36Z blocked: Built and read; in image 31, which is put together once image 30 is on main.
- 2026-12-30T01:39Z Finished and merged into the branch of image 31. Nobody works on it now; it waits for that image's full run.
- 2026-12-30T03:19Z Built and accepted; it waits in image 31, which goes out for its full run once image 30 is on main.
- 2026-12-30T04:53Z In image 31, whose full run goes since 04:35Z. Nobody works on it meanwhile.
- 2026-12-30T14:39Z done

## Result

On main with image 31 (302c7af90c); every test of its full run is green (52733309392).
