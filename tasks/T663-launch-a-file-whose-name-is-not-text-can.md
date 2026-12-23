---
id: T663
title: Launch: a file whose name is not text can be opened in an app of ours
status: queued
owner: coordinator
area: kit
created: 2026-12-23
updated: 2026-12-23T06:54Z
---

## Goal

An app of ours cannot be given a file whose name is not text: onLaunch gives paths as strings, so the launch is refused (NotText). Files shows such files, and other apps open them, but Preview could not.

Found by the study of opening a file from an app (T625, kit/docs/proposals/open-file.md).

## Done when

- [ ] onLaunch gives the exact bytes when a name is not text, typed so that an app cannot take them for text by mistake; a check opens such a file in an app of ours; changes.md says it
