---
id: T2215
title: Files — Measure when the last folder reader releases a disk on Linux
status: done
owner: apps-files-version
area: apps
created: 2026-12-27
updated: 2026-12-27T21:56Z
parent: T2031
---

## Goal

T2139 stopped a folder watch before a pending metadata read gave up its folder. Measure the gap on Linux with the current Kit folder interface and disposable files. Compare the final close with the one-second target after a simulated closing notice.

An ordinary idle reader should give up its folder promptly. A delayed reader must stay accounted for until its last use finishes. Keep an unrelated folder usable. No real volume or service is needed.

## Done when

- [x] Measure from notice to final descriptor release in an idle case and with a deliberately delayed read. Separate injected delay from measured cleanup and check for any descriptor still open in the retired folder.
- [x] Check that a late read cannot update a replacement visit. Leave a small reproducible example, its limits and the result for the installed check.

## Log

- 2026-12-27T21:50Z started
- 2026-12-27T21:50Z The folder code on the available Linux trial branch matches main. I will adapt T2139 to a real folder watch and hold the reply after a real metadata read.
  - I will check Linux descriptors during retirement, at one second and after the final close, plus a replacement visit and an independent live reader.
- 2026-12-27T21:52Z The generated command applies the T2139 reader to a copy of the current cache. Patch, imports and shell syntax passed locally. The comparison covers an idle visit and delivery delays of 250 and 1,250 milliseconds.
- 2026-12-27T21:53Z Started Linux arm64 trial gh-52177029492 on 18110657f with matching prebuilt modules from Kit run 52170767696. The check uses only disposable memory-backed folders.
- 2026-12-27T21:55Z Linux arm64 found zero old folder descriptors and watches by 0.496 ms when idle and by 250.824 ms after delaying a real metadata reply for 250.576 ms.
  - The long hold missed the target. The root closed in 0.086 ms but one child remained at 1,000.973 ms. Delivery at 1,251.658 ms left 0.200 ms until the scan confirmed zero. The timing includes the scan.
- 2026-12-27T21:55Z checked: Measure from notice to final descriptor release in an idle case and with a deliberately delayed read. Separate injected delay from measured cleanup and check for any descriptor still open in the retired folder.
- 2026-12-27T21:55Z Both delayed visits stayed stopped. The old 91-byte value never replaced the fresh 11-byte reading. A separate watch changed from 32 to 64 bytes while each reply was held.
  - The example in build/t2215/README.md records the command, times and limits. The hold began after the metadata call finished. Real blocked reads, service notification, both installed architectures and physical removal remain unverified. No eject confirmation follows from these counts.
- 2026-12-27T21:55Z checked: Check that a late read cannot update a replacement visit. Leave a small reproducible example, its limits and the result for the installed check.
- 2026-12-27T21:56Z I compared all three rows with the hosted output, checked the command digest and recalculated the timing from the simulated notice. Kit’s folder and the original Files cache match main.
  - With the long delay one child was still open at 1,000.973 ms. The final scan confirmed zero at 1,251.857 ms. Waiting for the root alone would have missed that child.
  - The independent watch updated during both delays. Neither late result reached a new visit. The artificial delay followed the system call, so these times cannot predict a physical disk stall.
- 2026-12-27T21:56Z done

## Result

On Linux arm64 the idle reader released within one millisecond. A deliberately held reply left a child open at the one-second target. Both late readings stayed out of the new visit. This measures a private reader on tmpfs. It does not measure a stalled disk or confirm eject.
