---
id: T1594
title: Emoji picker: type the emoji as if from a keyboard, where an app takes no text
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-26
updated: 2026-12-26T08:29Z
parent: T876
---

## Goal

Some apps take no text from outside: some terminals and games, and GTK 4 apps, where offering it would break accents. The plan was to copy the emoji there, for the person to paste.

The owner, 2026-12-26, answering T876: "Why can't they receive text? Is the problem that we don't know where the cursor is? Could we paste it instead? Or even simulate the keyboard input or something?"

The desktop can do that itself: for one press it gives the app a keyboard layout that has the emoji on a key, sends that key, and gives the ordinary layout back. Nothing is asked of the app, and no program gets a way to type for another.

## Done when

- [ ] A trial: the compositor types an emoji as if from a keyboard that has it, into about 30 real programs (GTK 4, GTK 3, Qt 6, Firefox, Chromium, Electron, terminals, SDL games), and for each: does the right emoji land, also one made of several characters (a family, a skin tone, a flag)
- [ ] Ordinary typing right before and right after it is unchanged in each: letters, dead keys, Compose, a held key, a shortcut, another keyboard layout
- [ ] Which way is best for which app is written on the text-insert page: put in as text, typed, or copied; and T332's question is asked again if the answer changes it
