---
id: T1598
title: A banner's glass keeps a sharp edge while the banner blurs
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-26
updated: 2026-12-26T08:48Z
parent: T203
---

## Goal

A banner blurs as it comes and goes, and one of its edges does not blur with it.

What the pictures show, partway through a banner's fade: its text, its icon and its picture are blurred, and so is most of its shape. Its glass (the material that blurs what is behind it) keeps a fairly sharp edge at the banner's end side for about 0.2 s.

Seen on the software painter only, on 2026-12-26 (T203, 458541bcc). Not looked at on a graphics card. At rest nothing is wrong.

The owner has been told in T203's thread that it is kept for later, and said of the design: "Let's ship that for not. We'll iterate for details later."

First only the question of where it comes from: is the material's own shape left out of the blur that the rest of the element gets? No repair before that is answered.

## Done when

- [ ] Read in the code and shown on a small example: whether the material's own shape is left out of the element's blur, and why only one side shows it
- [ ] Said whether a graphics card draws it too
- [ ] A repair proposed with its cost, or the reason to leave it
