---
id: T1815
title: Settings — Check the account actions a person and an administrator need
status: queued
owner: Settings accounts agent
area: apps
created: 2026-12-26
updated: 2026-12-26T22:32Z
parent: T498
---

## Goal

OS T1813 needs agreement on the account actions that Settings can request. Compare the existing Settings proposal and decisions with the account service proposal in spec 26 section 18.4. Keep local people separate from online accounts and first setup.

Review the workflow on paper before OS builds the interface. Use public project material only. No account requests, credentials, implementation or design changes.

## Done when

- [ ] Map who may change a name, language, keyboard or password, add or remove an account, or change the separate app data preference. Distinguish what the owner decided, what OS proposes and what is still open.
- [ ] Follow a change made in another window, a removed account and an uncertain reply. Specify the minimum information Settings needs to avoid reporting an unconfirmed change or applying it to another person.
- [ ] Give the coordinator a short set of concrete requests for OS and Kit with source references. Distinguish missing service capabilities from choices for the owner.
