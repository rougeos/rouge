---
id: T2217
title: Popovers: focus that the app asks for reaches a popover in a surface of its own
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-27
updated: 2026-12-27T22:00Z
parent: T2043
---

## Goal

What an app asks for itself (`Tx::focus`, a password field's `focus()`) is done on the window's tree. A popover that has a surface of its own runs apart from it, so the request never arrives there.

Found with T2043. It matters for the menu bar's panels, whose popovers always have a surface of their own: a wrong network password, for example, should put the caret back in the field.

## Done when

- [ ] `Tx::focus` and a password's `focus()` move the keyboard inside a popover in a surface of its own, on Linux and macOS
- [ ] A check seen red without it; docs/overlays.md no longer names the gap
