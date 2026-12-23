---
id: T757
title: App storage — Expose the platform directories to Kit apps
status: done
owner: t656-app-package
area: kit
created: 2026-12-23
updated: 2026-12-23T12:47Z
parent: T682
---

## Goal

The owner chose ~/apps/<id>/{data,cache,tmp} in T682 on 2026-12-23. Files wants to keep thumbnails across sign-outs while its window database remains durable. Coordinate the OS mapping and support image and Flatpak launches.

Please identify the supported Kit path for obtaining each directory. If the existing API suffices, document and check it. Files must be able to tell when the excluded cache is unavailable and continue with memory alone.

## Done when

- [x] Show how an app and its helper obtain the same app-specific folders under the OS mapping. Preserve data used by installed apps.
- [x] Check two app IDs with generated homes. A missing cache location must not direct thumbnail writes to the general cache or the app database. Send the supported usage to Apps.

## Log

- 2026-12-23T11:13Z assigned: t656-app-package
- 2026-12-23T11:14Z started
- 2026-12-23T11:15Z Read: the owner's answer in T682, T756, T657, D507, the session's variables, the Flatpak patch and how Files opens its database.
  - The framework has no call for an app's folders today. Files builds its data path itself.
  - A plain app of the image sees the person's general cache in XDG_CACHE_HOME.
  - Asked the OS coordinator what the variables will be before writing the note.
- 2026-12-23T11:16Z The note is with the coordinator; no code yet.
  - Proposed: one function that gives data, cache and temporary, from the variables the OS will set.
  - The cache counts only when its folder is the app's own, by name; else it is undefined, and the app goes on with memory.
  - Open with the OS: the settings folder, what a started program inherits, and what installed apps already keep.
- 2026-12-23T11:16Z Agreed with the OS coordinator, for when its part lands:
  - The OS makes the folders and sets the variables in the same change that leaves cache and tmp out of history.
  - A tool an app starts for its own work keeps the app's folders. Another app is opened through the service manager. The app documentation will say so.
  - Waiting for the desktop coordinator's word on the interface.
- 2026-12-23T11:20Z The base's design would give each app of the image its three folders by a drop-in of its own; a cache that cannot be kept out of history is absent. That fits the proposed call.
  - A side effect to settle first: moving XDG_DATA_HOME also moves what libraries read there, the person's Trash and own fonts among them. Told the base's agent, with the apps coordinator reading along.
- 2026-12-23T11:21Z Two corrections to what I told the base's side, from reading the default-apps branch.
  - An app opened from an app of the image is its child and would inherit its data and cache folders. TMPDIR is already left out.
  - Proposed: the base also gives the session's own two values under Flatpak's HOST_XDG_ names, and an opened app gets those back. The variables are not set for Files before that is in.
- 2026-12-23T11:23Z started
- 2026-12-23T11:24Z Written on its branch at 407e7c024, for the coordinator to read: appFolders() in the system package.
  - Eight tests, on the Mac and on Linux: two app ids with generated homes, a helper, and every kind of cache that is not the app's own. Nothing is ever made on disk.
  - Each rule broken on purpose fails a test. One break showed a gap (a link with a slash at its end), now closed.
  - On the image both folders stay undefined until T756.
- 2026-12-23T12:47Z checked: Show how an app and its helper obtain the same app-specific folders under the OS mapping. Preserve data used by installed apps.
- 2026-12-23T12:47Z checked: Check two app IDs with generated homes. A missing cache location must not direct thumbnail writes to the general cache or the app database. Send the supported usage to Apps.
- 2026-12-23T12:47Z done

## Result

On main as 61d5a66f7: appFolders() gives an app its data, cache and temporary folders from the base's mapping, and says when there is none. Two app ids with generated homes are checked on both architectures. The base's half is T756.
