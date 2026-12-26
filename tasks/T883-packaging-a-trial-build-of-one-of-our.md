---
id: T883
title: Packaging: a trial build of one of our apps under another id
status: done
owner: t656-app-package
area: kit
created: 2026-12-23
updated: 2026-12-23T16:54Z
---

## Goal

`kit-react package` can make a Flatpak under an id that is not ours.

From the base's rule on ids (T527, accepted on 2026-12-23): on Rouge, an app under `com.rougeos` starts only from the image itself. So a packaged build that a developer makes of one of our apps, and installs in an account to try it, needs an id outside that namespace. `com.rougeos.Files.Devel` is still inside it.

`kit-react dev` is not a Flatpak and does not change.

## Done when

- [x] `kit-react package` takes another id for a trial build, and the app's own names (its bus name, its entry, its folders) follow it
- [x] The packaging guide says when it is needed

## Log

- 2026-12-23T15:30Z started
- 2026-12-23T15:33Z checked: `kit-react package` takes another id for a trial build, and the app's own names (its bus name, its entry, its folders) follow it
- 2026-12-23T15:33Z checked: The packaging guide says when it is needed
- 2026-12-23T15:33Z Built on kit/t883-trial-id at 3bf96ca80: kit-react package takes --id ID for a trial build.
  - The Flatpak's name, the bus name, the window's id, the entry, the icon and the app's folders follow it. The app's own package.json is not changed, and without --id nothing changes.
  - An id under com.rougeos is refused, and so is --id with nothing after it.
  - Seen on the Mac: all 55 tests of the package pass, two of them new; the types are clean; the command was run on Files.
  - Not seen: a trial build installed and started under Flatpak. That needs the base system's package step.
  - The app's displayed name stays the same, so a trial and the real app look alike in a list.
- 2026-12-23T15:35Z A trial build's name now has "(Trial)" after it, asked for by the coordinator: 649ad75fa on kit/t883-trial-id.
  - It shows in the desktop entry, the store's text and the window's own name, and only with --id.
  - All 55 tests pass on the Mac, and the command was run on Files.
  - Files spells out its own data folder; the coordinator tells the apps' side.
- 2026-12-23T16:54Z done

## Result

On main with 829a6291c. Read by the coordinator: kit run 51380399829 (arm64 and macOS), desktop run 51382890128; the landed tree is the tested one.
