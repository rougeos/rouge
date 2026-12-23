---
id: T1051
title: Default apps — Keep simultaneous choices from Settings and Files
status: queued
owner: kit coordinator
area: kit
created: 2026-12-23
updated: 2026-12-23T21:13Z
parent: T625
---

## Goal

Settings (T1043) and Files (T1050) can both save a default. They can run in separate processes. In cc1c91cfb the mutex in save_by and the test with two threads cover one process. The platform tool replaces the whole list.

Try choosing one viewer for images in Files while choosing an editor for text in Settings, with two processes and an isolated list. Check whether both choices survive after both report success. A lost choice across processes is a risk from inspection, still to be reproduced.

## Done when

- [ ] Check simultaneous changes to different kinds from two processes. Record what each caller sees and what a fresh lookup returns for both kinds. Include a third unrelated choice.
- [ ] If one choice can erase the other, protect the shared update across our callers, including a slow write after the caller timed out. Keep the wait bounded, preserve the existing refusal rules and test both Linux targets.
