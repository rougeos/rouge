---
id: T1952
title: Framework: an app declares what an agent may ask of it
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-27
updated: 2026-12-27T04:35Z
parent: T1613
---

## Goal

An app says once, beside its commands, what an agent may ask of it: actions with their inputs and results, and things to read. No code for agents beyond that.

The rules are the owner's (D437) and the form is in specs/38-agents-use-apps.md, part a, with the four rules that came from Files, Preview and Notes (T1800).

These are pieces 1 and 2 of that spec's order: the declaration, and the handlers that answer with no window open. The system's service (T1928) comes after them and offers nothing before they exist.

## Done when

- [ ] A command and a reading can carry inputs, a result and a title in the framework, checked at build time, in the form of spec 38 part a or a better one agreed with the coordinators of OS and Apps
- [ ] An app's list of what it offers is a file in its package that the system can read without starting the app
- [ ] A call is answered by the app with no window open, tied to one window or exact items where it needs them, and says done, failed or not known
- [ ] The guide for writing apps has it with one real example, and Apps has read it
