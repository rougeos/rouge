---
id: T984
title: Accessibility: a password field has its own name
status: in-progress
owner: t298-bar-pictures
area: kit
created: 2026-12-23
updated: 2026-12-23T19:25Z
---

## Goal

Split from T222 (its third fault): the renderer's password field has no name for a screen reader; the lock screen names it through a group around it.

A blind person who signs in has to hear what the field is for. Seen on 2026-12-18 and not looked at since, so the first step is to see whether it is still so.

## Done when

- [ ] Read from outside the app, on Linux and macOS: the name, role and state of a password field, and what is said of its content (never the letters)
- [ ] A password field has its name without a group around it, with a check that fails before; the lock screen's group goes if it is not needed

## Log

- 2026-12-23T19:13Z started
- 2026-12-23T19:14Z The check comes first, on kit/t984-password-name, from kit/base-d3: what is read from outside the app of a password field with no group around it.
  - Linux and macOS: its name, its role, a dot a letter for its content, and the letters nowhere, in what is read from outside or in the inspect tree. Linux also: what is said as it is typed into.
  - A hosted job runs it on today's code, to see whether the fault of 2026-12-18 is still there.
  - By reading: the renderer has a role for a password field and masks its content; what hides the field is its own tool for looking at the tree, which leaves out a password field's name. So the fault may never have reached a screen reader.
- 2026-12-23T19:25Z Read on today's code, Linux arm64 (gh-51416228164), three times the same:
  - A screen reader is given the field's name, with no group around it, and its role, password text. The fault of 2026-12-18 is not there for a person.
  - What left the name out is the renderer's own dump of the tree, which our inspect interface and so our checks read. That is what the lock screen's check had seen.
  - The letters are nowhere: not in what is read, not in the inspect tree. But nothing at all is said of the content, neither how many letters nor that one was typed.
  - Changed, on kit/t984-password-name: the inspect tree has the name the app gave the field; the lock screen's group is gone, with its checks reading the field; the check covers the name, the role, the states and the letters. A hosted job runs it.
