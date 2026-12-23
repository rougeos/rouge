---
id: T867
title: Compositor: one refused picture stops the painted frames of every window
status: in-progress
owner: t622-window-edge
area: kit
created: 2026-12-23
updated: 2026-12-23T14:29Z
---

## Goal

One picture that the frame painter refuses, or paints too late, must not take the painted frames away from every window.

Today, while a new set of pictures is being collected, one refusal, one question older than 5 seconds or no room gives the whole set up. Nothing is asked of the painter again until the theme changes or another painter starts. What was painted stays; every new size, title or window gets the plain emergency frame. At the first sign-in on a slow start, all of them do.

Found while two outside readers looked at T812; true on main by reading, not yet shown by a run.

The repair: a picture that is refused or comes too late counts as answered for that set. Its emergency picture is drawn, it is not asked again by the same painter, and the set still comes in whole but for that one. A question that nobody wants any more is dropped.

## Done when

- [ ] A check that fails on main: one refused picture while a set is collected, then a new window gets its painted frame all the same
- [ ] The same for a picture that comes too late, for no room, and for the first set at sign-in
- [ ] One client cannot hold all the open questions with titles that change
- [ ] Green on both painters, and landed before T812

## Log

- 2026-12-23T14:29Z started
