---
id: T2784
title: Components — A standard banner inside an app window
status: in-progress
owner: Kit design agent (banner)
area: kit
created: 2026-12-30
updated: 2026-12-30T11:43Z
waiting: the owner
parent: T496
preview: canvas kit/t2784-banner: Banner: compare
---

## Goal

A person needs to know when a change has not saved, what remains safe and what they can do. Give apps one small in-window banner for this. Let the app retain the edit and its action. Desktop notifications are separate.

The owner on T496, December 30, 2026 UTC

“And for this, get another agent to start work on standardized banners, this one is terrible.”

Please assign a fresh agent. The temporary Notes row sits below the editor and offers Retry after a refused save or Save a Copy after a competing edit. It is 44 pt high for a short message. The regular Notes work goes ahead separately. Keep T2781 focused on preventing the failure itself.

## Thread

- 2026-12-30T11:22Z agent, state: A fresh designer has begun. The first designs to compare come here, in a real window.
- 2026-12-30T11:43Z agent, iteration 1: Three banners for an app's window. Press Open Preview, then switch between them above the window.
  - A: Top is a strip over the text. B: Floating is a card over the last lines. C: Bottom line is a faint line under the text.
  - Each has two cases, "Not saved" and "Changed elsewhere", with short or long words and a small or wide window. The Banner switch shows it coming and going.
  - I would take A: you see it before the text, it covers nothing, and one line is enough. The text moves down by the height of the strip.
  - None can be closed while the problem stands.
  - Your turn: A, B or C, and what is wrong with it?

## Done when

- [ ] A different designer checks the component in a real window, including the 412 pt Notes editor, with a short action, a longer action and text that wraps. Coordinate one shared design with Apps.
- [ ] Document how to use the shared component for an in-app warning. Check accessible announcement, keyboard actions, focus while typing, large text and both themes. Check the component on both processors.

## Log

- 2026-12-30T11:22Z assigned: Kit design agent (banner)
- 2026-12-30T11:28Z started
- 2026-12-30T11:43Z First design round drawn on kit/t2784-banner, entry Components/Banner/Banner: compare.
  - Three designs: a strip at the top of the content, a floating card, a quiet line at the bottom.
  - Off-screen pictures checked in light and dark at 1x and 2x. The controls were not pressed and the motion was not watched. Not yet shown to the owner.
- 2026-12-30T11:43Z preview: canvas kit/t2784-banner: Banner: compare
- 2026-12-30T11:43Z First round posted: three designs over the same two cases, kit/t2784-banner. Pictures looked at off screen in light and dark. Pressing the controls and the motion were not tried by us.
