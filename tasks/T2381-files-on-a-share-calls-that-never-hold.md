---
id: T2381
title: Files on a share: calls that never hold up an app when the server is gone
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-28
updated: 2026-12-28T12:57Z
parent: T104
---

## Goal

When the server of a shared folder goes away, a program that reads there waits, for seconds or for minutes. An app must not stand still meanwhile.

Agreed with the base system for T104: calls on a share run in a process of their own, one for each connection, which can be left behind. An app uses `@rouge-kit/fs` for them and not `node:fs`. Which path is on a share comes from the base's state file, never from a look at the disk.

When that process does not answer within a limit, the call ends as interrupted and the app goes on. Further calls on that connection are refused at once until the state says otherwise. An app never looks at the folder to draw a row.

Files has to use `@rouge-kit/fs` there.

It begins once the base's design of T104 is settled.

## Done when

- [ ] An app that reads a folder on a share whose server is gone goes on drawing, and the call ends as interrupted within its limit
- [ ] Further calls on that connection are refused at once until the base says that it is back
- [ ] A share that hangs does not hold up a disk of the computer or another share
- [ ] Checked on Linux against a server that is stopped, with a check seen red without the change
