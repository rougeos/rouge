---
id: T984
title: Accessibility: a password field has its own name
status: done
owner: t298-bar-pictures
area: kit
created: 2026-12-23
updated: 2026-12-23T22:44Z
---

## Goal

Split from T222 (its third fault): the renderer's password field has no name for a screen reader; the lock screen names it through a group around it.

A blind person who signs in has to hear what the field is for. Seen on 2026-12-18 and not looked at since, so the first step is to see whether it is still so.

## Done when

- [x] Read from outside the app, on Linux and macOS: the name, role and state of a password field, and what is said of its content (never the letters)
- [x] A password field has its name without a group around it, with a check that fails before; the lock screen's group goes if it is not needed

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
- 2026-12-23T19:41Z Checked on Linux arm64 at 584a46856 (gh-51418457713): `description` three rounds, every line passes, the password field's two among them; `assistive`, `lock-screen` (39 checks) and `prototypes` (288, the lock screen's field by its own name) pass.
  - Fails before: the inspect tree had no name for the field in today's code (gh-51416228164, null in place of "Password for Ada").
  - `shell-menus` was not judged there: no compositor of ours on that machine. macOS and x86_64 have not run.
  - Ready for a joint tree: the own diff is 3e81a710e..584a46856, two commits. It stands on T376's commit, whose check it extends.
- 2026-12-23T19:41Z checked: A password field has its name without a group around it, with a check that fails before; the lock screen's group goes if it is not needed
- 2026-12-23T20:10Z On the main of tree D (8297f3d5e) with the two tasks beside it, as `kit/t996-on-d` at dcd3b4fa9: T984's commit met two changes there, and is settled by hand (an act on a popup now names its surface, T808; and the list of changes). T981's and T996's own changes are the same. A hosted job runs all three (gh-51427374754).
- 2026-12-23T20:30Z On the new main with all three together (kit/t996-on-d, dcd3b4fa9, both renderer patches; hosted run gh-51427374754, arm64): description twice, assistive twice (stored trees 114 and 312 match), lock-screen (39 and the 2 about the dots), prototypes (288), shell, shell-inspect and several-surfaces pass; no FAIL.
  - Not judged there for want of our compositor: overlay-surfaces and several-surfaces' half in ours. The joint tree's run judges them.
- 2026-12-23T22:10Z Read in the fifth tree's run (51443097444, kit/joint-e1 at 0658efee2), from outside the app:
  - Linux arm64: a password field with the name "Password for Ada", eight dots for eight letters, its states (enabled, focusable and editable among them), and no letter anywhere.
  - macOS: a secure text field (AXSecureTextField) with the same name, enabled, eight dots for eight letters, and no letter anywhere.
- 2026-12-23T22:10Z checked: Read from outside the app, on Linux and macOS: the name, role and state of a password field, and what is said of its content (never the letters)
- 2026-12-23T22:44Z done

## Result

On main in 3bc3dea71: a password field has its accessible name without a group around it; kit run 51450202634 and desktop run 51450207748, read job by job (Linux arm64 and macOS).
