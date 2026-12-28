---
id: D414
title: An app may use names that begin with its own id, and any other only from a list in the OS
status: decided
date: 2026-12-27
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
refines: [D190, D196]
specs:
  - specs/03-app-model.md
---

# D414: A second name for an app

An app may use a second name on the session bus at once when that name begins with the app's own id. Any other name is given only by a short list in the OS that ties it to one app.

**Status:** decided on 2026-12-27 by the owner, answering task T1138 (the first of four options). Not built yet.

## Context

Programs on Linux reach each other over a switchboard, the session bus. A running program tells it "I am the one called X", and messages for X go to that program. Only one program can hold a name at a time.

The name is written in the program's own code. The Flatpak id is the label that a packager gave it. The two need not match: LibreOffice is packaged as `org.libreoffice.LibreOffice`, and its code asks for `org.libreoffice.LibreOfficeIpc0`, by which a second start hands its document to the copy that is already open.

Our rules let an app use its own id, the names under it, and the player names its package declares (D408). LibreOffice was refused its second name, took that for a fault and ended without a word.

Of the 4,224 apps on Flathub, 95 ask for such a name: about half to stay a single copy, 23 for an icon in the menu bar, 12 because the app is several programs, a few for something else. We tried 22 on our image. Six did not open without their name; three more opened, but a link from another app failed; most of the others lost nothing.

## The options

1. A name that begins with the app's own id at once, any other from a list in the OS.
2. Only names from the list.
3. Names of the same maker's web domain at once.
4. Every name the app asks for, except a protected list.

## Why

The owner took the first option, as recommended, and gave no further reason. They had asked before why apps need such a name, what they get from it and how it can differ from the id. The reasons given with the recommendation were:

- LibreOffice starts, and so do new apps built like it, with no list to keep for them.
- The name is how other programs find an app. In a trial, another app took LibreOffice's name first and received what was meant for it. The fourth option would allow that.
- Many makers share a web domain, such as a code host's, so the third option gives strangers each other's names.

## What it means

- The list begins with 13 apps: LibreWolf, Zen, Zotero, five other relatives of Firefox, Virtual Machine Manager, BleachBit, and KDE's calendar, mail and news apps. Each line ties a name to one app.
- Three things stay refused in every case: being the computer's password store, taking a sound card for itself, and all of KDE's names at once.
- A name that is another app's id, or lies under one, is not given by the first half of the rule, however it begins. This limit is the coordinator's, so that an app with a short id cannot take a longer one's name.
- When an app closes for want of a name, the desktop is to say that it could not open.

## What it costs, and what is accepted

- An app that is not on the list and needs another name stays broken until an update of the OS.
- The names that apps on Flathub ask for are read again before each release.
- A small addition to a change that we already carry in Flatpak.

## Links

- [os/docs/flatpak-ceiling.md](../os/docs/flatpak-ceiling.md), the list of permissions and its rules.
- [D184](D184-app-permissions-start-from-block-everything.md), [D190](D190-app-permissions-first-rulings.md) and [D408](D408-player-names-an-app-declares.md).
- Task T1138.
