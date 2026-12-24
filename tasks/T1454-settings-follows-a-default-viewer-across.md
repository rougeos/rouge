---
id: T1454
title: Settings follows a default viewer across a fresh reader on arm64
status: in-progress
owner: Settings defaults agent
area: apps
created: 2026-12-24
updated: 2026-12-24T12:52Z
parent: T645
---

## Goal

Exercise the landed Settings controller and Kit default-app interface on a disposable arm64 test account. Use only a private generated file type and generated test viewer entries. Do not launch any viewer. T1291 covers a viewer that changes during selection.

## Done when

- [ ] Check the initial reading, selection, fresh process and return to the initial default through the normal Settings interface. Compare Files’ independent reading when available. Name the first missing support if the test system cannot provide it.
- [ ] No real preferences, program launches, system registrations or desktop changes. Keep the test off the network and separate from the T372 and T644 designs. Use at most one test guest, verify it stopped and retain an offline replay.

## Log

- 2026-12-24T12:51Z started
- 2026-12-24T12:52Z Change of plan. The installed reader gets supported file types only from the image. A generated suffix cannot be used. Use an image-supported type on a generated file in the new test account. Keep the viewers and preferences private to that disposable account. Do not launch a viewer or change a real preference.
