---
id: T2733
title: App icons: an app may bring one for dark mode
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-30
updated: 2026-12-30T06:01Z
---

## Goal

An app that has an icon made for dark mode can bring it along, and our desktop shows it while the computer is in dark mode.

Asked for by the Flatpak catalog's coordinator, who names it as the owner's wish. The lead coordinator is asked to confirm that and its place in the order.

The proposed form: beside its icon, a package has a second one with the same name and `-dark` at the end, in the same folders. Flatpak hands it out as it is today, and other desktops do not see it.

All icons are found in one place in the desktop's helper, so the rule is written once.

## Done when

- [ ] In dark mode the dock, the launcher, the switcher and every place that shows an app's icon use the app's dark one, and the ordinary one where there is none
- [ ] A change between light and dark changes the icons at once, with no restart
- [ ] A dark icon counts only from the same app's own files: another app whose name ends in -dark changes nobody's icon
- [ ] Tried with a real package of the Flatpak catalog, in light and in dark

## Log

- 2026-12-30T06:01Z The lead coordinator approved the form and the safety rule. It waits until the M1 laptop's list is done: desktop, browser, Terminal, Files, Software and dev environments. Packages may bring their dark icons from now on.
