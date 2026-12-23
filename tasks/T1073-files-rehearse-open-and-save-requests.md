---
id: T1073
title: Files — Rehearse Open and Save requests before the first window
status: in-progress
owner: Files dialogs agent
area: apps
created: 2026-12-23
updated: 2026-12-23T21:57Z
parent: T659
---

## Goal

Kit requires Files to register for file requests before the first render. The Files process may start without a browser window and receive a request before its folder preload finishes.

Use a private trial with the real Files startup code and controlled Kit transport. Keep the desktop route disabled and the design preview unchanged.

## Done when

- [ ] Prove registration happens once, before rendering. Deliver requests before, during and after preload. Opening and closing a browser must leave independent requests intact.
- [ ] Check caller loss before presentation, a late pin and session shutdown. Demonstrate that the process stops taking new requests and releases existing requests without presenting abandoned dialogs.
- [ ] Report any missing Kit events or startup changes, with repeatable evidence and a proposed small integration step. Leave live activation for T659.

## Log

- 2026-12-23T21:57Z started
