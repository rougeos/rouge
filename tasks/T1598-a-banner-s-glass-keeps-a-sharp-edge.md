---
id: T1598
title: A banner's glass keeps a sharp edge while the banner blurs
status: done
owner: t1118-zoom
area: kit
created: 2026-12-26
updated: 2026-12-28T22:43Z
parent: T203
---

## Goal

A banner blurs as it comes and goes, and one of its edges does not blur with it.

What the pictures show, partway through a banner's fade: its text, its icon and its picture are blurred, and so is most of its shape. Its glass (the material that blurs what is behind it) keeps a fairly sharp edge at the banner's end side for about 0.2 s.

Seen on the software painter only, on 2026-12-26 (T203, 458541bcc). Not looked at on a graphics card. At rest nothing is wrong.

The owner has been told in T203's thread that it is kept for later, and said of the design: "Let's ship that for not. We'll iterate for details later."

First only the question of where it comes from: is the material's own shape left out of the blur that the rest of the element gets? No repair before that is answered.

## Done when

- [x] Read in the code and shown on a small example: whether the material's own shape is left out of the element's blur, and why only one side shows it
- [x] Said whether a graphics card draws it too
- [x] A repair proposed with its cost, or the reason to leave it

## Log

- 2026-12-28T22:32Z assigned: t1118-zoom
- 2026-12-28T22:32Z started
- 2026-12-28T22:38Z By reading, before the example has run: the glass is written into the frame before the layer that the element's own blur opens, on purpose (a card that fades still blurs what is behind it), and that code is the same for both painters. So the glass's shape is outside the blur: it keeps its sharp outline, at the element's opacity, while the tint, the text and the shadow inside the layer blur.
  - First pictures of a small example (hosted job gh-52400403130, software painter; its measuring stopped on a wrong scale): over a plain colored ground the sharp outline shows on all four sides, not on one.
  - Running now: the same on both painters, with figures, and over a gray ground that changes 8 pt after the card's end side.
- 2026-12-28T22:43Z Answered, on both painters (hosted job gh-52400837642, trial branch kit/t1598-glass; the graphics painter on a software driver, no real card tried).
  - The glass is left out of the element's blur on purpose, and its outline is sharp on all four sides. It shows only where the blurred ground differs from the ground: on gray that changes 8 pt after the end side, the largest step between neighboring pixels is 14 of 255 at the end side and 0 at the other three; on one plain colored ground it is 10 on all four.
  - Repair, if wanted: the glass's outline takes the element's own blur; one patch on the fork (the record, the software painter, two shaders), carried at every move. Drawing the glass smaller under the tint is not enough (14 becomes 9 or 5, 10 becomes 8 or 7; gh-52401180925).
  - Proposed: leave it. Of the shipped apps only the banner has both, and in the desktop a banner has no glass to see.
  - Found beside it: in the desktop nothing is blurred behind a banner, as its surface holds nothing else. Its color in a picture of the 66th's x86_64 job is the tint alone, where the dock's has the material. The question's card and the app switcher are written the same way (by reading). Told to the coordinator, who decides on both.
- 2026-12-28T22:43Z checked: Read in the code and shown on a small example: whether the material's own shape is left out of the element's blur, and why only one side shows it
- 2026-12-28T22:43Z checked: Said whether a graphics card draws it too
- 2026-12-28T22:43Z checked: A repair proposed with its cost, or the reason to leave it
- 2026-12-28T22:43Z done

## Result

Answered: no repair.

The glass is drawn before the layer that a banner's own fade and blur use, on purpose, so that a fading card still blurs what is behind it. Its outline stays sharp on all sides, and shows only where the ground changes near it.

A right repair is a patch on the renderer that we would carry at every move. On the desktop the fault cannot be seen today.

Found beside it: on the desktop nothing is blurred behind a banner at all. That is T2491.
