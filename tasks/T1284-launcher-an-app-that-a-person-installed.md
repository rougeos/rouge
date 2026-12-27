---
id: T1284
title: Launcher: an app that a person installed is listed and cannot be opened
status: done
owner: t625-default-apps
area: kit
created: 2026-12-24
updated: 2026-12-24T18:18Z
parent: T1110
---

## Goal

On the lab PC the launcher lists Calculator, Chromium, Firefox and mpv with their icons, and opens none of them: "Calculator could not be opened." Files opens. Seen with the image of f63033f09 (desktop b6fe0bf4), three tries.

The cause: the compositor gives the shell's programs a short list of variables (`PASSED` in `desktop/compositor/src/shell.rs`), and `XDG_DATA_DIRS` is not one of them. The list of apps comes from kit-system, which knows Flatpak's folders by itself. The start is looked up by `Places::from_env` in `kit/crates/core/src/apps.rs`, which knows them only from that variable.

Proven with the image's own module on the PC: `startApp("org.gnome.Calculator")` answers `appMissing` without the variable and `started` with it, and the app runs.

The same code finds the apps for a file, so "open with" from a program of the shell has the same gap.

It is the same in 3687a4105 and on main.

## Done when

- [x] What the launcher lists, it can start: one rule finds the apps for both, with no variable needed
- [x] The framework's own check starts an app from the person's Flatpak folder in the environment that the compositor gives
- [x] The image's test starts an installed Flatpak app from the launcher, with the pin that brings it (OS)

## Log

- 2026-12-24T06:35Z started
- 2026-12-24T06:35Z started
- 2026-12-24T06:36Z assigned: t625-default-apps
- 2026-12-24T06:40Z One rule for both, pushed as 4bd14f384 on kit/t1284-flatpak-apps; its first jobs run on both processors.
  - The rule is one file (kit/crates/core/src/app_folders.rs), compiled into the system helper that lists the apps and into what starts them.
  - The tool that saves a default app had the same gap: it looked for the app by the variable alone. It is now given the folders that were read.
  - The launcher's own check gave the program XDG_DATA_DIRS, which hid the fault. It now has what the compositor gives, and starts an app that is in the person's Flatpak folder alone, and one in the system's, to the program having run.
- 2026-12-24T07:20Z The arm64 job is green on 4bd14f384 (gh-51528594447), and each of the three faults is caught.
  - The launcher's part passes 3 of 3, 26 checks each: an app in the person's Flatpak folder alone, and one in the system's alone, is listed and its program runs.
  - With the old rule put back both are listed and do not start ("could not be opened"), as on the lab PC.
  - With only the folder of our own sessions (config/flatpak) taken out, the person's app fails and the system's passes.
  - With the default-app tool left with the session's variables alone, its unit tests fail.
  - Also green: the core's tests, the helper's whole check, the tests of the apps package, and the parts for the menu bar, launches, launch tokens, the shell's menus and the desktop's program (275 checks, 4 not judged in a container).
  - A second commit adds a comment only. The x86_64 job still runs.
- 2026-12-24T07:20Z checked: What the launcher lists, it can start: one rule finds the apps for both, with no variable needed
- 2026-12-24T07:20Z checked: The framework's own check starts an app from the person's Flatpak folder in the environment that the compositor gives
- 2026-12-24T07:20Z The x86_64 job is green too (gh-51528607753, on 4bd14f384), with the same counts as arm64, and the three faults are caught there as well.
  - Ready to merge: kit/t1284-flatpak-apps at e4cc42e5d, which adds a comment only to what was run.
  - Left: the image's own test and the lab PC, which come with the pin (OS).
- 2026-12-24T07:21Z Taken into the next tree. One rule for the folders of apps, read by the desktop's own program and by the system helper.
  - Both processors: the launcher's check three of three (26 lines), the parts beside it 275 pass; each of the three faults put back makes its own lines fail (gh-51528594447, gh-51528607753).
  - Not seen yet: a real Flatpak app started from the launcher on the image. That comes with the next pin.
- 2026-12-24T07:44Z On main in 6dd6c9db3; kit run 51534947132 and desktop run 51534951840, read job by job. Left: the image's test starts an installed Flatpak app from the launcher, with the pin that brings it.
- 2026-12-24T09:29Z blocked: On main. Its test in the image waits for the image that takes the eighth desktop build (T1321).
- 2026-12-24T10:19Z The image with the repair is on main (T1321): G7 types an installed Flatpak app's name, presses Return, and its window opens from its sandbox.
- 2026-12-24T18:18Z unblocked
- 2026-12-24T18:18Z checked: The image's test starts an installed Flatpak app from the launcher, with the pin that brings it (OS)
- 2026-12-24T18:18Z done

## Result

An app that a person installed is listed and opens. In the image's test (G7) since the eighth desktop build, T1321, full run 51550371743; and on a real machine, by the OS side: Calculator, Firefox and Chromium from Flathub open from the launcher and have the keyboard 20 to 300 ms after their window is announced.
An app that knows nothing of the desktop's token still opens behind; that is T1396.
