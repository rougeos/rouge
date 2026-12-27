---
id: T1922
title: Desktop: typing Chinese and Korean out of the box
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-27
updated: 2026-12-27T02:42Z
parent: T193
---

## Goal

A person types Chinese and Korean on a new computer without installing anything.

The owner, 2026-12-27, in the chat, on the languages of the first release: "I'd like to have Chinese and Korean out of the box too."

These languages are typed by composing: several keys make a syllable, or a list of words to choose from. That takes an engine for each language, our compositor between the engine and the apps, and a place in the menu bar and in Settings to switch.

- The way to the apps is the text-input protocol (T332). The same protocol is what the emoji question in T332 is about, with its effect on accents in GTK 4 apps, so the owner's answer there and this belong together.
- The engine is code of others with a license of its own: what ships is the owner's choice.
- An engine sees everything a person types: it runs apart, without the network, and both outside readers read our side.
- The base system's part (the packages, the fonts in the image, a person's own language) is agreed with its coordinator.

## Done when

- [ ] A page compares the engines that could ship for Chinese and for Korean: what each types well, its license, its size, what it needs from the system, and where a word list comes from
- [ ] The owner has chosen the engines and how a person switches between typing methods
- [ ] Chinese and Korean are typed in our own apps, in the launcher and in GTK, Qt, Chromium and Electron apps, with the list of candidates beside the text
- [ ] What is typed stays on the computer and is in no log line, and no typing method runs in a password field
