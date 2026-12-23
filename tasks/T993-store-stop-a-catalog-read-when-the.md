---
id: T993
title: Store — Stop a catalog read when the source changes
status: done
owner: Store catalog agent
area: apps
created: 2026-12-23
updated: 2026-12-23T19:32Z
parent: T989
---

## Goal

T989 discarded obsolete results after parsing. Check how to free resources during a read and deliver only results belonging to the current source. Use the existing reader in scratch and the actual T987 matcher.

Keep this independent of the reader packaging, disk index and external artwork choices. No production reader or new grant.

## Done when

- [x] Replace a source at the same path and timestamp, close the app, and simulate an interrupted read. Verify no late publication, no leftover children or files held open and bounded concurrency.
- [x] Check the chosen source identity on return, including exact offers and two simultaneous sources. Compare memory use and time with T989 and report the tradeoff.

## Log

- 2026-12-23T19:27Z started
- 2026-12-23T19:27Z Verified the T989 matcher and Kit source reader are byte-identical to 756657790. Found the existing Node executable directly and the prebuilt reader. Testing direct child ownership, slots held through close, and matching on the receiver with the original source object rather than a cloned source.
- 2026-12-23T19:28Z First replay passed. Two sources chose distinct default and exact branches. The original receiver-side source identity rejected a cloned source and a retired catalog even with identical metadata. Mid-read cancellation reaped the reader. Truncation produced 1.84 MB of partial output without any publication. Adding a bounded escalation check and repeating the measurements.
- 2026-12-23T19:29Z Three runs passed cancellation, simultaneous source ownership and rejection of partial results. The child normally exits on SIGTERM. A trial that deliberately withheld the first signal from one paused test child exercised the 100 ms SIGKILL fallback. No reader remained and the receiver held no catalog descriptor at teardown.
- 2026-12-23T19:29Z Three final runs released the replaced read in 1.79 to 1.93 ms. Closing with two active readers and a third queued took 0.97 to 2.78 ms. With the first signal deliberately omitted for a paused test child, escalation took 101 to 103 ms. All child PIDs disappeared and no gzip descriptor stayed open in the receiver.
- 2026-12-23T19:29Z checked: Replace a source at the same path and timestamp, close the app, and simulate an interrupted read. Verify no late publication, no leftover children or files held open and bounded concurrency.
- 2026-12-23T19:29Z The actual matcher ran on the receiver with the original source after a worker decoded the bounded stream. It took 1.90 and 1.78 ms median there. Both labels matched the T989 counts. Time to 24 rows was 181 and 168 ms median, versus 210 and 197 in T989. Sampled receiver RSS peaks were 107 and 101 MB versus 108 and 105. Instrumentation and cache warmth differed.
  - Sent results for review. Transporting all records and matching on the receiver needs frame testing. Abrupt app death, real grants and packaged shutdown remain open.
- 2026-12-23T19:29Z checked: Check the chosen source identity on return, including exact offers and two simultaneous sources. Compare memory use and time with T989 and report the tradeoff.
- 2026-12-23T19:29Z blocked: Waiting for Apps review of the isolated measurements. T992 covers packaging.
- 2026-12-23T19:29Z unblocked
- 2026-12-23T19:30Z Reproduced review finding with two active and two queued. Replacing the first active source aborted its read, threw queue full and left no successor. The original tests covered only a partially occupied queue.
- 2026-12-23T19:31Z The revised scratch manager admits four distinct outstanding source names. Each active name can reserve one latest successor while its child exits. Queued replacements retain their positions. A fifth distinct name receives busy without disturbing admitted sources. Up to four unstarted descriptions can coexist with two retiring readers.
  - Six revisions per name retired 24 obsolete requests. All four latest default rows and exact offers matched. Full shutdown closed four waiting requests. Both cases reaped every PID and left no catalog descriptor. Original correctness replay passed separately. Earlier timings do not measure saturation.
- 2026-12-23T19:31Z blocked: Waiting for Apps review of the full-queue replay.
- 2026-12-23T19:32Z unblocked
- 2026-12-23T19:32Z Reviewed the original failure and revised queue. With all four sources changing, the latest request survived for each. The fifth source received busy. Normal completion and close both left zero reader processes or catalog files held by the trial.
  - Keep the trial limits and timings separate. A shipping reader still needs a way to retry a busy source, bound retained results and handle forced shutdown.
- 2026-12-23T19:32Z done

## Result

The isolated trial and review are recorded in ee50469a2. When all four sources changed, the replacement for each retained its place or waited for the old reader to exit. Truncated output never reached a listing.

The design remains experimental. Kit T992 and OS T516 cover packaging and file access.
