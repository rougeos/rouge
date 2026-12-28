---
id: D263
title: Chinese and Korean are typed with fcitx5, in our look, and Control-Space switches
status: decided
date: 2026-12-28
decided_by: owner
supersedes: []
superseded_by: []
refined_by: [D469]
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

- Whether the condition holds in our own desktop. In a trial of 2026-12-28 everything that fcitx5 and its Korean and Chinese engines can show was either handed over as text for us to draw, or could be left out. If something it shows cannot be ours after all, the question goes back to the owner.
- Which Chinese word list we ship. Its maker states a license (LGPL) and names no source, and an older open list under a share-alike license is in it. It is settled before anything ships. (This record first repeated a claim that the list derives from a commercial product. On a second look the page cited for it does not say so, and nothing else was found for it.)
- Whether the key made for switching on Korean keyboards switches as well.

## Refinement, 2026-12-28: the Chinese word list and the Korean key

Later the same day the owner was asked two things, and took both suggestions: "Both as you picked".

- **The list of Chinese words** is the one that comes with fcitx5. In a trial its first offer was right for 38 of 40 sentences. Its maker does not say where all the words come from, and an older open list is in it whole, whose license asks that anything made from it is shared on the same terms. The other was the list from Android's older Chinese keyboard, with a plain license and 31 of the same 40; newer words are missing from it. The list stays a package of its own, so that it can be changed later.
- **The key that many Korean keyboards have** for switching between Korean and Latin letters switches too, beside Control-Space. It could also have been left to do nothing.

This answers the two points on the word list and the Korean key under "What stays open". The owner gave no reason.

## Where the detail lives

- [typing-chinese-and-korean.md](../kit/docs/proposals/typing-chinese-and-korean.md): the comparison, the way to the apps, privacy and the order of work
- [status-items.md](../kit/design/status-items.md), section 4.6: the menu bar's item
