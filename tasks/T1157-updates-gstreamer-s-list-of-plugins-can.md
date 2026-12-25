---
id: T1157
title: Updates: GStreamer's list of plugins can keep an old entry
status: queued
owner: small-faults
area: os
created: 2026-12-24
updated: 2026-12-25T07:15Z
parent: T1147
---

## Goal

GStreamer keeps a list of its plugins in each person's cache folder and compares each plugin's date and size. Every file of our images has the same date, so after an update a changed plugin of the same size keeps its old entry.

Seen in a trial for T1147, not on a real computer. New plugins and plugins of another size are noticed. The way out is there since T1147: a date that follows from the file's content, put into the layer by the same step.

## Done when

- [ ] A plugin changed by an update, with the same size, is read anew by a person who has an old list
- [ ] Two builds of the image are still the same

## Log

- 2026-12-25T07:15Z assigned: small-faults
