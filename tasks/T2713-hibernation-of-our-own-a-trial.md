---
id: T2713
title: Hibernation of our own: a trial
status: in-progress
owner: os-coordinator
area: os
created: 2026-12-30
updated: 2026-12-30T04:01Z
parent: T2670
---

## Goal

The owner asked on T2670 (2026-12-30): "Could we implement hibernation ourselves, without relying on the partial work?"

This is the trial that answers it: a design and a small prototype, in a virtual machine only. Nothing of it goes into an image before the owner has chosen.

## Done when

- [ ] A design of our own is written down: who holds the key at each moment, what stops a changed, copied or old image, and what it leaves out against the two public series
- [ ] In a virtual machine with a virtual security chip and the protection of the start on, a computer hibernates and comes back with its running work
- [ ] A changed image, a copied disk and a second use of the same image are refused, and the computer starts normally
- [ ] The size of the change to Linux is counted
- [ ] Both outside readers have read the design

## Log

- 2026-12-30T03:39Z started
- 2026-12-30T03:39Z Trial under way: design first, then a prototype in a virtual machine.
- 2026-12-30T03:52Z Design drafted; writing the change to Linux now. A virtual machine comes next.
- 2026-12-30T03:57Z The owner said go. Also to be found out: how much room an image takes beside swap that is in use.
- 2026-12-30T03:58Z The change to Linux is written. Added to the trial: figures on how much disk room hibernation needs.
- 2026-12-30T04:01Z Waiting for the one build slot; the tests are written meanwhile.
