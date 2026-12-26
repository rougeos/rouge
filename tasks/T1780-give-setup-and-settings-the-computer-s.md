---
id: T1780
title: Give setup and Settings the computer’s current and saved keyboard choices
status: queued
owner: unassigned
area: kit
created: 2026-12-26
updated: 2026-12-26T20:32Z
parent: T1778
---

## Goal

Onboarding (T497, OS T1757) and Settings need a typed way to apply a computer keyboard choice and distinguish what works for typing from what was saved. T1774 applies the layout in the compositor. It does not report a successful save to an app.

For example, change a Swiss keyboard from its French variant to plain. The live service can echo that change after a failed save. OS T1775 publishes the layout and variant kept on disk. A missing reading cannot confirm either choice.

Please agree the smallest shared interface with Apps and OS under D228. Keep the computer’s keyboard separate from a personal override (T1776).

## Done when

- [ ] An app can request a layout and variant, then observe the live and saved choices separately. Cover an empty variant, a missing reading, a refused write and a second edit while a reply is late.
- [ ] Document what the setup role can use before an account exists. Give both apps a repeatable example using the public types and a stand-in, and name any missing support on the image.
