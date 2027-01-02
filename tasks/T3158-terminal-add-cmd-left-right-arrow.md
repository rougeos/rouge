---
id: T3158
title: Terminal: add Cmd+Left/Right Arrow shortcuts to switch tabs
status: queued
owner: apps-coordinator
area: apps
created: 2027-01-02
updated: 2027-01-02T00:26Z
parent: T507
---

## Goal

Add Cmd+Left Arrow and Cmd+Right Arrow (Mod+ArrowLeft / Mod+ArrowRight) keyboard shortcuts in Terminal to switch to the previous and next tab (wrapping or stopping cleanly at the ends, keeping keyboard focus inside the newly selected tab's active shell).

The owner, 2027-01-01: "Also: let's have CMD+arrow to change tab."

Verify shortcuts work cleanly while a shell pane is focused (intercepted before reaching the PTY, while keeping existing tab/pane shortcuts working) and reflect them in Terminal's menu bar / shortcuts.

## Done when

- [ ] Cmd+Left Arrow switches to the previous tab and Cmd+Right Arrow switches to the next tab in Terminal while keeping focus in the active shell
- [ ] Verified with Terminal keyboard tests on both architectures

## Log

- 2027-01-02T00:26Z Goes together with T3156, on kit/t3156-close-steps: the same keys and files. Aimed at desktop 97.
