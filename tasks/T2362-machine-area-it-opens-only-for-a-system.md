---
id: T2362
title: Machine area: it opens only for a system that we signed
status: in-progress
owner: os-coordinator
area: os
created: 2026-12-28
updated: 2026-12-29T10:33Z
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
