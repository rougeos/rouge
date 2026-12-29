---
id: T2619
title: Session: how much of the message bus one app may use
status: queued
owner: os-coordinator
area: os
created: 2026-12-29
updated: 2026-12-29T13:15Z
---

## Goal

All programs of a signed-in person talk over one message bus. T2443 sets what one connection may use. An app can open several connections, so what one app may use as a whole needs a limit of its own.

First a page: where such a limit belongs, what the usual apps need, and the smallest way to have it. Then it is built and tested on an image.

## Done when

- [ ] It is decided where the limit is kept, with figures from ten common apps
- [ ] An app that reaches it is refused, and the desktop and other apps go on, shown on an image
