---
id: D263
title: Chinese and Korean are typed with fcitx5, in our look, and Control-Space switches
status: decided
date: 2026-12-28
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
refines: [D262]
specs:
  - specs/02-desktop-environment.md
---

# D263: Chinese and Korean are typed with fcitx5, in our look, and Control-Space switches

Rouge ships fcitx5, an existing open program, to type Korean and Simplified and Traditional Chinese, on the condition that everything it shows can be drawn in our own look. Control-Space switches between typing methods. The menu bar shows the current one while a person has more than one.

**Status:** decided by the owner on 2026-12-28, in task T1922. Nothing is built or tried yet. The condition looks possible from the program's source, and is the first thing to be tried.

## Context

Chinese and Korean are among the languages of the first release ([D262](D262-the-languages-of-the-first-release.md)). Neither can be typed with a keyboard layout alone: a program turns several keys into a syllable, or offers a list of words. The base system has no such program, and our compositor has none of the protocols between one and the apps.

## The options

**What does the typing**

1. **fcitx5 with its engines.** Recommended, and chosen. It stays a separate program under the LGPL. Shipping it means offering its source and our changes to it.
2. **A service of our own** around the same kind of libraries. All of its behavior would be ours; it would take much longer, and still use LGPL libraries.
3. **IBus,** the other known program. Its engines are under the GPL.

**Which Chinese can be typed**

1. **Simplified and Traditional.** Recommended, and chosen.
2. **Simplified first,** Traditional later.

**How a person switches**

1. **As on a Mac:** a tap on Caps Lock, and Control-Space. This was recommended.
2. **Control-Space only,** with Caps Lock left as it is. Chosen.

## The owner's answer

> Ok to use that existing program IF we can restyle its UI to match our DE. I've never heard of "tap on capslock", are you sure that's a thing? Let's do CTRL+Space and have an indicator in the menu bar when there's more than one input method.

The answer was "Yes, except the ones I name", and it names nothing about which Chinese. So the recommendation for that stands.

## Why

- **The program:** the recommendation rested on time and quality. It is the soonest way and types better than what we could write. The owner accepted it with the condition on its look.
- **Control-Space alone:** the owner had never heard of the other way. It exists: Apple's guide describes a setting, "Use the Caps Lock key to switch to and from" the last Latin input source. It is not taken.
- **The indicator:** the owner gave no reason. Without one a person cannot see what the next key will do.

## What it costs

- **A lot of code of others sees what a person types.** It gets no network access. It is not used in a field marked as a password, nor on the lock and sign-in screens. A password asked for in a terminal is not marked, and there it does see the keys.
- **Apps that use Control-Space lose it,** for a person who has added a second typing method. For everyone else nothing changes.
- **The list of words, the menu and the settings are ours to draw** and to keep working as the program changes.
- **Size:** about 120 MB with engines and tables, by one distribution's packages, before fonts.

## What stays open

- Whether the condition holds in practice. By its source, fcitx5 hands the words, their labels, the highlighted one, the unfinished text and the cursor's place to another program that draws them, and takes back the choice. If something it shows cannot be ours, the question goes back to the owner.
- Where the Chinese word list comes from. The maker of a competing one says it derives from a commercial product. It is settled before anything ships.
- Whether the key made for switching on Korean keyboards switches as well.

## Where the detail lives

- [typing-chinese-and-korean.md](../kit/docs/proposals/typing-chinese-and-korean.md): the comparison, the way to the apps, privacy and the order of work
- [status-items.md](../kit/design/status-items.md), section 4.6: the menu bar's item
