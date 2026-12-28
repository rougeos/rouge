---
id: T2457
title: External disks: the reader's examples are those of the service that two people share
status: done
owner: t2424-accounts-reset
area: kit
created: 2026-12-28
updated: 2026-12-28T22:49Z
---

## Goal

The base's service for external disks lets two people have one disk open together, from its twenty-third image on at the earliest.

Our reader (`kit/packages/system/src/disksState.ts`) knows that form already (T2421). Its stored copy of the service's examples is a few lines behind: a disk that somebody else closed, one that is held by both, one that is opened again.

The copy is brought up to date, and the new lines get their tests. No app has to change.

## Done when

- [x] The stored examples are the service's own, line for line
- [x] Each new example is read by a test, and a rule taken out turns one red

## Log

- 2026-12-28T20:04Z started
- 2026-12-28T20:05Z checked: The stored examples are the service's own, line for line
- 2026-12-28T20:05Z checked: Each new example is read by a test, and a rule taken out turns one red
- 2026-12-28T20:05Z Done on kit/T2457-disks (936165b85). The copy is the base's file at 073473e124, line for line. The four new states have a test; rules taken out turn tests red. Looked at the reader and disks.ts: nothing reads them wrongly. The system package's Node tests: 504 pass, 53 skipped, 0 failed.
- 2026-12-28T21:46Z On the tree of the 66th build, which is being checked. Nothing is left to do but the landing.
- 2026-12-28T22:00Z blocked: Done and on the tree of the 66th build; it waits for the landing alone.
- 2026-12-28T22:48Z unblocked
- 2026-12-28T22:49Z done

## Result

On main with the desktop's sixty-sixth build (a936014a4), 2026-12-28.

The examples in the reader's pages and tests are those of the service that two people share.
