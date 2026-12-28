---
id: T2363
title: Apps service: which apps follow the chosen shortcut key
status: done
owner: os-coordinator
area: os
created: 2026-12-28
updated: 2026-12-28T11:32Z
parent: T1796
---

## Goal

The desktop learns which apps follow the person's choice of shortcut key (Ctrl or Command, T1796), from the service that knows the installed apps.

The owner on 2026-12-28: "maybe we could make it a flatpak flag whether the app supports the system info on default key or not, and that decides if we virtualize or not."

The flag is in the app's package: section `[X-Rouge]`, key `follows-shortcut-key`, value `true`. Missing or anything else means that the app does not know the setting.

## Done when

- [ ] List says it for each installed app
- [ ] The words are with Kit and Apps before it is built

## Log

- 2026-12-28T10:26Z Words proposed to the OS coordinator, nothing built. List gives each app follows_shortcut_key, yes or no, or not-known when the package's description cannot be read.
  - Another open_mark in Watch already tells that another build is open, so no new mark is needed.
  - Found on Kit's branch for T1796: it reads the description itself today, treats not known apart from no, and also needs to know which apps are terminals, which List does not say.
- 2026-12-28T10:47Z Nothing is built until Kit has said whether the compositor's own reading stays; the OS coordinator asks.
- 2026-12-28T11:19Z Closed as not needed, by the coordinator: the compositor reads the package itself.
- 2026-12-28T11:32Z done

## Result

Not needed. The desktop reads it from each app's package itself, so the apps' service does not have to say it. Nothing was built.
