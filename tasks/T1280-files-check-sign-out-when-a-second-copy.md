---
id: T1280
title: Files — Check sign-out when a second copy starts soon after the first
status: done
owner: Files actions agent
area: apps
created: 2026-12-24
updated: 2026-12-24T06:31Z
parent: T856
---

## Goal

Kit T1257 asks for a work entry after 100 ms, and limits requests to one per second. Check how long a new transfer goes unlisted when the previous transfer already had an entry and has just ended.

Use the current Files queue and Kit’s proposed worker with a controlled recipient. Keep local Quit separate from an entry the desktop can read. No desktop interaction or service changes.

## Done when

- [x] Measure one continuous queue, two separate copies and a new copy that finishes before the next request. Check local Quit and the lifetime of each entry, including a different count or a new batch with the same text.
- [x] Compare the request times with the published contract. Send the evidence to Kit and OS for T1257 and T859, distinguishing a controlled service from an installed sign-out.

## Log

- 2026-12-24T06:26Z started
- 2026-12-24T06:27Z The proposed Kit thread remembers the last request even when the descriptor is closed. A second copy can therefore wait for the prior request’s one-second limit. Measuring the exact queue, Quit path and worker with a local descriptor recipient.
- 2026-12-24T06:29Z Reproduced in isolated Linux arm64 with the Files queue and Kit 44be56b68. A second batch after a 36–38 ms pause waited 898 ms with one item or 899 ms with two. A 442 ms second copy ended without an entry.\nAll 15 ordinary Quit requests reached the Files question even during the gap. Overlapping jobs kept a line. Used a controlled descriptor recipient, no login service or desktop.
- 2026-12-24T06:30Z Coordinator repeat on Linux arm64 with the real worker and a controlled service gave 897.9 ms and 899.6 ms to request an entry for separate batches. A 445 ms batch went unlisted. Overlap retained the previous entry. A gap of 1.05 s restored the usual 100 ms delay. All 15 local Quit requests reached Files.
  - Sent to Kit and OS for T1257 and T859. T1282 asks Kit to assess the one-second limit across a break.
- 2026-12-24T06:30Z checked: Measure one continuous queue, two separate copies and a new copy that finishes before the next request. Check local Quit and the lifetime of each entry, including a different count or a new batch with the same text.
- 2026-12-24T06:30Z A repeat found 906 and 908 ms until the second request. A 447 ms second copy had none. The old entry stayed open across an overlapping count change. With a 1.06 s gap, registration took 101 ms.
  - Timing follows the later of 100 ms after work begins and one second after the previous request, plus scheduling. The one-second wait also applies when no line is left. Sent the evidence for the coordinator to review with Kit and OS.
- 2026-12-24T06:30Z checked: Compare the request times with the published contract. Send the evidence to Kit and OS for T1257 and T859, distinguishing a controlled service from an installed sign-out.
- 2026-12-24T06:31Z done

## Result

After a short break a separate copy waited about 900 ms to appear. A 445 ms copy never appeared. Overlapping jobs retained their entry. All 15 local Quit requests reached Files.

Repeated with the actual Files queue and Kit worker in an isolated arm64 process. Kit T1282 covers registration and OS T859 the installed session.
