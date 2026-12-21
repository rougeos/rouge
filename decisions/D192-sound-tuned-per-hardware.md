---
id: D192
title: Sound is to be tuned for each hardware model, with signal processing that gets more out of its speakers
status: decided
date: 2026-12-21
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
refines: []
specs:
  - specs/00-vision.md
  - specs/28-hardware-profiles.md
---

# D192: Sound is to be tuned for each hardware model

A goal for later work: Rouge tunes sound for the hardware it runs on, model by model, and uses signal processing to get more out of a machine's built-in speakers than the plain output gives.

**Status:** decided on 2026-12-21 by the owner, as a goal for future work. Nothing is designed or built, and it is not among the base system's first bricks. Its open points are [Q178](../specs/open-questions.md).

## The decision, in the owner's words

> "One thing for future work: audio tuning perhardware. For the framework for example we might want to flex more DSP muscle and get more out of the spakers."

"The framework" is read by the coordinator as the Framework laptops, a hardware maker, and not as our app framework: the sentence is about speakers and hardware. If that reading is wrong, the goal as a whole still stands.

## Context

A laptop's built-in speakers are small, and what they can sound like depends on processing done before the signal reaches them: equalization fitted to that model's speakers and case, loudness and bass handling, and a limiter that protects them. Makers ship that processing with their own system. A general Linux system usually sends the plain signal, which is why the same laptop often sounds thinner and quieter under Linux.

Rouge already treats hardware by model: a hardware profile or variant carries what one machine family needs ([specs/28-hardware-profiles.md](../specs/28-hardware-profiles.md), D177). Sound tuning would be one more thing a profile carries.

## What is not decided

The owner gave the goal and one example. None of the following is decided; the first three are the coordinator's own notes.

- **Where the processing runs.** The image's sound server (PipeWire) can run a chain of filters on an output; whether that is the place, and how a profile selects its chain by model, is not designed.
- **Protecting the speakers.** Driving small speakers harder is how they are damaged. Processing that raises loudness or bass needs a limit that holds whatever an app plays, and a safe plain output when a model has no profile or its profile fails to load.
- **Where a tuning comes from.** A tuning is measured on the hardware, with a microphone and a method; a published one may be reusable where its licence allows. Which models first, who measures, and how a tuning is checked are open. For Apple Silicon the hardware project is the one that would bring it, since its speakers need such processing to be usable at all.
- **What the person sees:** whether it can be switched off, and whether headphones and external outputs are left alone.

## Why

The owner's own words are the reason given: to "get more out of the speakers". The coordinator adds nothing to it.

## What it costs

Work per hardware model, for as long as models are added, and a part of the sound path that can do harm if it is wrong.

## Links

- The vision: [specs/00-vision.md](../specs/00-vision.md). Hardware by model: [specs/28-hardware-profiles.md](../specs/28-hardware-profiles.md), [D177](D177-hardware-variants-in-our-tree.md).
- Open: tracker Q178.
