---
id: T2906
title: Sliders: a swipe follows the fingers with natural scrolling off too
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-31
updated: 2026-12-31T09:15Z
parent: T2900
---

## Goal

A swipe along a slider (T2900) follows the fingers only while natural scrolling is on. With it off, the knob goes against the fingers on Linux: the app is told which way the content is to move, not which way the fingers went, and nothing tells it the setting.

It is on by default, and no setting in the desktop turns it off yet. So this is needed before such a setting is offered.

On a Mac the system says it with each scroll, and it is right there.

## Done when

- [ ] With natural scrolling off, a swipe to the right moves a slider to the right, on Linux too
- [ ] Checked on both processors, red without the change
