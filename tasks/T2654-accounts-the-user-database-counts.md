---
id: T2654
title: Accounts: the user database counts connections by account
status: queued
owner: os-coordinator
area: os
created: 2026-12-29
updated: 2026-12-29T20:19Z
---

## Goal

The account service's user database counts open connections by user ID. It should count them by account.

An account has a range of further user IDs for its containers. These belong to the account and count with it.

## Done when

- [ ] Connections under an account's further IDs count with that account, with a test that is red before
- [ ] A lookup from a container still works
