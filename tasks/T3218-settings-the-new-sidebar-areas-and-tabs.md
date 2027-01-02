---
id: T3218
title: Settings: the new sidebar, areas and tabs, with today's pages in them
status: in-progress
owner: apps-coordinator
area: apps
created: 2027-01-02
updated: 2027-01-02T09:54Z
parent: T3217
---

## Goal

The frame of the approved Settings (T372) with today's pages in it. No setting changes what it does.

Environments and Developer Mode stay in Account, where they are today: the design names no place for them.

## Done when

- [ ] The sidebar shows the approved areas that hold something that works, in the approved order and groups, with their icons
- [ ] Every page and setting of today is in its area, and every link from other apps opens the right one
- [ ] A window saved by today's Settings opens on the same page after the update
- [ ] An area of several parts has tabs, by the pointer, the keys and a screen reader
- [ ] Tested on both processors, and seen on an installed image

## Log

- 2027-01-02T09:16Z started
- 2027-01-02T09:16Z Started: reading the approved design and today's Settings before the map
- 2027-01-02T09:18Z The map, today's page or row -> new area and tab, written before building:
  - General: Open Apps Again When You Sign In -> Apps (the design names no place; nearest is Apps, which holds opening at sign-in). One part, no tabs.
  - Battery: charge status, time remaining -> Battery > Usage; maximum capacity, cycle count -> Battery > Health (tab only where a figure exists); sleep times -> Battery > Sleep. With no battery: one page named Power (status row and sleep).
  - Sound: output device, volume, mute -> Sound (one part).
  - Wi-Fi: switch, joined, nearby networks -> Network (one part: Wi-Fi).
  - Bluetooth: switch, paired devices -> Devices (one part: Bluetooth).
  - Keyboard: keyboards, switching, learned words -> Keyboard & Mouse (one part: Keyboard).
  - Account: account type, Developer Mode -> Account > You.
  - Password: its page -> Account > You, a row Password with Change, a step in with Back.
  - Environments: list and each environment -> Account > Environments (tab, only with Developer Mode); an environment is a step in.
  - App Permissions: microphone, confirm it's you -> Privacy (one part).
  - Default Apps and an app's own settings have no page today: apps.defaults stays refused, rouge-settings:apps?app= opens Privacy.
  - Screen, Appearance, Notifications, Agents, Storage, Maintenance, Language & Time, Accessibility: nothing works today, so not shown.
  - Saved window state: the area column keeps today's page names; a new tab column and sidebar width; version stays 1.
- 2027-01-02T09:31Z Pushed on kit/t3218-settings-frame (head 9b82c51a5d): the list of areas with tabs, the window's places, the sidebar, the tabs, the moved pages.
  - An area is added in one place: apps/settings/src/areas.ts (AREA_GROUPS), with what its page draws in settings.tsx.
  - Settings' node tests (176) and types pass locally. Window checks and pictures are next; others can build on it, not yet landable.
- 2027-01-02T09:39Z Pushed 0715947752: checks for the places moved, a check that no page lost an element, node tests and types pass on the Mac.
  - Hosted jobs with the types, the node tests and the window checks: arm64 gh-53279570777, x86_64 gh-53279587428 (running).
  - Pictures of every area (en, de, pseudo-long, light and dark, narrow) looked at beside the design; no fault seen.
- 2027-01-02T09:53Z Done on kit/t3218-settings-frame (head 21b195f9cd), ready for the coordinator's review.
  - Hosted window checks pass: arm64 gh-53280365979 (parts settings and settings-header), x86_64 gh-53280383767 (part settings; the header check needs our compositor, which no x86_64 build had).
  - Types and 178 node tests pass (arm64 gh-53279570777, x86_64 gh-53279587428; only the window checks changed since).
  - kit/t372-merge has nothing newer. Not checked: an installed image, a screen reader.
- 2027-01-02T09:54Z Read by the coordinator, with the pictures of Account, Battery, Apps and Privacy: right, and every setting of today is there. The first window run failed in the new check alone, which looked for rows by wrong names; repaired, and both processors pass.
  - Three small things before it is taken: it opens on Account when nothing is saved, the long window check is split in two instead of given more time, and the header's check is run on x86_64 too.
