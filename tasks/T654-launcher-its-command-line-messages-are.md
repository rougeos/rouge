---
id: T654
title: Launcher: its command-line messages are not localized
status: queued
owner: unassigned
area: kit
created: 2026-12-23
updated: 2026-12-23T06:37Z
---

## Goal

The launcher's command-line messages (an unknown app, a refused path, an app that did not start) are plain English in the code. New text is written localized from the start (D95, D217), and these came before a Rust helper had a way to do it.

A message a person reads in a terminal is localized. An error's machine name on the bus is not.

## Done when

- [ ] The launcher's messages to a person come from its catalogs, English included, and the text check covers them
