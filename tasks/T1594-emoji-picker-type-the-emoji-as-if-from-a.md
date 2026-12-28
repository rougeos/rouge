---
id: T1594
title: Emoji picker: type the emoji as if from a keyboard, where an app takes no text
status: in-progress
owner: t1594-typed-emoji
area: kit
created: 2026-12-26
updated: 2026-12-28T02:39Z
blocked: The trial is finished and written down. What is left depends on the owner's answer to how the emoji picker puts text into other makers' apps (T332).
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

## Log

- 2026-12-26T08:46Z started
- 2026-12-26T08:46Z assigned: t1594-typed-emoji
- 2026-12-26T08:47Z Plan sent to the coordinator: a test-only control word that sends a temporary keymap and keys to the focused app only, two kinds of keymap, about 30 programs, each with a control run. Waiting for its answer before writing code.
- 2026-12-26T08:59Z The owner's answer on T332 (2026-12-26, 08:50Z) makes this the main route: a copy to paste in some apps is not acceptable. So the page's first question is whether typing the emoji can be the one way for every app, with text input offered to none. What it cannot tell is said there too: that no field is active, or that a field is a password.
- 2026-12-26T09:12Z Small trial passed: one emoji arrives in GTK 4, Qt 6 and the foot terminal with both kinds of keymap, 24 of 24, with ordinary typing as in the control and nothing offered to the app. The full trial is running as four hosted jobs.
- 2026-12-26T09:27Z Full trial, first pass:
  - Arrives in GTK 4, GTK 3, Qt 6, Firefox, foot, alacritty, kitty, konsole, xfce4-terminal and SDL 2 and 3 probes, all emoji kinds, typing around it unchanged except a dead key or Compose sequence left open.
  - Chromium and Electron drop it on the key codes tried; a sweep over every code is running.
  - Faults planted in the trial's rig were each seen to fail: modifiers not sent back, keymap sent to another program, key serial remembered.
- 2026-12-26T10:23Z Trial finished. The page's section 13 has the table and the recommendation (branch kit/t1594-typed-emoji).
  - Typing carries every emoji into all apps tried but Chromium and Electron, GTK 4 included, with nothing offered to them.
  - Chromium and Electron cut the character to 16 bits, so they need text input offered to them alone; it was tried there and takes every emoji.
  - A dead key or Compose begun just before loses the emoji or the accent.
  - Paste works but replaces the clipboard.
- 2026-12-28T02:39Z blocked: The trial is finished and written down. What is left depends on the owner's answer to how the emoji picker puts text into other makers' apps (T332).
