---
id: T547
title: CrossFade: a text longer than its box is cut with an ellipsis
status: queued
owner: coordinator
area: kit
created: 2026-12-22
updated: 2026-12-22T17:05Z
---

## Goal

Found in the header navigation round (T545, 2026-12-22): a CrossFade whose text is longer than its box draws past it instead of ending in an ellipsis.

The smallest example: a row 200 pt wide holding a CrossFade of a long title.

The round's branch carries a two-line fix (the layer may shrink; the words may shrink and have no minimum width). It lands on its own, with a check, since every header title depends on it.

## Done when

- [ ] A check: a long text in a CrossFade stays inside its box and ends in an ellipsis, at rest and during a change; seen to fail without the fix
- [ ] kit/docs/changes.md says what an app's author gets

## Log

- 2026-12-22T17:05Z From the header navigation round, second iteration: the fix to the layer and the words is not enough alone. CrossFade's outer box does not shrink either, so the prototype passes it className='shrink'. To settle here: whether the box shrinks by default, with the existing cross-fade checks and pictures counted for any change.
