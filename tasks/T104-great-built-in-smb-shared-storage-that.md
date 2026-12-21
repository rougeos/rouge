---
id: T104
title: Great built-in SMB: shared storage that professionals can work on directly (D169)
status: queued
owner: os coordinator
area: os
created: 2026-12-17
updated: 2026-12-17T23:36Z
---

## Goal

Part of the vision, not for now.

The owner, 2026-12-17: "great builtin SMB support. Existing linux solutions aren't amazing. SMB is essential for professionals to work on shared storage, like movie editing directly from a NAS and other such workflows. We will need something great and bulletproof there."

(D169).

Where the image stands (checked on the lab desktop that day): the kernel's SMB client is built as a module (cifs 2.61, with DFS, Kerberos upcalls and the local cache), and nothing else is there: no mount helper, no user-space SMB library, no way for a user to find, sign in to or mount a share.

Open points are Q164.

The work, in the coordinator's reading:
- a share appears to every app as ordinary files at a real path, mounted through the kernel's client by an OS service on the user's behalf (no terminal, no root);
- found on the network and added from the Files app;
- credentials kept per user;
- fast enough for video editing off a NAS, with numbers to prove it;
- and above all it survives what breaks SMB on Linux today: the server going away, the network changing, sleep and wake, a slow link, without frozen apps or lost writes.

## Done when

- [ ] A design put to the owner, with what 'great' and 'bulletproof' are measured by: throughput and latency targets on 1, 2.5 and 10 Gb links, and the list of failures it must survive
- [ ] A user finds a share, signs in and mounts it from the desktop, and every app (sandboxed ones included) reads and writes it at full speed
- [ ] Measured against macOS on the same NAS and network: sustained read and write, many small files, scrubbing a large video file
- [ ] The failure tests pass in every build and on the lab: server restarted, cable pulled and put back, sleep and wake, network changed, share full, credentials changed
