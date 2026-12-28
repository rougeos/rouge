---
id: T1384
title: Settings — Keep the disk and account readings separate in the storage calculation
status: done
owner: Settings storage agent
area: apps
created: 2026-12-24
updated: 2026-12-26T13:25Z
parent: T1129
---

## Goal

Build the nonvisual projection of the T803 reading supplied by Kit T1379. Free can be used immediately. Shared is a possible addition only. Do not count it in the current account or as guaranteed free. Keep the three measurement states, including partial zero.

Preserve a usable independent measurement when another is missing. Accept the administrator’s partial list and keep each unowned folder distinct. Replacing or losing the reading clears administrator detail. The later file and program measurements are independent and cannot fill a gap in the disk total.

## Done when

- [x] Cover the T1380 examples, incomplete and inconsistent sums, overflows, unavailable list, unnamed rows and an ordinary or missing reading after an administrator’s at the same totals. Preserve existing app and file examples and show no stale rows.
- [x] Review the change with Kit’s published types. Verify both Linux targets and compare with main before landing the nonvisual calculation. The subscription, installed check and design remain separate.

## Log

- 2026-12-24T10:14Z started
- 2026-12-24T10:16Z Kit now publishes the report types on b30bb78a3. Using that typed dependency in scratch against Settings at 1bd7fb761.
  - The existing example combines free and growth. The new disk calculation will keep free, shared and unmeasured separate and will not count the detail rows again.
- 2026-12-24T10:18Z The new calculation passed strict Settings types against Kit T1379 and the first 23 local checks, including all 14 existing storage checks.
  - An incomplete disk with no remaining bytes still reports incomplete. A missing capacity leaves an independent free reading available. The calculation keeps administrator rows only when their amount and coverage match the reported subtotal.
- 2026-12-24T10:19Z checked: Cover the T1380 examples, incomplete and inconsistent sums, overflows, unavailable list, unnamed rows and an ordinary or missing reading after an administrator’s at the same totals. Preserve existing app and file examples and show no stale rows.
- 2026-12-24T10:19Z The two-file patch passed 24 storage tests, 10 new and 14 existing, and strict Settings types on local arm64 macOS. An extra comparison covered 156 combinations of zero to three accounts, each followed by ordinary and absent readings.
  - The disk sum omits any contradictory partition. Counts for free and shared have separate bounds. Incompatible account rows are withheld without adding their bytes to the reported subtotal.
  - Replay with bash build/t1384/replay. The patch applies to main at ae7fe14c2 and uses public T1379 types from b30bb78a3. SHA-256 7f913af61cd9f87938efae7262d8c51f341e81700ce5a67f6435e53d16e37b23.
- 2026-12-24T10:19Z blocked: Waiting for Apps review and joint verification on both Linux targets with Kit T1379. The live reading and design remain separate.
- 2026-12-24T10:23Z Reviewed diskUsage against the T1379 public interface. It withholds a partition when the figures conflict, leaves free independent of shared and returns account rows only when their coverage and sum agree with Other People. T1388 passed the ten added tests and 156 combinations on Linux arm64.
- 2026-12-24T10:26Z Signed fdcc5eabe for the Kit build with T1379. In T1386 two mounted readers replaced their detail at equal totals and dropped administrator rows on the next ordinary or missing reading.
- 2026-12-24T10:26Z blocked: Waiting for the next Kit build after 1bd7fb761, results on both Linux targets and comparison with main. Settings requires T1379.
- 2026-12-24T11:02Z Both hosted reader trials on b30bb78a3 show failure. The next change on the reader branch is documentation only. Asked the reader agent once about the missing result after 46 minutes. Continue the other changes independently.
- 2026-12-24T11:11Z Read the two failing jobs directly. Both ran all 464 checks successfully, including 43 storage cases. All 111 Rust tests passed on each. The arm64 run caught all the faults it put back.
  - The check that failed was starting cargo-clippy. Neither 1.99.1 toolchain included it. The result is still red, but neither run showed a reader failure.
- 2026-12-24T12:38Z unblocked
- 2026-12-24T12:38Z blocked: The independent Settings calculations landed in 6f1f9640f. This reader still needs T1379. Both earlier jobs passed the storage checks but failed to start cargo-clippy.
- 2026-12-26T13:25Z Kit 9136a6f2e and Settings 0b08482bb are on main. The calculation and test files match fdcc5eabe and the tested e9c5898f6. Both targets passed 60 Settings cases in 51946648963. I also matched all ten new disk usage cases by name on arm64 in 51950757901 and x86_64 in 51951814328.
- 2026-12-26T13:25Z checked: Review the change with Kit’s published types. Verify both Linux targets and compare with main before landing the nonvisual calculation. The subscription, installed check and design remain separate.
- 2026-12-26T13:25Z done

## Result

Settings separates immediately writable space from shared capacity. The calculations landed in 0b08482bb. Live account data from T803, the screen and a clean installed check remain separate.
