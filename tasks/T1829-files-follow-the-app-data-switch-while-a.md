---
id: T1829
title: Files — Follow the app data switch while a folder is open
status: queued
owner: Files actions agent
area: apps
created: 2026-12-26
updated: 2026-12-26T22:58Z
parent: T771
---

## Goal

OS T1607 needs to know what Files does if the person can no longer edit their own app data. Review existing Files actions and the T771 design against D525, D534 and D535.

Trace two open views when the switch changes or the account list disappears. Keep recovery copies and the separate Move to Trash choice distinct from editing an app’s files. Use source and invented examples only. Leave the actual app, service and preview untouched.

## Done when

- [ ] Map the available actions, shortcuts and pending confirmations to the actual Files code or design. Distinguish what exists from what is planned.
- [ ] Show how two views respond to turning edits off, losing the reading, and removing or replacing the installation. Include an already authorized recovery copy. Flag any unsettled behavior separately.
- [ ] Give Apps a short recommendation for OS and Kit on the information Files needs, with source references and a concrete failure case. Do not design a new service or change an owner decision.
