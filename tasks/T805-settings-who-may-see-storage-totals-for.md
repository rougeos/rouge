---
id: T805
title: Settings — Who may see storage totals for other accounts?
status: done
owner: apps coordinator
area: apps
created: 2026-12-23
updated: 2026-12-24T00:05Z
parent: T802
---

## Goal

Show storage used by different people without exposing anyone else’s filenames. T803 is measuring which totals the OS can report reliably.

## Choice

When several people share a computer, who should see how much space each account uses?

I recommend showing everyone their own breakdown plus a single “Other People” total. Administrators could expand it to see each account’s total. No one could browse another person’s files from this screen.

Shared runtimes and system space would remain separate so the same space is counted once.

1. Only administrators see individual account totals. Everyone else sees a combined total for other users.
2. Everyone sees each account’s total, with no access to its contents.
3. Always combine other users, even for administrators.

Lean: 1

## Answer

- 2026-12-24T00:02Z option 1: Only administrators see individual account totals. Everyone else sees a combined total for other users.

## Done when

- [x] Agree on visibility in a normal session and an administrator session. Record the access boundary and pass it to OS and Kit.

## Log

- 2026-12-23T12:21Z started
- 2026-12-23T12:21Z asked: When several people share a computer, who should see how much space each account uses? I recommend showing everyone their own breakdown plus a single “Other People” total. Administrators could expand it to see each account’s total. No one could browse another person’s files from this screen. Shared runtimes and system space would remain separate so the same space is counted once. (1: Only administrators see individual account totals. Everyone else sees a combined total for other users.; 2: Everyone sees each account’s total, with no access to its contents.; 3: Always combine other users, even for administrators.)
- 2026-12-24T00:02Z answered: option 1 (Only administrators see individual account totals. Everyone else sees a combined total for other users.)
- 2026-12-24T00:03Z Sent the owner’s choice to OS and Kit. T803 should supply a combined total without names or account IDs to an ordinary session. The T802 sample has separate combined and administrator presentations.
- 2026-12-24T00:05Z OS accepted the split in T803. The service will check its own record of the caller. A combined answer will omit names, IDs and counts, and mark a partial reading without identifying the missing account. D526 notes the two-account case.
- 2026-12-24T00:05Z checked: Agree on visibility in a normal session and an administrator session. Record the access boundary and pass it to OS and Kit.
- 2026-12-24T00:05Z done

## Result

D526 reserves separate account totals for administrators. Ordinary sessions get one Other People total. Neither view exposes another person’s files. OS accepted the boundary in T803. Settings and Kit have the decision. The service and its installed checks remain separate.
