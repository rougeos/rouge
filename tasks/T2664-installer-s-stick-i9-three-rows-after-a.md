---
id: T2664
title: Installer's stick, I9: three rows after a killed service are red on a hosted machine
status: in-progress
owner: os-coordinator
area: os
created: 2026-12-29
updated: 2026-12-29T23:25Z
parent: T2622
---

## Goal

On a hosted machine the whole test I9 is red on three rows, with image 29's own files: "killed: nothing left", "stopped: failed" and "stopped: nothing left". In image 29's full run the same test passed.

Find out which it is: the test's timing, or a fault of the installer's service after it was killed. Repair it where it is.

## Done when

- [ ] The cause of the three red rows is shown, in the test or in the service
- [ ] I9 passes three times in a row on a hosted machine, whole

## Log

- 2026-12-29T23:25Z started
