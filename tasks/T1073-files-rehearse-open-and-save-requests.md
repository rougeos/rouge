---
id: T1073
title: Files — Rehearse Open and Save requests before the first window
status: done
owner: Files dialogs agent
area: apps
created: 2026-12-23
updated: 2026-12-23T22:01Z
parent: T659
---

## Goal

Kit requires Files to register for file requests before the first render. The Files process may start without a browser window and receive a request before its folder preload finishes.

Use a private trial with the real Files startup code and controlled Kit transport. Keep the desktop route disabled and the design preview unchanged.

## Done when

- [x] Prove registration happens once, before rendering. Deliver requests before, during and after preload. Opening and closing a browser must leave independent requests intact.
- [x] Check caller loss before presentation, a late pin and session shutdown. Demonstrate that the process stops taking new requests and releases existing requests without presenting abandoned dialogs.
- [x] Report any missing Kit events or startup changes, with repeatable evidence and a proposed small integration step. Leave live activation for T659.

## Log

- 2026-12-23T21:57Z started
- 2026-12-23T21:57Z Kit stop unregisters the server and withdraws only untaken offers. Running choices still belong to the same server. The first Files render occurs before windowless Home preload. Rehearsing registration immediately before that render and stopping admission before dialog disposal.
- 2026-12-23T21:59Z A private registration before render ran once on both visible and windowless starts. Two callers reached the real session while the preload promise was held. A browser opened and closed without losing either request or canceling the controlled transfer. Caller loss suppressed a late pin.
- 2026-12-23T22:00Z All eight isolated Linux arm64 startup scenarios passed twice with identical records. Files types passed. Cancel worked with an actual directory read held. Both registration failures left the browser usable. Untaken offers stayed untaken after stop. No subscriptions or held choices remained.
  - Create the presenter and register once in startFiles before the initial render. The preload promise can finish after the session has closed. Preserve the chooser separately when a browser is dismissed. The actual presentation and desktop activation remain open.
- 2026-12-23T22:00Z checked: Prove registration happens once, before rendering. Deliver requests before, during and after preload. Opening and closing a browser must leave independent requests intact.
- 2026-12-23T22:00Z checked: Check caller loss before presentation, a late pin and session shutdown. Demonstrate that the process stops taking new requests and releases existing requests without presenting abandoned dialogs.
- 2026-12-23T22:00Z checked: Report any missing Kit events or startup changes, with repeatable evidence and a proposed small integration step. Leave live activation for T659.
- 2026-12-23T22:00Z blocked: Waiting for Apps review of the rehearsal. Real activation stays with T659.
- 2026-12-23T22:01Z Reviewed the startup changes in the private copy, checked evidence hashes and repeated all eight Linux arm64 cases. The held directory read produced one fewer wait event in this replay. All outcomes and other events matched, with six registrations and six stops. No held choices or subscriptions remained.
- 2026-12-23T22:01Z done

## Result

Files can receive requests before its first render without opening a browser. Register and attach inside startFiles. Keep the dialog presenter alive across browser close. Waiting for Home can leave the caller with a session that has already ended.

The controlled trial passed eight startup cases. No production code changed. T659 retains real windows and desktop activation.
