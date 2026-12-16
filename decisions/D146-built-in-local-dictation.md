---
id: D146
title: Dictation is built into the OS and runs on a local model
status: decided
date: 2026-12-15
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
refines: []
specs:
  - specs/00-vision.md
---

# D146: Dictation is built into the OS and runs on a local model

Rouge has dictation built in: the user speaks and text is entered, in any app, with the speech recognised by a model that runs on the machine itself.

**Status:** decided on 2026-12-15 by the owner, as part of the overall plan. The model is not chosen and nothing is designed or built ([Q145](../specs/open-questions.md)).

## The decision, in the owner's words

> "one thing to add to the overall plan is to have built in dictation with a local model as part of the OS. Probably the cohere model or Paracat."

So:

1. **Built in.** Dictation is part of the OS, not an app the user installs.
2. **Local.** The model runs on the user's machine.
3. **Candidates, not a choice.** The owner named two: "the cohere model" and "Paracat". The orchestrator reads these as Cohere's open speech-recognition model and Nvidia's Parakeet; neither reading has been confirmed by the owner, and neither model has been evaluated.

## Options considered

None compared yet. The owner named two candidate models with "probably".

## Why

The owner gave no reason with the statement. What "local" implies, as the orchestrator's reading and not the owner's words: speech never leaves the machine, dictation works offline, and it costs nothing per use.

## What it costs, and what is not known

These are the orchestrator's observations.

- **A model is large.** Current speech models are hundreds of megabytes to a few gigabytes. Shipping one inside the OS image would be paid by every machine and on updates; downloading it at first use means dictation does not work out of the box. The owner accepted the second on 2026-12-15: "Yes, download at first use is acceptable." So the model need not be in the image. Where the download is kept, and whether it is per user like apps (D34), is open.
- **It has to run well on every supported machine,** including ones with no dedicated graphics card and aarch64 machines, and without hurting battery life or sleep (the vision's power rule). Which hardware each candidate needs for real-time use is not measured.
- **Licences.** Each candidate's licence has to allow shipping it in a commercial-standard product (D139). Not checked.
- **Languages.** The candidates differ in which languages they cover. Not checked.
- **Text has to arrive in any app,** Flatpak apps included. On Wayland that is the input-method path the compositor already has to provide (text input protocols), so dictation is an input source of ours, beside the keyboard.
- **The microphone is the most sensitive permission** (D143). Dictation by the OS itself is outside an app's permissions, but the user must always be able to see when the microphone is listening.
- **Agents.** Whether dictation is also the way to talk to agents is not decided.

## Relation to other decisions

- D143: the microphone as a permission.
- D140: performance; a model that runs on the machine competes with everything else for it.
- D138: error reporting must never carry audio or dictated text.

## Where the detail lives

- [specs/00-vision.md](../specs/00-vision.md).
- Open: [Q145](../specs/open-questions.md).
