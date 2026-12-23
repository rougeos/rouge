---
id: T516
title: The store as a Flatpak: can one signed app be given the right to install, safely (D191's second trial)
status: queued
owner: coordinator
area: os
created: 2026-12-22
updated: 2026-12-22T14:03Z
---

## Goal

D191 leaves one trial: can the app store ship as one signed Flatpak that is given more than any other app (the right to install into the account's Flatpak installation), safely?

The owner leaned to a Flatpak 'if it's easy to give a given flatpak (signed) more permissions'. The mechanism would be the permission ceiling's list in the image (D184, D190): one more line for one app id.

To try, on the image in a VM, with a stand-in app: what the store needs to reach to install, update and remove an app for the account; whether that can be given to one app id without giving it the person's whole folder; what an app that takes the store's name or its files could do; and what remains if the account removes the store's update (the image's copy, by D403).

It waits until the apps coordinator starts the store.

## Done when

- [ ] What the store must reach, shown with a stand-in that installs, updates and removes an app
- [ ] The narrowest grant that allows it, as a line of the ceiling, with a test that another app id does not get it
- [ ] What an impostor could do, tried
- [ ] The answer put to the owner and to the apps coordinator; Q212 updated
