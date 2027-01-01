---
id: T3043
title: Terminal: no empty picture as a tab closes
status: in-progress
owner: kit-coordinator
area: kit
created: 2027-01-01
updated: 2027-01-01T12:02Z
---

## Goal

As a terminal goes away (a tab closed, a page left), its view can show one picture without its text before it is gone. A person sees a short empty flash.

Seen once, in the check of every canvas entry's first frame: from the entry Terminal to Terminal panels, the first picture was still the old page, with the terminal empty (run 53133145554, arm64). The same code is on main.

The likely cause: the terminal is closed on a way of its own, and the picture that no longer has its view comes a moment later.

## Done when

- [ ] A terminal keeps its text in every picture until its view is gone, with a check that was red before
- [ ] Looked at in Terminal: a tab closed beside another, and the last tab of a window

## Log

- 2027-01-01T12:01Z started
- 2027-01-01T12:02Z Checks pushed first on kit/t3043-terminal-last (b8b2be5dc9), then the repair (9ec621a7e1). Running both on hosted runners: the first should fail, the second pass.
