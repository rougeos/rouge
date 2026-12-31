---
id: T2869
title: Web view: gestures over a page are glitchy
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-31
updated: 2026-12-31T05:20Z
parent: T2691
---

## Goal

Gestures over a web page feel as they do in the browser.

The owner, 2026-12-31T05:18Z, in T2691: "the gestures in chrome are glitchy, I'm not sure we're forwarding events correctly. That's a different problem though".

First step: a measurement. Record what the trackpad sends and what the page is given (phases, momentum, precise distances, pinch), on the Mac and on Linux, and compare the two.

## Done when

- [ ] What the page is given is compared with what the trackpad sent, for a scroll, a throw, a sideways stroke and a pinch
- [ ] Each difference found is repaired, with a check that is red without it
- [ ] The owner has tried it over a real page
