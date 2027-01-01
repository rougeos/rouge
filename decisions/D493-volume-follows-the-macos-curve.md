---
id: D493
title: The volume follows macOS's curve on every output
status: decided
date: 2026-12-31
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
refines: []
specs: []
---

# D493: The volume follows macOS's curve on every output

A position of a volume slider gives the loudness that macOS gives at that position, on every output: the computer's own speakers, headphones, USB, HDMI and Bluetooth.

**Status:** decided on 2026-12-31 by the owner. Built with task T2922.

## Context

The owner plugged USB speakers into a laptop with Rouge: under about 25% they seemed muted. On a Mac the same speakers can be heard well below that.

Nothing was wrong with the speakers. Our sliders used the sound server's own scale, the cube of the position. At 25% that is 36 dB below full, and these speakers' own volume reaches only 45 dB down. macOS spreads its slider over what the output can do.

## Options

1. **Another curve only for outputs with a short range**, such as these speakers. It repairs the case that was found, and the coordinator had proposed it.
2. **macOS's curve on every output (chosen).** One rule for all, and a habit from a Mac holds on Rouge.

The owner chose the second.

## The curve

With *range* the decibels that the output's own volume reaches over, a position gives -range × (1 - √position) decibels. Up to a range of 30 dB it is a straight line in decibels instead. Position 0 is silent and 100% is the whole.

- The range is read from the sound card where it has one volume that says it. Otherwise it is 63.5 dB, what the built-in speakers of an Apple Silicon Mac report.
- A Bluetooth headset with a volume of its own keeps its own steps, as on a Mac.

What macOS does was read from its own answers for built-in speakers and one USB output, and from a sample that Apple published. Headphones, Bluetooth and HDMI were not measured on a Mac.

## What it costs

- After the update a level that was kept plays as loud as before, and its slider stands elsewhere. On the laptop's speakers 50% becomes 51%, and 25% becomes 19%. On these USB speakers 50% becomes 36%.
- The low end is louder than before at the same position. Nothing is louder than before at 100%.
- Tools of the sound server, such as `wpctl`, show another number than our sliders.
- A range wider than 63.5 dB is taken as 63.5. That is our choice and not macOS's: by its rule such an output would again be nearly silent at a quarter.

## Links

- [What a position means](../desktop/system/README.md), with the measurements. Task T2922.
