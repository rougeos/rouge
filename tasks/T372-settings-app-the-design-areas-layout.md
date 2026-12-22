---
id: T372
title: Settings app: the design (areas, layout, first screens)
status: in-progress
owner: settings design agent
area: kit
created: 2026-12-22
updated: 2026-12-22T00:04Z
---

## Goal

The owner, 2026-12-22:

"Let's also start work on a settings app. Just the design for now, but have an agent map the core areas that we'll need to have settings for, mock up the initial screens and general layout, maybe get astra to generate icons where needed, and so on."

Design only: a map of the areas, the general layout, and the first screens as a prototype in the canvas, settled with the owner in a design round. No settings are wired to the system here.

What already bears on it:

- Settings ships in the OS image, with an accounts section that populates the apps, and the backup service inside it (specs/17-first-party-apps.md, D100).
- The form controls and the standard settings panel an app fills in are a queued framework task (T279); this design says what that panel must be able to hold.
- What the system already has or has decided that needs a place: display scale and its two ways (D-records of T268, T292), the touchpad (T370) and scroll feel (T369), Command or Control shortcuts (T094), the appearance other toolkits read through the portal (T340), accounts and sign-in, updates, autocorrect's switches and learned words (D216), languages (D217), the principles on background apps and on camera and microphone indicators.

The app itself, when it is built, is the apps coordinator's; this task is the design.

## Done when

- [ ] A map of the areas: each area, what is in it, where the setting lives in the system today (or that it does not exist yet), and how macOS, GNOME, Windows and one tablet system group the same things; what we leave out on purpose
- [ ] The general layout as a whole-window prototype in the canvas, two or three candidates where the choice is real (navigation, search, how a pane is laid out), on fake data
- [ ] The first screens mocked up in the chosen layout: the ones a person meets first and the ones that are ours alone (accounts, backup, updates, display, trackpad and keyboard, appearance)
- [ ] Icons for the areas: a proposal of the set and its style, drawn where our icon set lacks them
- [ ] The owner has gone through it in a design round and said what is right; the map proposed to the coordinator as a spec
