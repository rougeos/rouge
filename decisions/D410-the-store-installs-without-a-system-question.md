---
id: D410
title: The App Store installs an app without a question from the system, which checks that the request comes from our signed store
status: decided
date: 2026-12-23
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
refines: [D191]
specs:
  - specs/03-app-model.md
---

# D410: How the App Store installs and updates apps

A person presses Install in the App Store and the app is installed. The system shows no question of its own. What it does instead is check that the request really comes from our store, signed by us. Apps update by themselves, the store included, unless the person turns that off. A new version is downloaded and put in place beside the old one, and the app has it the next time it starts. Adding another source of apps, and opening a downloaded app file, come later.

**Status:** decided on 2026-12-23 by the owner, answering task T516 point by point. The part of the service that only reads is being built; the rest is not.

## Context

The App Store is an ordinary sandboxed app. It cannot install anything itself. It asks a small service of the system, which runs for each signed-in person and checks where every piece of an app comes from.

So the question was what happens when the store itself is at fault: broken by a bad update, or fooled by a page it shows. It can then only ask the service, but it can ask for an install nobody wanted.

## The options

For the question at each install:

1. The desktop draws a small sheet with the app's name, maker and size, and one button. The store cannot draw or press it. This was the recommendation.
2. No sheet: the store's own Install button is enough.
3. Point by point, which the owner chose.

For updates: by themselves in the background (recommended), or only when asked. For other sources and downloaded app files: not in the first release (recommended), or from the start.

## The owner's answer

> a. System doesn't confirm, but we need some validation that the instructions are coming from our signed store.
>
> b. Yes. There will be settings for that, but default will be yes. Even downloading updates and staging them so that on next app restart it's the new version.
>
> c. Not yet. We'll work on that later.

No further reason was given for the first point.

## What follows

- **The check of who asks is no longer optional.** The draft left open whether the service could do without reading the store's signature. It cannot. The service accepts the store's request only when the calling program is in the sandbox of the store's id, and the store's code and its runtime are the image's own or come from our source in a version signed with our key.
- **An update needs no restart of the app.** The new version stands beside the one that runs, and the next start uses it. The service says for which apps that is so.
- **An update that asks for more permissions** does not get them by itself: what an app may have is held by the image's list (D184), and what is new is asked at its next start (D143).

## What it costs

- A fault in the store can put apps on a person's account that they did not ask for. What limits it: only the sources the image names, every piece checked against its source's signature, no permission before the app is first started, a line in the journal for each request, and removal as for any app.
- The check tells the store from other sandboxed apps. It cannot tell it from the person's own programs outside a sandbox, which can already install apps with the command line. So the store is never given anything that the person is refused.

## Settled by the coordinator, within this answer

- The store cannot erase an app's data. A request from the store to remove an app always keeps its data; erasing it is asked in Files or Settings. A question before an install can be left out because an install can be undone. Erased data is gone, or has to be looked for in an older snapshot, if there is one.

## Links

- The app model: [specs/03-app-model.md](../specs/03-app-model.md), section 4.7.
- [D191](D191-core-apps-start-in-the-image-as-flatpaks.md): the core apps in the image. [D406](D406-app-source-native-format-keys-in-the-image.md): our source and its keys.
- [D170](D170-seamless-app-updates.md): updating a running app behind a picture of its window. In the same answer the owner confirmed it for the apps that support it: "we'll build a system that can snapshot their visual state, restart the app in the background, and therefore achieve a frame perfect app update."
