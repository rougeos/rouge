---
id: T3088
title: Screen readers: a new order inside a box without a role is told too
status: queued
owner: kit-coordinator
area: kit
created: 2027-01-01
updated: 2027-01-01T18:29Z
parent: T3087
---

## Goal

T3087 tells screen readers when the rows of a table or a list change their order. Children inside a box that the accessibility tree leaves out, such as a plain row of buttons with no role, are still not told: the object that a reader sees did not change itself.

The renderer's Windows side handles this already, its Linux side does not. No case in our own apps is known.

## Done when

- [ ] A row of buttons in a plain box, put in another order, is told to a reader that remembers it, in a check that is red before
- [ ] Nobody listening: no more work than today
