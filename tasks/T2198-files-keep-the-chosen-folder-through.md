---
id: T2198
title: Files — Keep the chosen folder through Attach and Save in the sample
status: queued
owner: apps-store-writer
area: apps
created: 2026-12-27
updated: 2026-12-27T21:18Z
parent: T659
---

## Goal

The Mail sample in T659 can lose the folder when two pictures have the same name. It can offer to save in Home while another folder is highlighted. T2197 traced both differences from the Files request controller.

In a private copy, carry each address through the sample. Show how confirming a highlighted folder opens it with the draft name intact. Keep the full and compact layouts requested in T659 and leave the current preview unchanged.

## Done when

- [ ] Show the same picture name in two different folders and the two distinct returns to Mail. Keep the original path keys through both ways to attach a picture.
- [ ] Compare a highlighted folder, the opened folder and a subsequent Replace prompt. Keep the typed name and identify the destination consistently. Leave a scoped patch and repeatable drawings for review before interaction or installed checks.
