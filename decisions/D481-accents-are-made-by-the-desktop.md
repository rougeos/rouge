---
id: D481
title: The desktop makes the accents in every app, and a held letter offers its accents
status: decided
date: 2026-12-30
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
refines: [D469]
specs:
  - desktop/compositor/README.md
---

# D481: Accents are made by the desktop

The desktop offers to put text into the fields of every app that can take it, and makes the accents there. Until now it did so only for a person who had added a typing method for Chinese or Korean (D469).

An accent can be typed in two ways, both on at once. The accent key and then the letter gives it, on keyboard layouts that have such keys. Holding a letter opens a small menu of its accents beside the text, each with a number, as on a Mac.

**Status:** decided on 2026-12-30 by the owner, answering task T332. It is being tried with real apps (T2693). It is turned on for everybody only once ordinary and very fast typing are shown to stay right.

## Context

The question began with the emoji picker: how does an emoji get into another maker's app? There is a public protocol made for it, `text-input-v3`. But as soon as a desktop offers it, apps built with GTK 4 stop making accents themselves and leave them to the desktop. So the protocol had been kept back for most people.

The owner: "we will want to handle accents regardless no? That sounds like more of an OS concern than an app concern, so it's maybe a good thing that GTK4 give it up in that case. Could we offer the user two options then, the Gnome approach of accent + key, and the mac approach of key long press with floating menu (+ number key press)?"

## What was decided

1. **Every app that can take text from the desktop is offered it,** for everybody.
2. **The emoji picker uses the same way.** It types the emoji as if it were a key only in programs that cannot take text.
3. **On a new computer a held letter opens the accent menu.** A setting turns it back to repeating the letter.
4. **A held key repeats as before** in terminals, games and password fields. So do arrows, Backspace and the other keys that are no letters, everywhere.

## The options for a held letter

- **The accent menu, as on a Mac** (chosen, as the coordinator recommended).
- Repeating the letter, as on GNOME, with the menu as a setting.

## What it costs

- An app that takes text from the desktop tells it where the cursor is and what kind of field it is, and some send the words around the cursor. The desktop drops those words as they arrive.
- The desktop has to keep accents and ordinary letters in order, also when an app is slow.
- A person who likes a held letter to repeat, for instance in an editor whose commands are letters, turns the menu off.

## Open

- Which apps need an exception, and which letters offer which accents in each language (T2693).
- The look of the menu and of the setting (T2699).
