---
id: T1548
title: Security chip: a power cut does not count as a failed try
status: in-progress
owner: t246-signers
area: os
created: 2026-12-25
updated: 2026-12-25T14:54Z
parent: T246
---

## Goal

A power cut must not count as a failed try on the computer's security chip.

The chip counts failed tries and refuses to answer for a while after too many. Seen in a virtual machine on 2026-12-25: each power cut adds one, a normal restart adds none.
- It comes from a part of systemd that is on by default and that nothing of ours uses.
- Our own two keys on the chip are not affected by the count, so the protected area opens as before.
- It matters before anything on a computer has a PIN: a person whose laptop battery ran empty a few times could be told to wait.

## Done when

- [x] The part that causes it is off, or no longer counts, and what else used it is named
- [x] A test cuts the power several times and the count stays the same
- [ ] The count is read on the test PC before and after a power cut

## Log

- 2026-12-25T11:01Z assigned: t246-signers
- 2026-12-25T11:02Z started
- 2026-12-25T11:37Z Found which part of systemd writes to the chip; it is off on the branch base/tpm-cuts. In a virtual machine on the Mac: the count went from 0 to 3 over three power cuts before, and stays 0 with the change. Test TT1 added. Not pushed: waiting for the coordinator to read it. The count on the test PC is still to be read.
- 2026-12-25T11:38Z The change is read by the OS coordinator and pushed on base/tpm-cuts for a run of its own test group.
  - Cause: a part of systemd keeps measurements of its own in the chip, and does not exempt them from the count. Nothing of ours reads them. They are switched off, by systemd's own switch.
  - In a virtual machine: three power cuts add 3 without the change and 0 with it.
  - A computer that has these entries already keeps them, unused.
  - The test's power cut now cuts the software chip's power too; before, it stopped it in an orderly way and hid the count.
- 2026-12-25T12:20Z Green on x86_64 (51780172959): after three power cuts the count is 0, as after the first start, and nothing failed. Read by the OS coordinator.
  - The first run had stopped at the image: the element that switches these entries off did not have systemd's files in its build. Repaired.
  - The stricter power cut is also used by the accounts and update tests, which this run did not include. The next combined run is the first to try it there.
  - It lands with that run, after the branch of T1549.
- 2026-12-25T12:20Z checked: The part that causes it is off, or no longer counts, and what else used it is named
- 2026-12-25T12:20Z checked: A test cuts the power several times and the count stays the same
- 2026-12-25T12:27Z Main is merged in and the test sits in the group tamper-2. Its full run starts as soon as main's own run has saved its caches, so that nothing is compiled twice.
- 2026-12-25T13:14Z Its full run has started: 51790683317. It is the first in which the accounts and update tests cut the power in the stricter way.
- 2026-12-25T14:04Z On main. Full run 51790683317: 260 pass, 6 recorded, none failed, with the stricter power cut in the account and update tests too. Left: the count read on the test PC before and after a real power cut.
- 2026-12-25T14:54Z main's own full run with it, 51796899672: 260 pass, 6 recorded, none failed, 48 minutes. The test PC takes it in one visit together with the next image (T1554); the count is read there before and after one power cut.
