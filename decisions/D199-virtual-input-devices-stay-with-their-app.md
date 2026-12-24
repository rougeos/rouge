---
id: D199
title: An app allowed input devices may create virtual ones; they stay with the app that made them; no separate line in the first-launch dialog
status: decided
date: 2026-12-22
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
refines: [D197, D190]
specs:
  - specs/32-guarantees-base-system.md
---

# D199: An app allowed input devices may create virtual ones; they stay with the app that made them; no separate line in the first-launch dialog

An app that is allowed input devices may also create virtual ones (a virtual controller, as a game launcher's controller support does). What it creates reaches that app and the programs in its sandbox, and never the rest of the desktop. There is no separate permission line for it in the first-launch dialog.

**Status:** decided on 2026-12-22 by the owner, answering task T114 (the third of three questions; the first two are [D197](D197-out-of-memory-nothing-ended-without-an-answer.md)). The owner chose this and, in the same answer, doubted its cost and asked whether a simpler form exists. The answer given is below; how it is built is not settled, and nothing is built.

## The decision, in the owner's words

The question put was whether an app allowed input devices may also create virtual ones. The owner first asked back (2026-12-21):

> "I'm not sure that's really needed. Steam will be in a flatpak, so games will run inside the same sandbox and will have access to the virtual devices inside the sandbox without steam needing to create outside the sandbox, right?"

It was put again with three options: build it so that virtual devices stay with the app that made them, with no separate line; keep a separate line in the first-launch dialog; never allow virtual devices. The owner (2026-12-22) chose the first, and added:

> "That could work... but that seems like a lot of work. Why can't flatpaks create the device in a virtual overlay file system that only them see? Because it's going to be the same problem for programs needing to access HOME no?"

## Context

On Linux a virtual input device is not created inside a sandbox. A program opens one device file (`/dev/uinput`) and asks the kernel for a device; the kernel then creates a real input device for the whole machine and announces it to every program that watches for input devices, the desktop first. So a virtual keyboard made by one app types into every other app.

Flatpak has no narrow permission for this. At our version its input permission exposes `/dev/input` only, and its source says that raw and virtual input need access to all devices, which is what the common game launcher's package asks for today. Under the "block everything" default ([D184](D184-app-permissions-start-from-block-everything.md), [D190](D190-app-permissions-first-rulings.md)) an app gets neither.

## The owner's question: why not an overlay only the app sees

The orchestrator's answer, from how the kernel works; not an experiment.

- **A folder can be overlaid because it is data.** The kernel stores files by path, and a sandbox can be shown a different tree of paths. That is how an app's view of a person's folder is narrowed, and it is all that is needed there.
- **A device file is a door, not data.** `/dev/uinput` holds nothing; opening it reaches a kernel driver, and the device that driver creates lives in the kernel, outside any tree of paths. Showing the sandbox a different file tree changes which doors the app can see, not what happens behind the door.
- **Linux has no way to give a sandbox its own set of input devices.** It can give one its own files, process numbers and network; there is no equivalent for input devices.
- **Imitating the device entirely outside the kernel** (a stand-in file inside the sandbox, answered by a program of ours) would mean reimplementing the kernel's input-device interface for games to read. That is more work than the decision, and games would meet its differences.

So the device is always real and machine-wide in the kernel. What can be controlled is who is allowed to use it, which is what this decision does. It is the nearest thing to the overlay the owner pictured.

## Options considered

1. **Virtual devices stay with the app that made them; no separate line.** Chosen.
2. **A separate line in the first-launch dialog** ("may create virtual input devices"). The orchestrator's first lean. It asks a person something few can judge.
3. **Never allow virtual devices.** Controller remapping in the common game launcher would never work.

## Why

The owner's reasons are in the two answers: a game launcher and its games share one sandbox, so what it creates for them should need nothing special; and a person should not be asked about it. No further reason was given.

## What it means, and what is not settled

The orchestrator's reading. None of it is built or tried.

- **The part that protects everyone else is small.** Our compositor never takes as a keyboard or a pointer a device that an app created. A virtual device then reaches only programs that read input devices themselves, which is what a game does with a controller. This is a rule at the one place the compositor accepts devices.
- **Letting the app create the device** is a rule in the image and one more entry in the permission ceiling: an app allowed input devices may open `/dev/uinput`.
- **The larger part is the one already asked for.** Showing each app only its own virtual devices and the real devices approved for it, instead of every input device, belongs with the device approval dialog (Q175). Until it exists, an app allowed input devices could see another app's virtual controller. Keyboards and mice are not readable by apps either way.
- **A cost the first form has:** a game launcher can also turn a controller into key presses and pointer movement, for games that take only a keyboard and a mouse. Those reach a game through the compositor, so with the rule above they stop working. To have them, the compositor would have to deliver an app's virtual keyboard and pointer to that app's own windows and to no others. That needs the compositor to know which app made a device, and it is the part that is real work. Open: whether it is wanted, and when.
- **Raw access to controllers** (hidraw), which the same launcher uses for some controllers' extra features, is not decided by this record.

## What it costs

- Work in the compositor (the desktop coordinator's part) and in the image's rules and the permission ceiling (the base's part).
- Until it is built, controller remapping in a sandboxed game launcher does not work; plain controllers do.
- With the first form only, controller-to-keyboard mapping does not work (above).

## Links

- [specs/32-guarantees-base-system.md](../specs/32-guarantees-base-system.md), sections 5 and 7.
- [D197](D197-out-of-memory-nothing-ended-without-an-answer.md), [D190](D190-app-permissions-first-rulings.md), [D184](D184-app-permissions-start-from-block-everything.md).
- Q175 in [specs/open-questions.md](../specs/open-questions.md): approving a device before anything may use it.
