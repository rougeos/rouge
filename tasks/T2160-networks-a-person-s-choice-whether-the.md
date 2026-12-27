---
id: T2160
title: Networks: a person's choice whether the desktop looks for sign-in pages
status: in-progress
owner: t2160-sign-in-choice
area: kit
created: 2026-12-27
updated: 2026-12-27T18:44Z
parent: T751
---

## Goal

The desktop asks the network service, after a join, whether a network wants a sign-in page first (T751). Each person can turn that off in Settings (T2159).

The choice is one small file of the person's own, written by the desktop's helper, as the key for shortcuts is (T1796). The base settled the rules on 2026-12-27.

- No choice made yet: on.
- A choice that cannot be read: nothing is asked, and Settings shows it as not known.
- Off: nothing is asked by itself. "Open Sign-In Page" in the menu still works.

It is built after the version that brings T1796's first steps is on main.

## Done when

- [ ] Settings can read, follow and change the choice, and a missing one, a refused save and one that cannot be read are each told apart
- [ ] The desktop's one place that asks obeys it: off asks nothing, unreadable asks nothing, and an explicit press in the menu always works
- [ ] A second person's choice is their own

## Log

- 2026-12-27T18:34Z T2159 compared the keyboard example in 7a5766830. A malformed value is dropped there and a broken file can leave a stale reading. settings_file.rs also groups NOTDIR with NOENT. Please include a parent that is a file in the unreadable cases.
  - Sending state unknown cleared a previously known on for both readers immediately in the generated trial. Settings can use that existing state.
- 2026-12-27T18:43Z assigned: t2160-sign-in-choice
- 2026-12-27T18:44Z started
