---
id: T1548
title: Security chip: a power cut does not count as a failed try
status: in-progress
owner: t246-signers
area: os
created: 2026-12-25
updated: 2026-12-25T11:02Z
parent: T246
---

## Goal

A power cut must not count as a failed try on the computer's security chip.

The chip counts failed tries and refuses to answer for a while after too many. Seen in a virtual machine on 2026-12-25: each power cut adds one, a normal restart adds none.
- It comes from a part of systemd that is on by default and that nothing of ours uses.
- Our own two keys on the chip are not affected by the count, so the protected area opens as before.
- It matters before anything on a computer has a PIN: a person whose laptop battery ran empty a few times could be told to wait.

## Done when

- [ ] The part that causes it is off, or no longer counts, and what else used it is named
- [ ] A test cuts the power several times and the count stays the same
- [ ] The count is read on the test PC before and after a power cut

## Log

- 2026-12-25T11:01Z assigned: t246-signers
- 2026-12-25T11:02Z started
