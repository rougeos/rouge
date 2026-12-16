---
id: D143
title: An app asks for its permissions once, in one dialog at first launch
status: decided
date: 2026-12-15
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
refines: [D24, D26]
specs:
  - specs/03-app-model.md
---

# D143: An app asks for its permissions once, in one dialog at first launch

The first time an app is launched, the system shows one dialog that says where the app comes from and lists every permission it asks for, each of which the user can block. After that the app causes no more permission dialogs.

**Status:** decided on 2026-12-15 by the owner. Nothing of it is built. How it is carried out on Flatpak is open ([Q141](../specs/open-questions.md)).

## Context

Apps on Rouge are Flatpaks ([D21](../specs/open-questions.md)). An app reaches its own folder and the user's `user` folder, and not other apps or settings (D24, D26). That leaves everything else an app may want: camera, microphone, location, network, devices, screen capture, files outside `user`, running in the background.

The two models in common use sit at opposite ends, and the owner wants neither:

- **macOS** asks at the moment of use, one dialog per permission. The user is interrupted again and again, often in the middle of something else.
- **Flatpak as shipped on Linux desktops** grants what the app's manifest declares at install, with no prompt. Of the apps on Flathub, a large share declare broad access ([specs/03-app-model.md](../specs/03-app-model.md) section 3), and the user is not asked about any of it.

## The decision, in the owner's words

> "I want to strike a balance between the macOS way of constant popups, and the default flapak linux way of everything goes.
>
> Instead, I want a single big popup on first launch that:
> 1. Indicates app source, and whether there's a potential source.
> 2. All the permissions it requests, with the ability to block individual ones (camera/mic/files/etc).
>
> This way we only interrupt the user once, present everything and don't show more dialogs down the road."

So:

1. **One dialog, at first launch.** Not at install, and not at the moment of use.
2. **It shows the app's source.** The second half of that sentence, "whether there's a potential source", is recorded as written. The orchestrator reads it as "whether there may be a problem with the source", for example an app that is not published by its own developer. That reading is not confirmed by the owner.
3. **It lists every permission the app asks for,** and each one can be blocked on its own. The owner's examples: camera, microphone, files.
4. **No more dialogs afterwards.** What the user allowed is allowed; what they blocked is refused without asking again.

## Options considered

The owner named the two models above and chose a third between them. No other option was put forward or compared.

## Why

The owner's reason, as given: to interrupt the user once, show everything at that moment, and not come back with more dialogs.

## What it costs, and what is accepted

These are the orchestrator's observations, not the owner's words.

- **The user decides before using the app.** At first launch they have not yet seen why the app wants the camera. Asking at the moment of use gives that context; this model gives it up in exchange for a single interruption. Android listed all permissions up front until version 6 and then moved to asking at the moment of use, partly because people accepted the list without reading it. The dialog's design has to answer that: short, plain, with sensible defaults, and blocking one item must be as easy as accepting everything.
- **A blocked permission has to fail quietly and well.** The app gets a refusal and no dialog. Some apps handle a refusal badly. The user needs one obvious place to change their mind later (Settings), since the app will not ask again.
- **"No more dialogs" needs one stated exception or a rule for it:** an update that asks for a permission the app did not have before. Not decided (Q141).
- **It is our work.** Flatpak has no such dialog. Its permissions are of two kinds, the ones a manifest declares and the ones a portal asks for at the moment of use; the dialog has to cover both and answer the second kind ahead of time (Q141).
- **Some permissions cannot yet be blocked one by one.** On current Flatpak, sound output and the microphone come through one socket, so "block the microphone" also blocks sound until Flatpak's planned microphone portal exists ([specs/03-app-model.md](../specs/03-app-model.md) section 3).

## Relation to other decisions

- Refines D24 and D26 (what an app reaches by default): those say what every app gets; this says how an app gets more, and how the user takes some of it away. The owner listed "files" among the things that can be blocked; whether that means the default access to the `user` folder can be switched off in this dialog is part of Q141.
- D124 and D127 (all of Flathub, through its own servers at first) are why the source line matters: most apps come from a catalog we do not curate.
- D23 (what agents reach) is separate. Whether an app started by an agent shows this dialog, and to whom, is open (Q29).

## Where the detail lives

- [specs/03-app-model.md](../specs/03-app-model.md) section 5.1.
- Open: [Q141](../specs/open-questions.md).
