---
id: D438
title: A small rule of ours, loaded by the unchanged kernel, keeps downloaded programs from running
status: decided
date: 2026-12-27
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
refines: [D413, D122]
specs:
  - specs/open-questions.md
  - specs/os-plan.md
---

# D438: How a downloaded program is kept from running

A program that is not the system's is kept from running outside a sandbox by a small rule that we wrote and that the kernel loads at each start. Outside a sandbox only files of the system's own image, and of its `/etc`, run or are loaded as program code. The rule's one source file is under both the MIT license and the GPL.

**Status:** decided on 2026-12-27 by the owner, answering task T276. **Nothing is refused yet.** The first version only writes down what it would have stopped, and refusing begins only after the owner has been asked again.

## The question

[D413](D413-nothing-runs-outside-the-sandbox-but-our-own.md) says that no program runs outside a sandbox except the system's own. It left open how. A copied program starts today from every folder a person can write in.

The owner asked for other ways first, on 2026-12-26: "Why do we need to patch the kernel to achieve this? Couldn't we just prevent any run permissions at the FS level in user folders or something? Or prevent our users from having permission to mark something as executable? Let's explore other avenues before we decide to patch the kernel."

None of the ways patches the kernel. Linux loads such a rule as it loads the rules of a firewall.

## Options considered

All were tried on a machine with our image.

| Way | Does it stop a downloaded program? | What it does to apps and dev environments |
| --- | --- | --- |
| **The rule we wrote** (chosen) | Yes | They work as before: the rule leaves sandboxes alone |
| Folders that nothing can be started from | Yes | It holds inside sandboxes too, so an app can no longer start a program that it fetched itself. Steam works that way, and we expect the same of other game launchers and some editor add-ons (not tried). Installing apps would need a privileged service |
| Nobody may mark a file as a program | No | Breaks installing apps and building software |
| The kernel's own fence around the session (Landlock) | No | Sandboxes and environments do not start inside it |

A third choice was to try Steam and others with such folders first, and to ask again.

## Why this one

It stops the same ways as the folders do, and it costs apps nothing. The owner chose the recommended option and gave no further reason.

## What it costs

- **About 220 lines of ours run inside the kernel.** A new kernel could change what they rely on. Two tests of the image check that.
- **A file under a second license.** Linux takes such a rule only if it is also under the GPL. The repository is MIT ([D122](D122-mit-license.md)); this one file is offered under either, and says so. It holds no code from anyone else.
- **It is not a wall.** It does not stop a script given to one of the system's own interpreters, nor a sandbox that somebody builds by hand at a terminal. It keeps a person from running a downloaded program by opening it.

## What is open

- When it starts to refuse. That waits for readings on real computers, graphics drivers among them, and for the owner's word.
- What a person sees when a downloaded file does not start, and what the development image does.

## Links

- [Q170](../specs/open-questions.md), task T276.
