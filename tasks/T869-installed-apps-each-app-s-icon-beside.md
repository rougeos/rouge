---
id: T869
title: Installed apps: each app's icon beside its name, from the same reader (apps.names)
status: in-progress
owner: t194-overlays
area: kit
created: 2026-12-23
updated: 2026-12-23T15:30Z
---

## Goal

Asked for by the coordinator, 2026-12-23: once T613's names are on main, the same entry also gives the app's icon, as a step of its own.

The bar's sign (T868), the launcher (T204) and the dock (T780) then read one source.

Waits for T613 to land. A short note of the design comes before the code:

- what a desktop entry says of its icon (a name in an icon theme, or a path), and what our own apps declare;
- where a name is looked for, and in which sizes;
- that the file of an app from outside the image is untrusted: who decodes it, and what is kept of it.

## Done when

- [ ] An app's icon comes from the reader that gives its name: one source for the bar's sign (T868), the launcher (T204) and the dock (T780), and no second reader
- [ ] Which file an icon's name leads to is decided in one place, for our apps and for others, with what is read bounded as the names are
- [ ] An app with no icon, or with one that cannot be shown, says so, and what is drawn then is the caller's
- [ ] An app's own picture is decoded in no process of the shell

## Log

- 2026-12-23T14:54Z started
- 2026-12-23T14:54Z The design note is written, before any code: kit/docs/proposals/app-icons.md on kit/t869-app-icons (36906285), for the coordinator's rulings.
  - The reader of the names gives a second map in the same value: for each app the folder, the file and a stamp that changes with the file. No pixels: whoever draws it has it decoded in the base's sandbox.
  - Whoever names an id gives its icon, so nothing in the person's folders can change the icon of an app of the image.
  - Found on the way: our own apps have no icon on the image at all. The entry written for them has no icon line, and the drawing is not installed. That is the first step, with the OS coordinator.
  - Waits: the coordinator's rulings, T613 on main, and for the drawing half a way to read the display's scale.
- 2026-12-23T14:56Z The coordinator's rulings, 2026-12-23T14:56Z, are in the note:
  - one value with two maps;
  - the image's apps keep the image's icon;
  - a path counts only in an entry of the person's own folder or of the image, an installed app gives a name looked for in what it exports;
  - the component that draws an icon goes in the component library.
  - The display's scale is T762, landing tonight. The icon line and the drawing on the image wait for the owner's yes on the icon set (T224); the need is sent to the OS coordinator.
  - Next: the reader's half, on top of T613.
- 2026-12-23T15:05Z The reader's half is written on the branch, on top of T613's code, and not compiled yet.
  - The value is a row for each id: its name, what it is, and its icon's file. What it is (an app of the image, one that lists of apps to start show) is for T773, which builds its list on this reader.
  - A finding: every icon that Flatpak exports is a link, and the framework's way to open an app's file follows none. So the reader gives the file that the link leads to.
  - The package's half has its test, 6 of 6 pass. The helper's checks have a new case for the icons.
  - Next: one hosted run, once T613's is read.
- 2026-12-23T15:30Z The reader's half is pushed as 16c722082, on top of T613's head. Its first compile is hosted run 51369323575.
