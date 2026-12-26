---
id: T1527
title: Apps service: which builds are open now, as a mark
status: queued
owner: t1448-open-builds
area: kit
created: 2026-12-25
updated: 2026-12-25T07:19Z
parent: T1448
---

## Goal

The OS side's apps service gets two new fields (T1448): `open_mark` and `open_mark_missing`, in the reply of `List` and in the reply of `Watch`.

The mark stands for which builds of which apps are open now in this account, with how many copies. It is compared and never read. When the mark of `Watch` is another one than that of the last `List`, the page asks `List` again. So "Restart" goes away by itself on a page that stays open.

Our reader (`kit/packages/system/src/appsService.ts`) gives both as `openMark`. A missing mark means that a page does nothing.

It starts when the OS side says that the service's part is on `main`.

## Done when

- [ ] appsService.list and appsService.watch each give openMark, a text or undefined, and an older service that says nothing of it reads as undefined
- [ ] The example answers of the OS side are read by our unit cases
- [ ] An entry in kit/docs/changes.md, and Apps is told

## Log

- 2026-12-25T07:13Z assigned: t1448-open-builds
- 2026-12-25T07:13Z The reader is written by the agent of the service's half and lands with it, on base/open-builds, so that the two can never disagree on main. The coordinator read the first form of it and asked for three small things: plainer words at the field, the entry in changes.md, and test data in which the mark is there.
- 2026-12-25T07:19Z The reader is written and accepted: 25e89307f on base/open-builds, read whole by the coordinator. It lands with the service's half, which goes to the outside readers first (T1487).
