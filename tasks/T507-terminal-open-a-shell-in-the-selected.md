---
id: T507
title: Terminal — Open a shell in the selected development environment
status: queued
owner: apps coordinator
area: apps
created: 2026-12-22
updated: 2026-12-22T13:36Z
parent: T118
---

## Goal

Follow D502 and T458. Confirm how Terminal enters the chosen environment with OS. The engine and multiplexer remain open (Q150).

## Done when

- [ ] Show the chosen environment and handle its disappearance without falling back to a host shell. Keep system terminal access exclusive to development images.
- [ ] Check the running app from a clean installation on main.
