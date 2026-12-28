---
id: D92
title: The starting set of first-party apps, built on adapters and accounts shared through Settings
status: decided
date: 2026-12-17
decided_by: owner
supersedes: []
superseded_by: []
refined_by: [D500, D502, D511, D537, D544, D555]
specs:
  - specs/17-first-party-apps.md
---

# D92: The starting set of first-party apps, built on adapters and accounts shared through Settings

The operating system starts with a set of apps of our own: Files, Settings, a web browser, Mail and Calendar, Messages, Photos, Notes, a video player and a passwords manager. The apps that hold a user's data from outside services reach those services through adapters, several of them keep more than one library, and accounts added once in Settings populate several apps. Some of the apps are also released for other platforms.

**Status:** decided on 2026-12-17 by the owner, as the list the apps coordinator will start from once the app framework is further along. Several parts are stated by the owner as not decided; they are listed under "Open".

## Context

The apps are built with our own app framework (`specs/13-app-framework.md`) by an apps coordinator that the owner will start later. Until then the list is kept so that the framework is built toward what these apps need. Earlier decisions already named some of them: a browser built on the framework's Chromium web view (D69), our own password manager and autofill (D148), services for apps to sync their data and a self-hosted server (D149, D150), Quick Look and Preview (D168), backup as simple as Time Machine (D100), and the requirements for the Files app (D90, D91).

## Options considered

None were weighed in the conversation: the owner gave the list. For music the owner named two options and has not chosen (below).

## Why this option

The owner, 2026-12-17: "To add to the list of starting apps we'll want (for when I start the apps coordinator, once the UI framework is a little more fleshed out):"

> - Files. File explorer. Quick look. Preview, etc.
> - Settings.
> - Web browser. Based on the Chromium webview. With a choice of Arc style layout of Chrome style layout.
> - Mail/Calendar. With an adapter model so that we can then support many providers, including IMAP/JMAP, iCloud, Gmail, etc.
> - Messages. With an adapter model so that we can have multiple backends (WhatsApp, iMessage, etc).
> - Photos. Support for multiple libraries. Each library can have a different adapter for sync. Non destructive edits.
> - Notes. Same: ability to have multiple libraries with different adapters. Ideally we re-use a single arch for a lot of these apps.
> - Video player for local files. Inspired by INAA.
> - Simple passwords manager. With agent transparent access.

"For music, I haven't decided yet between one app with adapters vs. ports of Spotify and Apple music based on our UI framework. We'll see."

"Some of these we'll release for other platforms too. Including the browser and Mail/Calendar clients."

"Most of these apps get configured from the centralized settings (haven't 100% decided on this). An accounts section makes it possible to add accounts that populate multiple apps (Apple ID will be one, Google will be another). We will offer our own services for email/calendar/files/notes sync, with a self-hosted server option."

And, the same day: "(This list is in addition to others I've mentioned before, like the backup service integrated in settings, with simple TimeMachine simplicity)"

## Costs and consequences accepted

Not weighed yet. What the list already asks for, as the coordinator reads it:

- The app framework has to carry all of these, on this OS and, for the apps released elsewhere, on macOS and Windows (it already targets them, D69).
- An adapter for a closed service (iCloud, Gmail, WhatsApp, iMessage, Apple ID, Google) depends on what that service allows; which are possible, and how, is not examined here.
- One shared architecture for the apps with libraries and adapters has to be designed before the second such app is begun, or each will grow its own.

## Refinement, 2026-12-18: an app store

The owner added one app to the list: "Other app to add to the list: app store." Nothing more was said about it. What is already decided around it: apps are Flatpaks (D21) and the catalog includes all of Flathub (D124); the app model, its permissions and its updates are in `specs/03-app-model.md`. The store is the first-party app through which a user finds, installs, updates and removes apps.

## Refinement on 2026-12-21

[D500](D500-account-providers-and-protocol-adapters.md) places reusable mail protocols behind an interface selected by account. Apple and Google have separate account packages.

## Addition on 2026-12-22

[D502](D502-terminal-and-development-images.md) adds Terminal to the list. Only development images may provide a system terminal. The product's Terminal is planned with development sandboxes.

## Onboarding added on 2026-12-22

The owner added Onboarding as a first-party app (T461).

> Other app we'll need: onboarding flow.

[D501](D501-restoring-work-in-apps.md) already covers resuming from saved answers. The example in [spec 10](../specs/10-reactive-data.md#onboarding-without-a-step-counter) illustrates that behavior. The actual questions and the point at which Onboarding runs remain open (Q502).

## Task manager added on 2026-12-22

The owner added a task manager to the list (T464).

> To add too: task manager type app.

Task Manager is a working title. The owner left the feature set open (Q503).

## Open

- Q207: music: one app with adapters, or ports of Spotify and Apple Music built on our framework. The owner: "I haven't decided yet".
- Q208: whether most apps are configured from the centralized Settings ("haven't 100% decided on this"), and the design of the accounts section.
- Q209: the single architecture shared by Mail/Calendar, Messages, Photos and Notes (libraries, adapters, sync), and how it relates to the reactive data model (`specs/10-reactive-data.md`).
- Q210: what "agent transparent access" means for the passwords manager, and what guards it.
- To confirm with the owner: the video player named as the inspiration, written "INAA" (the coordinator takes it to be IINA, the macOS video player, and has not confirmed it); and which other apps are released for other platforms besides the browser and Mail/Calendar.

## Productivity suite added on 26 December 2026

[D537](D537-productivity-suite.md) adds word processing, spreadsheets and presentations to the list on 26 December 2026. File formats remain open in Q536.

[D544](D544-standalone-apps.md) names the browser Cosmos and identifies the first two standalone downloads.

## Links

- [specs/17-first-party-apps.md](../specs/17-first-party-apps.md): the list, with what is decided for each app.
- [D69](D069-a-chromium-web-view-in-the-framework-and-a-browser-built-on-it.md) (the browser), [D148](D148-autofill-and-password-manager.md), [D149](D149-cloud-sync-for-apps.md), [D150](D150-self-hosted-server.md), [D90](D090-the-files-app-has-no-hidden-files.md), [D91](D091-opening-a-folder-is-instant.md).
- Task T118.
