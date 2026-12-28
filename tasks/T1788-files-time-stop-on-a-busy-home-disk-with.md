---
id: T1788
title: Files — Time Stop on a busy Home disk with direct I/O
status: done
owner: Transfer measurements agent
area: apps
created: 2026-12-26
updated: 2026-12-26T21:01Z
parent: T797
---

## Goal

In T1478 Stop took 19.575 seconds to settle while a second copy was running. T1785 now has useful progress with the new Home writes. Repeat the Stop comparison for Kit T1474.

Use a single disposable arm64 test clone and generated files. Keep the queue, write cap and input sizes the same. Leave the preview untouched.

## Done when

- [x] Request Stop once on the first finalizing copy while both are active. Record when Files accepts the request and when a final result arrives. If a copy wins the race, report that result accurately.
- [x] Reopen the folders independently and compare the originals, destinations and temporary entries with the two final results. Check shutdown and leave an offline replay.

## Log

- 2026-12-26T20:58Z started
- 2026-12-26T20:58Z I will repeat T1478 on the same sealed TEST artifact as T1785. The original queue checks the current row on the microtask after the first finalizing notice. There is only one opportunity while both calls are still outstanding.
  - The verifier will follow the actual outcome even if publication wins, then compare both folders in a second process.
- 2026-12-26T20:58Z All 30 source inputs and the T1478 queue, exercise and independent reader matched. TEST artifact 17930097292 is available locally. Memory pressure is normal and 281 GiB is available.
  - A single fresh private clone will run under both locks, with the 10 MiB/s disk ceiling and a bounded shutdown. There is no other QEMU guest.
- 2026-12-26T20:59Z The single guest reported Kit 4f3325d13 and QEMU confirmed the 10,485,760 bytes/s write ceiling. Both shared locks are held.
- 2026-12-26T21:00Z The 128 MiB copy entered finalizing first. Stop was requested once, 21.571 s after that native call began. The other copy still reported 85 of 96 MiB.
  - The queue showed Stop pending after 0.295 ms. The call returned at 0.323 ms. Kit reported canceled at 909.639 ms and Files at 909.913 ms, after nine timer ticks. The other copy completed at 1,245.301 ms.
- 2026-12-26T21:00Z checked: Request Stop once on the first finalizing copy while both are active. Record when Files accepts the request and when a final result arrives. If a copy wins the race, report that result accurately.
- 2026-12-26T21:00Z A second process found both original files intact and only the completed 96 MiB copy in Home. Contents matched the generated checksums. No temporary names in 408 observations and no matching handles at the end.
  - Direct I/O was on with 4096-byte blocks. Two status reads and absent PID files confirm shutdown. The guest stopped and released both locks after 59.76 s. The sealed disk kept its inode, size and modification time.
- 2026-12-26T21:00Z The offline comparison in build/t1788 reproduced the result byte for byte. The current row and the two outstanding calls matched the request.
  - T1478 stopped the smaller copy after 100 ms and waited 19.575 s. Here the larger copy entered finalization much later. These timings do not establish a cancellation deadline or cover a successful commit winning the race.
- 2026-12-26T21:00Z checked: Reopen the folders independently and compare the originals, destinations and temporary entries with the two final results. Check shutdown and leave an offline replay.
- 2026-12-26T21:01Z I replayed all 408 snapshots and checked the independent directory reading and guest shutdown. The second file was never published. The first file remained active when the cancellation settled. Sent the results and limits to Kit for T1474.
- 2026-12-26T21:01Z done

## Result

Files confirmed Stop in 0.910 s on this run. The other copy completed. Both originals matched, and only the complete copy remained in the destination.

T1478 took 19.575 s to confirm Stop on a different file earlier in the transfer. This test used the installed helper and a private Files queue. Window behavior remains in T797.
