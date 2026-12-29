---
id: T2362
title: Machine area: it opens only for a system that we signed
status: in-progress
owner: os-coordinator
area: os
created: 2026-12-28
updated: 2026-12-29T12:42Z
parent: T246
---

## Goal

The small encrypted area that holds the computer's accounts and networks opens only for a system that we signed (D110; spec 04, section 3.6.2).

Today the security chip gives its key to any system that is started on the computer. That is written in spec 26, section 18.3.

An administrator will be able to give a new password (D464), and the key for that lies in this area. So this comes before the first release that has it.

## Done when

- [ ] A page says what the key is bound to, and how a person gets back when a check no longer fits: an update, a rollback, new firmware, new start-up keys
- [ ] On virtual firmware a system that is not signed by us does not get the key, and ours does after an update and after a rollback
- [ ] Read by both outside readers before it lands

## Log

- 2026-12-29T10:33Z started
- 2026-12-29T11:08Z Comparing what the key can be bound to (a signed policy for the measured system, the Secure Boot state, or both), with a trial on virtual firmware; no change to the image.
- 2026-12-29T11:09Z Draft page written for the coordinator, with four choices for the owner; the trial is running.
- 2026-12-29T12:35Z Trial on virtual firmware done: bound to the Secure Boot state and our signed policy, our system gets the key after an update and a rollback; an unsigned or unvouched one does not. The signed policy alone is not enough. Page and choices are with the coordinator; a way back for a person has to be built first.
- 2026-12-29T12:36Z The page is written, and tried on a virtual computer with 13 starts. The computer's own encrypted area then opens after an update, after going back to the version before and with a new release key of ours. It stays shut for another system and with Secure Boot switched off.
  - When a check no longer fits, for example after some firmware updates, a person types a recovery key at the start. That way back has to be built first.
  - Both outside readers read the design now; then the choices go to the owner.
- 2026-12-29T12:42Z Both outside readers have read the design. What the key is bound to holds. A temporary key for planned changes is dropped.
  - They warn that everyday things, such as a docking station, can already change what the chip checks. So the second version of the page first asks how a person gets in with their name and password alone, so that a refusal harms nobody.
