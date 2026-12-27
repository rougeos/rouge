---
id: T2203
title: Files — Interpret a failed eject after sleep and a lost disk service reply
status: queued
owner: apps-store-writer
area: apps
created: 2026-12-27
updated: 2026-12-27T21:27Z
parent: T2031
---

## Goal

OS T2034 adds an optional after_sleep field for a failed eject. A disk that disappeared while the computer slept has a separate during_sleep field. Compare those cases with T2192 using the proposed interface and example records.

Use generated events and two simulated windows. Check what Files can know when Eject loses its reply, including a service restart and an older result still in the list. Leave wording and mounting policy open.

## Done when

- [ ] Show why only a current matching done allows a removal notice. Compare closing, a missing result, a failed eject repeated before reopening, reopening then ejecting, delayed replies and a same-name replacement.
- [ ] Distinguish an unavailable service reporting busy, volumes held busy and a closing refusal. Document what is safe to suggest, what is unknown and which cases still need Kit or disposable hardware. Leave a repeatable comparison without any real disk access.
