---
id: D421
title: The computer remembers its own language, keyboard and time zone
status: decided
date: 2026-12-26
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
refines: [D30, D35]
specs:
  - specs/04-state-model.md
---

# D421: The computer remembers its own language, keyboard and time zone

The language, the keyboard and the time zone chosen when a computer is set up are kept by the computer itself, beside its name, its Wi-Fi networks and its Bluetooth devices. A person can have their own language and keyboard, and theirs win once that person is chosen on the sign-in screen. There is one time zone, the computer's.

**Status:** decided on 2026-12-26 by the owner, answering task T863 with the first of two options, as recommended. The computer's half is built (T863): the answers hold after a restart. The setup that asks them is not.

## Context

Everything on a Rouge computer belongs to a person, but for a short list that belongs to the computer (D30). Until now that list was its name, the saved Wi-Fi networks and the paired Bluetooth devices, and D35 called it the whole.

The first setup asks for a language, a keyboard and a time zone before anybody has an account. There was no place to keep the answers: the system's own settings are made anew at each start.

## The options

1. The computer remembers all three, and a person's own language and keyboard win. Chosen.
2. The computer holds them only until the first account takes them. The list stays as short as it was. With several accounts the sign-in screen is in English until someone is chosen, each person has a time zone of their own, and programs that run for nobody use UTC.

## Why

The owner took the recommended option and gave no further reason. The reasons given with it were:

- The sign-in screen speaks the right language and takes the right keys before anyone is chosen.
- A second account starts from them.
- A time zone says where the computer is, as on a Mac.

## What it costs, and what follows

- The computer's list grows by three items. None is a secret, and each is wiped by a factory reset with the rest.
- A person who works in another time zone than the computer's cannot have the system's clock follow them alone.
- Who may change the three later is not part of this answer. Renaming the computer is an administrator's (D112).

## Links

- [specs/04-state-model.md](../specs/04-state-model.md), section 3
- [D30](D030-shared-config.md), [D33](D033-hostname-in-shared-config.md), [D35](D035-share-wifi-bluetooth.md), [D110](D110-machine-area.md)
