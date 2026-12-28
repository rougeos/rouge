---
id: T1889
title: Notices: a title that runs from right to left begins on the other side than its body
status: in-progress
owner: t2382-name-edit
area: kit
created: 2026-12-27
updated: 2026-12-28T19:21Z
---

## Goal

A notice in Hebrew or Arabic has its title at the left and its body at the right, in an interface that runs from left to right. The two should stand on one side.

Seen in the pictures of the check for apps' notifications (T1832).

## Done when

- [ ] A notice whose words run from right to left has its title and its body on the same side, in the banner and in the column, and the side is the one that Settings, menus and lists use for such words in an interface that runs from left to right.
- [ ] A picture of a notice in Hebrew or Arabic beside one in English stands in the canvas.

## Log

- 2026-12-28T19:19Z assigned: t2382-name-edit
- 2026-12-28T19:19Z started
- 2026-12-28T19:21Z Cause, from the renderer's rule (T1363): one line of right-to-left words stands at the left, as in a list; wrapped lines stand by their own letters, so a wrapped body is at the right. The card now places both at the interface's start (a mark and an isolate, letters and punctuation run as before). No renderer change. Check notice-side and a canvas entry; trial run gh-52367558761.
