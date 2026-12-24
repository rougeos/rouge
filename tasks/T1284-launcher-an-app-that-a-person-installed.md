---
id: T1284
title: Launcher: an app that a person installed is listed and cannot be opened
status: in-progress
owner: t625-default-apps
area: kit
created: 2026-12-24
updated: 2026-12-24T06:40Z
parent: T1110
---

## Goal

On the lab PC the launcher lists Calculator, Chromium, Firefox and mpv with their icons, and opens none of them: "Calculator could not be opened." Files opens. Seen with the image of f63033f09 (desktop b6fe0bf4), three tries.

The cause: the compositor gives the shell's programs a short list of variables (`PASSED` in `desktop/compositor/src/shell.rs`), and `XDG_DATA_DIRS` is not one of them. The list of apps comes from kit-system, which knows Flatpak's folders by itself. The start is looked up by `Places::from_env` in `kit/crates/core/src/apps.rs`, which knows them only from that variable.

Proven with the image's own module on the PC: `startApp("org.gnome.Calculator")` answers `appMissing` without the variable and `started` with it, and the app runs.

The same code finds the apps for a file, so "open with" from a program of the shell has the same gap.

It is the same in 3687a4105 and on main.

## Done when

- [ ] What the launcher lists, it can start: one rule finds the apps for both, with no variable needed
- [ ] The framework's own check starts an app from the person's Flatpak folder in the environment that the compositor gives
- [ ] The image's test starts an installed Flatpak app from the launcher, with the pin that brings it (OS)

## Log

- 2026-12-24T06:35Z started
- 2026-12-24T06:35Z started
- 2026-12-24T06:36Z assigned: t625-default-apps
- 2026-12-24T06:40Z One rule for both, pushed as 4bd14f384 on kit/t1284-flatpak-apps; its first jobs run on both processors.
  - The rule is one file (kit/crates/core/src/app_folders.rs), compiled into the system helper that lists the apps and into what starts them.
  - The tool that saves a default app had the same gap: it looked for the app by the variable alone. It is now given the folders that were read.
  - The launcher's own check gave the program XDG_DATA_DIRS, which hid the fault. It now has what the compositor gives, and starts an app that is in the person's Flatpak folder alone, and one in the system's, to the program having run.
