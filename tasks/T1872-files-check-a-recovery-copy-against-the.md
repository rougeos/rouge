---
id: T1872
title: Files — Check a recovery copy against the app’s current status after open
status: in-progress
owner: Files recovery agent
area: apps
created: 2026-12-27
updated: 2026-12-27T00:36Z
parent: T1155
---

## Goal

Kit T1865 proposes a fresh service reading after opening the file. OS T770 confirms that a removed app can keep the same identifier as the prior installation. A built-in app can have no installation identifier at all. Check what Files needs to compare before it lets the open file go to a copy.

Use the existing queue and producer trials with recording operations. Keep this a private comparison. Do not implement another service or decide an interface that belongs to OS or Kit.

## Done when

- [ ] Show what happens at removal with data kept, a newly confirmed visit to kept data, reinstallation, a built-in app reset and an unavailable reading. Include changes while the source is opening and while the fresh reading is pending. Distinguish an earlier call or Watch from the fresh reply.
- [ ] Preserve the original open file through dispatch and a later removal. Check Stop and closure of every held file on refusal, conflict and failure. Report the minimum information Files still needs from T770, T1331 or T1865, with a bounded replay.

## Log

- 2026-12-27T00:35Z started
- 2026-12-27T00:36Z T1865 can establish the order of opening and checking. A fresh answer still needs to distinguish installed from kept even with identical file, parent and installation identities.
  - I will compare both orders of a change during the read. For an app of the image I will keep the confirmed data folder open while checking its current name, including a reset that leaves the nested parent and file unchanged.
