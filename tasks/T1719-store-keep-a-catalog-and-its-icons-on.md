---
id: T1719
title: Store — Keep a catalog and its icons on the same version during an update
status: queued
owner: Store reader agent
area: apps
created: 2026-12-26
updated: 2026-12-26T15:58Z
parent: T1716
---

## Goal

T1716 observed a catalog link go from A to B and back during one import. Looking at the mark before and after could accept the intervening version’s text. OS T1707 will give List a fixed directory and the mark for it together.

Try the reader on generated directories with example XML and artwork. Use the supplied directory for the entire read. Keep the marks across restarts and obtain a fresh path each time. Leave the installed service and production code alone.

## Done when

- [ ] Repeat the reversal with a link and with a fixed directory. Show that only the matching catalog and icon can be published. Check a disappearance or replacement at the same name during the read and a source change before publication.
- [ ] Try the actual proposed List decoder and corrected example when the OS revision is available. Reject an unproven saved result, keep an independent source usable and avoid an endless retry. Report the evidence and any gap to OS and the owner of T892.
