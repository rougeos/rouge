---
id: D88
title: A message that something is in use names the app that holds it
status: decided
date: 2026-12-17
decided_by: owner
supersedes: []
superseded_by: []
refined_by: [D173]
specs:
  - specs/00-vision.md
  - specs/15-desktop-guarantees.md
---

# D88: A message that something is in use names the app that holds it

The system never tells the user that a port, a file or another resource is in use without also naming the app responsible, wherever the message appears. A message that says only that something is busy is not shown.

**Status:** decided on 2026-12-17 by the owner, and refined the same day (below): it is a principle of the whole operating system, not of the desktop or the app framework alone. The cases, how the holder is found and what the message offers are open (Q203).

## Context

The owner gave this as the fourth of the guiding principles stated that day, after D85 (no app runs in the background unseen), D86 (the desktop always takes priority) and D87 (the camera and the microphone never run unseen). Other systems routinely report that a file cannot be deleted because it is open in another program, or that a network port is already taken, without saying which program, and leave the user to find out.

## Options considered

No alternatives were weighed: it was given as a rule.

## Why this option

The owner, 2026-12-17: "We should never present dialogs like X port is already in use or Y file is in use and cant be deleted without also naming the responsible app. These messages are useless to users and frustrating."

## Costs and consequences accepted

These are the coordinator's reading of what the rule asks for, to be designed (task T111):

- The system has to be able to answer "who holds this?" for a file, a port and a device, and to turn the answer into an app the user knows, not a process number. Apps run in containers (the app model, `specs/03-app-model.md`), so a process belongs to an app; finding the holder is the base system's part.
- The framework needs a way for an app to ask the same question, so that an app's own error message can name the holder too. The desktop cannot rewrite what a program built with another toolkit chooses to say.
- There are cases with no app to name (the system itself holds the thing, or the holder cannot be found): what is said then has to be decided, and it must still be more useful than "in use".

## Refinement, 2026-12-17: a principle of the operating system

The coordinator of the desktop first recorded this among the desktop's guarantees, with a task in the app framework's area. The owner, the same day: "For D88, I meant this more as an OS principle than a kit principle."

So the rule binds everything the system says, whichever part says it, and the work of answering "who holds this?" belongs to the base system. It is handed to the OS coordinator (task T113), who decides where the principle sits in the OS specs. The app framework keeps only its own part (task T111): a way for an app to ask, and a standard error dialog that says the answer. The list under "Costs and consequences accepted" above was written with the desktop in mind and is to be read as one case of the wider rule.

## Open

Q203: the cases covered, how the holder is found, what the message offers besides the name (show the app, quit it, try again), and what is said when there is no app to name.

## Links

- [specs/00-vision.md](../specs/00-vision.md): the principle, as one of the owner's refinements of the vision for the whole OS.
- [specs/15-desktop-guarantees.md](../specs/15-desktop-guarantees.md): the desktop's guarantees to the user.
- [D85](D085-no-app-runs-in-the-background-unseen.md): no app runs in the background unseen.
- Tasks T113 (the principle and the system's part, with the OS coordinator) and T111 (the app framework's part).
