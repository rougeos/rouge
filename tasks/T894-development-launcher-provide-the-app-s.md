---
id: T894
title: Development launcher — Provide the app’s own data folder
status: done
owner: t656-app-package
area: kit
created: 2026-12-23
updated: 2026-12-23T16:54Z
parent: T891
---

## Goal

Files T891 needs a separate window database for development. On an image, OS T756 will provision the installed app. A trial Flatpak already has its own folder. A checkout started by kit-react dev is a separate case.

Start Files under a development ID with a generated Home and a shared data directory in its parent environment. Kit correctly ignores that shared directory. The development launcher needs to provide a usable private data folder before the app starts. Preserve the distinction between durable data and a cache that may be unavailable.

## Done when

- [x] A development launch can use appFolders().data for its development ID, even if the parent environment had only the shared account folder. The installed database stays untouched.
- [x] Document which development entry points provide the folders and how a clean generated Home works. Hand the launch example back to Apps in T891.

## Log

- 2026-12-23T15:43Z assigned: t656-app-package
- 2026-12-23T15:43Z started
- 2026-12-23T15:47Z Built: kit-react dev makes the development id's folders and names them before the app starts.
  - They are com.rougeos.Files.Devel/data in the person's data folder and com.rougeos.Files.Devel/cache in their cache folder, 0700. Not in ~/apps, which the system makes and keeps.
  - The session's own values go beside them (HOST_XDG_DATA_HOME, HOST_XDG_CACHE_HOME), as the system will give them on the image, so that an app opened from this one gets the person's folders back.
  - A real start on macOS, off-screen, in a generated Home with only the shared data folder named: the app has its folder, a second start finds what the first wrote, the installed database is unchanged. Before the change the same start has no data folder.
  - 60 of 60 tests of the package on macOS, seven of them new. Linux is next, in a hosted job.
- 2026-12-23T15:53Z Linux, hosted job 51373461823 at a72e067d6 (arm64): every check passed.
  - A real development start in a clean home, with only the shared data folder in the environment, finds its own data and cache folders (launches.first.dev-folders).
  - The launch checks of plain starts, first launches and starts from the bus pass; the tests of the command line (60) and of the system package (62, one skipped: no service manager there) pass.
  - Not run: Files itself, x86_64, a session on the image.
- 2026-12-23T15:53Z checked: A development launch can use appFolders().data for its development ID, even if the parent environment had only the shared account folder. The installed database stays untouched.
- 2026-12-23T15:53Z checked: Document which development entry points provide the folders and how a clean generated Home works. Hand the launch example back to Apps in T891.
- 2026-12-23T16:54Z done

## Result

On main with 829a6291c. Read by the coordinator: kit run 51380399829 (arm64 and macOS), desktop run 51382890128; the landed tree is the tested one.
