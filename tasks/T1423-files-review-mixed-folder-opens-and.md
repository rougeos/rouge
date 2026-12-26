---
id: T1423
title: Files — Review mixed folder opens and startup on the latest installed build
status: done
owner: Apps coordinator
area: apps
created: 2026-12-24
updated: 2026-12-24T12:20Z
parent: T632
---

## Goal

T1326 checked which folders the browser accepts before delivery. The next OS build added a mixed request to the installed launcher test. Check which folders appeared, what a caller heard and whether Files could accept the next request. Review its first frame against the previous build on the same machine.

## Done when

- [x] Read the actual guest checks and output on 0f501fc3e. Separate the launcher’s behavior from the browser’s, and state which architecture ran them.
- [x] Compare the start times and any additional failures with the reference. Record missing evidence or a regression and route it to the team that owns it.

## Log

- 2026-12-24T11:45Z started
- 2026-12-24T11:46Z Read integrity graphics job 159396330316 from 51564225700 at 0f501fc3e. On x86_64 all 52 G8 assertions passed. The installed gio open of /usr returned 2 without a new window. The application bus call with a Home folder and /usr returned NotInHome.
  - Ten seconds later the window, process, folder and saved rows were unchanged. Selection was empty before and after. A single valid request then returned 0, opened the requested folder once in the same window and kept the row count. T1326 covers a nonempty selection separately.
- 2026-12-24T11:46Z checked: Read the actual guest checks and output on 0f501fc3e. Separate the launcher’s behavior from the browser’s, and state which architecture ran them.
- 2026-12-24T11:46Z Read 40 alternating starts per build. The first frame on Kit 076c9059f took 201.0 ms at the median and 222.4 ms at worst. The reference 3687a4105 took 200.4 and 214.2 ms. Sorted samples gave 209.0 and 208.1 ms at the 95th percentile.
  - The median rose about 0.3 percent, within the 10 percent limit. Both drew the pending state. The first commit took 150.6 versus 148.9 ms. The figures say nothing about the first populated row or starts on arm64.
- 2026-12-24T11:46Z checked: Compare the start times and any additional failures with the reference. Record missing evidence or a regression and route it to the team that owns it.
- 2026-12-24T11:46Z done
- 2026-12-24T12:20Z Correction from T1438. I misread the word pending in the two startup summaries. It describes the renderer choice at the time of sampling. Neither report identified the content in that frame.
  - The 201.0 ms and 200.4 ms medians are still valid for first frame. Neither is a measurement of time to the first correct folder listing.

## Result

Installed Files declined the mixed request in full and accepted the valid folder alone. The x86_64 median rose 0.6 ms. The image candidate passed this comparison. T1335 owns the OS change.
