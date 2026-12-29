---
id: T2327
title: Renderer: the right button's press keeps its order with the window's activation
status: queued
owner: t614-notch-title
area: kit
created: 2026-12-28
updated: 2026-12-29T00:19Z
parent: T2239
---

## Goal

On Linux the renderer keeps the order in which the compositor sent a press and the change of the active window for the left button alone.

An app that is busy and reads a right press late takes it for an ordinary one. In a web page the press that brings a window forward then reaches the page (found in T2239; not seen with a press as long as a hand's).

The same change for the right button, as a patch of ours. It goes with the next move of the renderer's pin, not with one of its own.

## Done when

- [ ] A right press and its release sent at once to a window behind are taken as the press that brings it forward, in 20 of 20 rounds with a busy app; seen red without the patch

## Log

- 2026-12-29T00:19Z assigned: t614-notch-title
