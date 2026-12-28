---
id: T2304
title: Packing an app: the reason for the microphone and the camera goes into the package
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-28
updated: 2026-12-28T05:57Z
---

## Goal

An app's package can say that the app records sound or films, with a reason in each language, in a section of ours beside Flatpak's (D450). The same package still runs on any other Linux.

The declaration of an app in our framework has a place for its permissions. It should carry the reason too, and our packing step should write the section, so that nobody writes it by hand.

The words are `microphone` and `camera`. `files`, `notifications` and `location` may stand there with a reason only.

## Done when

- [ ] An app declares a permission with its reason, and the reason is translated as the app's other texts are
- [ ] The packing step writes the section exactly as D450 says, with every language
- [ ] A package with the section installs and runs where nothing of ours is
- [ ] Apps and the base know the first version that writes it
