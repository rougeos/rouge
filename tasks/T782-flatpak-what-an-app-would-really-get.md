---
id: T782
title: Flatpak: what an app would really get here, before it is installed (for the App Store)
status: in-progress
owner: coordinator
area: os
created: 2026-12-23
updated: 2026-12-23T13:23Z
---

## Goal

The App Store (T508) shows what an app asks for before it is installed. On our image an app gets less than it asks for: the ceiling (D184, D190) narrows it.

Example, Text Editor from Flathub: it asks for the whole disk (`filesystems=host`); here it gets the person's folder.

Our Flatpak already says what an installed app really gets (`flatpak info --show-permissions`). For an app that is not installed there is no answer, and the store must not work it out by itself: a second copy of the rules would drift from the real one.

Wanted: one answer from the base for an app that is not installed, from the same code that applies the ceiling at a start.

## Done when

- [ ] One command prints what an app from a source would get on this machine, without installing it, in the form `flatpak info --show-permissions` has
- [ ] It gives the same lines as `flatpak info --show-permissions` once that app is installed: checked on a list of real apps in the VM tests
- [ ] What was asked for and is not given can be read from it, for the store's page
- [ ] The apps coordinator is told, with an example

## Log

- 2026-12-23T12:02Z Coordinator: placed after T756 in the plan, since both change our patch of Flatpak. The App Store has started and the owner's choice gives it priority
- 2026-12-23T12:22Z Coordinator: its place is settled by T516's design. The Flatpak side (what an app not yet installed would get, and what is refused) is a change to our patch, built after T756's first part. The apps service hands it to the store as Look (T807)
- 2026-12-23T12:22Z started
- 2026-12-23T12:24Z Reading done; the form comes next, then the patch. Work branch base/app-look, on top of base/app-folders, not pushed.
- 2026-12-23T12:25Z The form is sent to the coordinator: one library call (local, over the metadata the library already has), and on top of it flatpak remote-info --show-permissions and --show-refused, the latter for flatpak info too. A patch of its own, 0006. Building it.
- 2026-12-23T12:26Z The form is approved, all ten points, with one addition: the call's own comment says that the answer for an app with no grant is what it gets before the person has answered anything.
- 2026-12-23T12:27Z The patch and its test (F13, a part of its own beside F9) are written, not yet compiled: the build waits for the Mac's shared build lock.
- 2026-12-23T12:38Z Waited 11 minutes for the build lock; the container image now goes through the short lock, as the coordinator says. Compiling Flatpak stays on the long one.
- 2026-12-23T12:51Z First compile: one name of mine was taken in Flatpak's own code. Renamed; compiling again on main's newer ceiling patch.
- 2026-12-23T13:23Z Built and tried in the aarch64 VM of the newest green image, with the patched Flatpak in the place of its own.
  - F13: for seven test apps not installed, the answer before is byte for byte the answer after, in four states: the TEST list, a strict ceiling, that with a grant, and the person's override. What is refused is what was asked less what is given.
  - Real apps, their metadata from Flathub: 19 of 19 the same before and after (11 more of the list have no aarch64 build).
  - Cost for four of them, five calls each: 165 to 230 ms, and 165 to 255 ms for --show-metadata alone, so nothing measurable is added.
  - Next: the whole Flatpak suite again, then the commit.
