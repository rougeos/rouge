---
id: T1855
title: Files and Settings — Check which language governs names after sign-in
status: in-progress
owner: Session language agent
area: apps
created: 2026-12-26
updated: 2026-12-27T00:00Z
parent: T658
---

## Goal

OS T1776 brings a person’s language to their session. Files chooses a default collator and folds text during search. Settings passes the language supplied by Kit to its default apps search. Check the existing behavior when the person and the computer use different languages.

Use the actual app functions on generated names in fresh, isolated workers or processes. Preserve the current designs and locale rules. No change to the host, system settings or personal files.

## Done when

- [ ] Trace which values reach the two callers from OS T1776 and Kit. Include language-sensitive case pairs, a name with combining characters and ordinary names. Check ordering, matches and the exact identity of a result across Files and its chooser.
- [ ] Report any disagreement with a repeatable example. Separate a missing Kit facility, a policy choice and an app defect if found. Distinguish the generated local environment from installed Linux.

## Log

- 2026-12-26T23:59Z reworded item 1 of 'Done when'; it was: Trace which values reach the two callers from OS T1776 and Kit. Use at least one language-sensitive case pair, a contact with combining characters and a control with ordinary names. Check ordering, matches and the exact identity of a result across the Files browser and its chooser.
- 2026-12-27T00:00Z started
