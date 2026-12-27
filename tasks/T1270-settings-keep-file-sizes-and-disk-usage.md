---
id: T1270
title: Settings — Keep file sizes and disk usage separate when files share space
status: done
owner: Files actions agent
area: apps
created: 2026-12-24
updated: 2026-12-24T06:10Z
parent: T802
---

## Goal

T1243 measured a file with two names, a clone, history and a large sparse file. OS accepted separate entry identities, a separate file grouping and independently measured totals in T803. Try those through the existing Settings report, with T1129’s coverage cases.

Use the saved generated readings only. Prepare a private model comparison. Do not change the design, decide a service format or infer how much space deletion returns.

## Done when

- [x] Keep both names, independent copies and clones distinguishable. Show where logical length, the amount referenced by a name and the independent total differ. Compare the existing and candidate reports on the saved T1243 readings.
- [x] Check missing or partial measurements, a stale entry, repeated IDs, sparse files, and account changes. Preserve valid independent readings, keep the bar honest and leave no earlier account details in the new reading. Identify what still needs OS or design work.

## Log

- 2026-12-24T06:05Z started
- 2026-12-24T06:05Z T803 separates the entry, the file shared by hard links, and the independently measured disk figure. Replaying T1243’s ten saved states with the current Settings calculation and T1129’s account coverage examples. No new storage scans.
- 2026-12-24T06:06Z The existing report accepts only whole numeric file readings and drops every row on one repeated entry ID. The trial separates grouping from entry identity, filters only ambiguous or stale entries, and keeps totals independent. Testing partial and conflicting evidence against the saved fixtures.
- 2026-12-24T06:07Z All 10 T1243 states replayed. The first has five names and four files. Together the files hold 120 MiB logically. Allocations total 32 MiB + 8 KiB per name, 24 MiB + 8 KiB per file and 16 MiB + 8 KiB for distinct live data. The sparse file alone holds 96 MiB in 8 KiB.
  - Current Settings with a shared ID lost every row in six states. Unique entries retained them, with separate groups for the trial. Whole live disk usage alone entered the bar when compatible with other categories.
- 2026-12-24T06:07Z checked: Keep both names, independent copies and clones distinguishable. Show where logical length, the amount referenced by a name and the independent total differ. Compare the existing and candidate reports on the saved T1243 readings.
- 2026-12-24T06:08Z Replay passed 20 existing and coverage checks per version, then seven comparison groups. Valid app data and account totals survived 27 file coverage combinations. One ambiguous ID pair withheld two rows and kept three. Removing a stale row kept its other name.
  - The T1129 model retained all 155 account transitions compared with 14 for current Settings. The controlled reader discarded a late answer. Deliberately merging a new total into an old answer preserved private details.
  - Run bash build/t1270/replay. The report in build/t1270/README.md records where OS must supply shared scope and freshness. Presentation and ranking remain for T802. No production, preview or service change.
- 2026-12-24T06:08Z checked: Check missing or partial measurements, a stale entry, repeated IDs, sparse files, and account changes. Preserve valid independent readings, keep the bar honest and leave no earlier account details in the new reading. Identify what still needs OS or design work.
- 2026-12-24T06:10Z The coordinator repeated both sets of 20 checks and all seven comparisons. With the supplied readings we can show both names and count each file once. Counting each file once still overstated live storage by 8 MiB.
  - The example deliberately treats live extents as separate from other account categories. Only OS can confirm that for real readings.
- 2026-12-24T06:10Z done

## Result

Replayed ten saved disk states and 155 changes from administrator to ordinary account with equal totals. The trial kept distinct entries and discarded stale or ambiguous rows without losing the rest. All 47 checks passed.

OS evidence for category boundaries and account freshness remains in T803. The trial changed no product behavior. T802 holds the design.
