---
id: T805
title: Settings — Who may see storage totals for other accounts?
status: in-progress
owner: apps coordinator
area: apps
created: 2026-12-23
updated: 2026-12-23T12:21Z
blocked: waiting for the owner's answer
waiting: the owner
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

## Done when

- [ ] Agree on visibility in a normal session and an administrator session. Record the access boundary and pass it to OS and Kit.

## Log

- 2026-12-23T12:21Z started
- 2026-12-23T12:21Z asked: When several people share a computer, who should see how much space each account uses? I recommend showing everyone their own breakdown plus a single “Other People” total. Administrators could expand it to see each account’s total. No one could browse another person’s files from this screen. Shared runtimes and system space would remain separate so the same space is counted once. (1: Only administrators see individual account totals. Everyone else sees a combined total for other users.; 2: Everyone sees each account’s total, with no access to its contents.; 3: Always combine other users, even for administrators.)
