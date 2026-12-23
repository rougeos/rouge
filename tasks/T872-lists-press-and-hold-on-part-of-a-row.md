---
id: T872
title: Lists: press and hold on part of a row
status: queued
owner: t251-fonts
area: kit
created: 2026-12-23
updated: 2026-12-23T15:33Z
---

## Goal

A row of a template list, or a part of it, can answer a press that is held.

Today a template row takes `onPress` only; anything else is an error at the first render.

Smallest example: `<Cell onPress={insert} onLongPress={openTones}>` in a `TemplateList` row.

Blocks: press and hold on an emoji for its skin tones, in the emoji picker (T616). Until then the tones open with Option and a click, or Option and Return.

Found in T616, `kit/docs/proposals/emoji-picker.md`, section 8.

## Done when

- [ ] A press held 500 ms on a cell of a template list's row calls the cell's onLongPress and not its onPress; a shorter press calls onPress only
- [ ] A press that becomes a scroll or leaves the cell calls neither
- [ ] A behaviour check covers the three cases, and kit/docs/lists.md and kit/docs/changes.md say so

## Log

- 2026-12-23T15:30Z assigned: t251-fonts
- 2026-12-23T15:33Z The words an app would write are with the Kit coordinator, sent together with T874's; nothing is built before the answer.
  - `onLongPress` beside `onPress`, on any element and so on a part of a template row. The renderer already has the held press.
