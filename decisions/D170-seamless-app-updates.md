---
id: D170
title: Apps that restore their exact state can be updated in the background, behind a picture of their window
status: decided
date: 2026-12-18
decided_by: owner
supersedes: []
superseded_by: []
refined_by: [D501]
refines: []
specs:
  - specs/00-vision.md
---

# D170: Apps that restore their exact state can be updated in the background, behind a picture of their window

An app can declare that it restores its exact state when it is restarted. The OS may then update such an app in the background when it has not been touched for a while: it shows a picture of the window in its place, updates the app, and starts it again in the same position. Such an app can also tell the OS that something is going on that must not be stopped.

**Status:** decided on 2026-12-18 by the owner, as an idea for the long-term vision. Not designed or built ([Q165](../specs/open-questions.md)).

## The decision, in the owner's words

> "Idea to add to the long term vision: apps should be able to mark if they support restoring their exact state on restart. If an app is marked as such, the OS can decide to update it in the background when not touched for a while by showing a screenshot of the window in its place, updating the app, and restarting it in the same position. Such apps will be also able to signal to the OS whether they have something happening that shouldn't be stopped. This will allow, for supported apps, a very seamless updating experience."

## Why

The owner's reason, as given: a very seamless updating experience, for the apps that support it.

## Options considered

None were compared; the owner stated the idea.

## What it costs, and what is not known

The orchestrator's observations, none decided.

- **Three parts, in three places.** The declaration and the "do not stop me now" signal are part of what an app says about itself, and of the app framework ([13-app-framework.md](../specs/13-app-framework.md)), which should make exact restoration easy to get right for apps written with it. The swap is the compositor's: it holds the picture of each window, keeps the window's place, and puts the live window back. The update of the files is the app model's ([03-app-model.md](../specs/03-app-model.md)): apps are Flatpaks installed per user, and Flatpak already installs an update beside a running app, which keeps the old version until it is restarted.
- **"Exact state" is a promise the OS cannot check by itself.** An app that declares it and then comes back with an empty document, a lost scroll position or a signed-out session turns a seamless update into lost work. The design has to say what is promised (open documents and unsaved edits, selection, scroll and cursor positions, undo history, windows and their places), how it is tested, and what happens to an app that breaks the promise.
- **The picture must not lie for long.** While the picture stands in, the window does not respond. If the user comes back during the swap, the design has to say what they see and how long they wait; the picture should be marked or the wait kept under a time that goes unnoticed. A password field or other sensitive content in the picture is the same concern as in screenshots ([D161](D161-screenshot-and-screen-capture.md)).
- **What "not touched for a while" means** is open: no input to the app, the app not in front, the screen locked, the machine idle.
- **The busy signal has precedents to learn from:** an app holding off sleep or sign-out while it exports, records, plays or transfers. The same signal could serve all of them; an app that never lets go of it would never be updated, so it needs a limit or a visible state.
- **Things an app cannot restore by itself:** connections to other programs and devices, a call in progress, a running terminal session, the content of the clipboard it owns. These decide which kinds of app can honestly make the declaration.
- **The same mechanism could serve more than updates:** restoring every window after an OS update and restart, or freeing the memory of an app that has not been used for a long time. Not asked by the owner when this was recorded. Since 2026-12-21 the first of the two is a goal: the owner, as relayed by the apps coordinator, asked that apps and their windows be restored on restart, "like macOS does". It is recorded in D501 with the app's side of this decision (an app keeps its working state in its database as it changes), and its open points are Q165 (g).
- **Apps not written with our framework** (the Flatpak catalogue) would need a way to make the declaration and the signal too, in their metadata and through a portal.

## Links

- The vision: [specs/00-vision.md](../specs/00-vision.md).
- Open design: tracker Q165; board task T112.
- Refined by [D501](D501-restoring-work-in-apps.md) (restoring work in apps: the app's side, and apps and windows after a restart), the apps coordinator's record.
