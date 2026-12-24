---
id: D87
title: "The camera and the microphone never run unseen: the desktop shows when an app uses them"
status: decided
date: 2026-12-17
decided_by: owner
supersedes: []
superseded_by: []
refined_by: [D173]
specs:
  - specs/15-desktop-guarantees.md
---

# D87: The camera and the microphone never run unseen: the desktop shows when an app uses them

Whenever an app is using the microphone or the camera, the desktop shows it, in the manner of macOS's indicators. No app can listen or watch without the user seeing it.

**Status:** decided on 2026-12-17 by the owner, as a guiding principle of the desktop's user experience. What the indicator looks like, and whether screen recording and location are covered the same way, are open (Q202). Refined the same day (below): it is a principle of the operating system, held by the OS coordinator.

## Context

The owner gave this as the third of the guiding principles stated that day, after "no app runs in the background unseen" (D85) and "the desktop always takes priority" (D86). On macOS a dot appears in the menu bar while any app uses the microphone or the camera, and the system names the app.

## Options considered

No alternatives were weighed: it was given as a requirement, with macOS's indicators as the model.

## Why this option

The owner, 2026-12-17: "We will also need camera/microphone indicators like on macOS. An app should never be able to silently listen without the user seeing it in some way."

## Costs and consequences accepted

These are the coordinator's reading of what the requirement asks for, to be designed (task T110):

- The desktop shows the indicator, not the app, and no app can cover or suppress it, including an app in full screen.
- Every way an app can reach the microphone or the camera has to pass through something the system sees. Apps run in containers and reach devices through the system's services (the app model, `specs/03-app-model.md`), which is what makes a guarantee possible; a path around those services would break it.

## Refinement, 2026-12-17: a principle of the operating system, with the OS coordinator

The coordinator of the desktop recorded this among the desktop's guarantees, with a task in the app framework's area. The owner, the same day, first of [D88](D088-in-use-messages-name-the-responsible-app.md) ("I meant this more as an OS principle than a kit principle") and then of the guiding principles together: "Actually yeah, all of these are meant more for the OS coordinator."

So the principle, its open question and its design belong to the OS coordinator (task T114), who decides where it sits in the OS specs. The desktop's coordinator keeps what is built in the compositor, the shell and the app framework (task T110), following that design.

## Open

Q202: what the indicator is and where it sits, that it names the app, and whether screen recording and location get the same treatment.

## Links

- [specs/15-desktop-guarantees.md](../specs/15-desktop-guarantees.md): the desktop's guarantees to the user.
- [D85](D085-no-app-runs-in-the-background-unseen.md): no app runs in the background unseen.
- Task T110.
