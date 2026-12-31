---
id: D448
title: Every app has a Home folder of its own on the disk, from the start
status: decided
date: 2026-12-27
decided_by: owner
supersedes: [D545]
superseded_by: []
refined_by: []
refines: []
specs:
  - specs/16-files-app.md
---

# D448: Every app has a Home folder of its own on the disk

A sandboxed app never sees the person's real Home. In its place it gets a folder that belongs to that app alone, kept on the disk from the first start on.

**Status:** decided on 2026-12-27 by the owner in T1910. It replaces the starting point of [D545](D545-refuse-temporary-home-writes.md) before that was built. Not built yet (T2297).

## Context

Until now that place is in memory. What an app writes there is gone when the app closes, without a word. An app that draws its own Save dialog can lose a document that way.

D545 chose the strict way to start with: such a write is refused, so the app has to say that saving failed. The owner asked for a study of how many apps that breaks, "That might sway me to do per-app home from the start."

## Options considered

The 150 most used free apps were started twice with each kind of Home. 141 of them show a window and could be compared.

- **Refuse.** 5 of the 141 stop working: GIMP, Thunderbird ESR, Arduino IDE, Logseq and Faugus Launcher. Its good side: a document can never end up where the person does not look.
- **Refuse, but for a list of apps known to need a Home.** Nobody would know of an app on no list until it failed for somebody.
- **A Home of its own for every app.** None of the 141 stops.
- **Leave it in memory.** Three of the 141 forget their settings at every close, and documents are lost.

Nothing was pressed or typed in the apps, so these are the least that break.

## Why

- About one app in 28 would have looked broken, and people would blame the system for it.
- Apps that write to folders such as `~/.myapp` do so in their own place. The owner had asked for this in any case, so that they stay out of the person's real Home.

## What it costs, and what is accepted

- A document that an app saves by itself lies in that app's folder and not in Documents. Files shows it there, also after the app was removed.
- When an app is removed together with its data, those documents go too. The question before it has to say so.
- Leftovers and large downloads of an app stay on the disk until its data is removed. In the study it was under 2 MB for 140 of the apps together, and 415 MB for one.
- It needs a patch of ours to Flatpak, as the rest of our layout for app folders does.

## What it does not change

- No app sees more of the person's files than before.
- The system's Save dialog, and what it lets an app reach, stay as they are ([D521](D521-file-dialog-portal.md)).
- An app that may use the person's Downloads or Documents is told where they are, so a browser's downloads land in the real folder.

## Specifications

[Files and native dialogs](../specs/16-files-app.md#quick-look-and-native-file-dialogs).
