---
id: T2019
title: Preview — Keep a slow image resize from delaying a second document
status: done
owner: Preview reader agent
area: apps
created: 2026-12-27
updated: 2026-12-27T14:15Z
parent: T103
---

## Goal

Preview can read two pictures at once. A resize waits for an earlier read of the same document to stop. Check whether that wait also takes the second place and delays another document.

Use generated documents and delayed reads. Preserve the limit of two simultaneous reads and keep a window’s own reads in order. Leave the design preview alone.

## Done when

- [x] Run the existing window controller with a held read, one or more resize requests and an independent reader. Measure which requests start, which files close and which images are released.
- [x] If the second reader is delayed, compare a small change with the original. Check both close orders, cancellation and repeated requests without opening a window.
- [x] Review the comparison and identify which cases the deployed launcher can reach. Route a demonstrated correction through Kit’s checks.

## Log

- 2026-12-27T09:37Z started: Trace the window controller with a held read, a fitted resize and a second document. Measure starts and releases with the existing generated fixtures.
- 2026-12-27T09:38Z D542 calls for a new window per document. The viewer on main sends the fit request when onClose is provided. It has no installed entry point yet. The website example uses a fake reader.
  - The T1417 trial permits another document only after close. A slow first read can outlive that close. A second request from the same window may still occupy the other place until the first ends. Check an immediate reopen too.
- 2026-12-27T09:38Z The existing fixture calls useDocument without its window argument. A new probe will pass the same fit argument as Preview and supply image facts before the first read finishes. The current hook counts the next read as active before awaiting its predecessor.
- 2026-12-27T09:38Z The current hook counts a second read before it awaits the first file’s close. I am comparing a private change that leaves a fitted request in the queue until its own reader is free.
- 2026-12-27T09:39Z The focused check failed on main. With the first read held after two increases to the fit box, the second document had zero open calls instead of one. The fixture cleaned up without a timeout.
- 2026-12-27T09:39Z A separate observation released the held read. Only the original file was open before release. The other document and the last fit then started. The intermediate fit never opened a file.
  - The three reads used widths 216, 216 and 648. All three files closed. The late image was discarded without display and each of the three images was released once after both readers closed.
  - This was the real window hook in one JS module with generated files and a controlled reader. No native decoder, launcher or visible window ran.
- 2026-12-27T09:39Z checked: Run the existing window controller with a held read, one or more resize requests and an independent reader. Measure which requests start, which files close and which images are released.
- 2026-12-27T09:40Z With one canceled read and four enlargements, the original kept B waiting until A closed. The private change let B start at once in both close orders.
  - A reopened only at the last requested size and after its old handle closed. If A closed first, it stayed closed.
  - When A and B both held files, C started as B finished instead of waiting for A too.
- 2026-12-27T09:40Z I repeated the failure on main and checked c6734c28a. The other document started while the first read was still held. An immediate reopen after closing the first window also went from zero starts to one. All eight comparisons passed, with at most two files in use.
  - Strict types and 26 Preview tests passed. Two native tests need Linux. Kit has the signed commit for the next combined run. This changes the reader on a work branch. It adds no installed launcher or visible window.
- 2026-12-27T09:40Z Immediate reopen also reproduced the delay after unmounting A. The private patch let B start before the canceled file finished closing.
  - Ten comparisons across both copies covered five scenarios, including overlapping reads without a window. Peak two open handles, with 27 closes and 27 image releases, each exactly once.
  - The real hook used generated files and simulated decoder and pixel storage. No launcher or visible window ran. Replay and patch are under build/t2019-fix.
- 2026-12-27T09:40Z checked: If the second reader is delayed, compare a small change with the original. Check both close orders, cancellation and repeated requests without opening a window.
- 2026-12-27T09:40Z blocked: Waiting for Kit to include c6734c28a in its next combined run. Check the results for Preview on both Linux targets and the files on main before closing.
- 2026-12-27T10:39Z Kit confirmed this change and T2025 are together for the forty-first combined check. The previous run is waiting on T1633.
- 2026-12-27T14:14Z unblocked: Kit landed build 41 in d1042e094. Checking the unit results for 52116604929 and the files from the tested commits.
- 2026-12-27T14:15Z Both Linux unit logs from run 52116604929 show the held resize letting the next document start. The Preview files at c27acef22 match main at d1042e094 and the correction in 1a45bcd02. Preview uses fit when given a window close handler. No installed entry point exercises two live windows yet.
- 2026-12-27T14:15Z checked: Review the comparison and identify which cases the deployed launcher can reach. Route a demonstrated correction through Kit’s checks.
- 2026-12-27T14:15Z done

## Result

Landed in 1a45bcd02. Preview keeps a read slot available for a second document while a resize waits for its own file to close. The controller check passed on Linux arm64 and x86_64. An installed multiwindow check needs the viewer launcher.
