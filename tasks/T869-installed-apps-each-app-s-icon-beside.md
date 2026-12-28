---
id: T869
title: Installed apps: each app's icon beside its name, from the same reader (apps.names)
status: queued
owner: t194-overlays
area: kit
created: 2026-12-23
updated: 2026-12-28T02:39Z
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
- 2026-12-23T15:42Z The component and its hook are written: `<AppIcon>` in the component library, over one store of decoded icons for the process.
  - Two icons are decoded at a time; one shown in two places is decoded once; what nothing shows is kept up to 16 MiB, so a launcher opens again with its icons in place.
  - Checked: 8 tests of the store and the component on a Mac, the types of all of kit, and the entry "Components/App Icon" drawn off-screen in light and dark. Not checked: a real icon decoded on the image, which needs the base's helper.
  - The list has the two fields the list of apps asked for (T773): `isSystem` and `isUnlisted`.
  - The first hosted run stopped on a missing import in the reader; the second (51371383329) is going, on the commit before the component.
- 2026-12-23T16:09Z The reader of the icons compiles and its checks pass: hosted run 51371383329 on 7f73320d2 is green (arm64).
  - The component and the hook for tables (useAppIcons) are pushed, with T613's last head, at 293ddedbb. Their hosted run 51377715725 is started. The apps coordinator is told that Task Manager can try the hook (T880).
  - Not checked: a real icon decoded on the image. Step 1, our own drawings in the image, waits for the owner's yes on the icon set (T224).
- 2026-12-23T16:13Z The apps coordinator tried useAppIcons at 293ddedbb: two replays of Task Manager's rows pass, with the same picture objects kept through reorders and new readings.
  - A probe of a real icon on a TEST or dev image is written (T880) and waits for the OS coordinator's word on a slot in the lab. That is what is still unchecked here.
- 2026-12-23T16:17Z A real icon file decoded on the lab PC, by the OS coordinator (T880's probe, x86_64): three runs of three pass, a generated SVG held as 16 × 16 pixels through useAppIcons, by the base's own confined helper.
  - The image's own Kit is older and lacks two calls the hook needs; it is tried again when the desktop's next pin is on that machine.
  - Still unchecked: an icon found from an installed app's entry and then decoded there, and one in a window.
- 2026-12-23T16:35Z Hosted run 51377715725 on 293ddedbb: every arm64 job is green, nothing unjudged; its x86_64 half is still going. The head is with the coordinator for reading; it lands after T613.
- 2026-12-23T16:54Z Main's batch, with T613 in it, is merged; the head is with the coordinator for the next joint tree. Types and tests pass on the Mac; its Rust is not compiled since the merge. One outside reader first.
- 2026-12-23T17:07Z The outside reading's findings are repaired by the coordinator's rulings, and pushed: an icon whose read failed is read again when the list comes, a file written over in place is seen, a name does not wait for its icon, and of two entries with one id the first gives both.
  - Three tests that could pass without proving their point are mended. The TypeScript half is checked on the Mac; the helper is compiled and checked on a hosted runner now.
- 2026-12-23T17:13Z The repairs hold on a hosted runner (gh-51390151544, arm64): 76 unit tests, and the 55 checks of the apps family twice. With each repair in the helper taken out, its own check fails.
  - The head, cc91fa6ff, is with the coordinator for a joint tree. Still open: x86_64, a full run, and an icon in a window on the image. Our own drawings in the image wait for the owner's answer on the icon set (T224).
- 2026-12-24T07:26Z On the image, seen by the OS coordinator on the test PC (x86_64, desktop b6fe0bf4), 2026-12-24.
  - The icons probe passes with the image's own library: a generated SVG came as 16 x 16 pixels, sorting kept the same objects, and no row was left after the exit. The day before it had stopped at a missing prerequisite.
  - The launcher shows the icons of the installed apps, Flatpak's among them (T1284, where opening them is the fault).
  - That answers 'an icon in a window on the image', which was open here.
  - Still open: our own drawings in the image, which wait for the owner's answer on the icon set (T224; round 8 is shown).
- 2026-12-26T08:10Z The owner has taken the icon set as a starting point (T224), so step 1 can go on: service-files writes our apps' icon and its line, and Files takes its drawing from the set. With the icons agent.
- 2026-12-26T08:10Z Step 1, our own apps' icons on the image, is taken by the icons agent (kit coordinator, 2026-12-26): the owner's answer on the set (T224) was what it waited for.
  - It is: kit-react service-files writes Icon=<id> and the drawing at icons/hicolor/scalable/apps/<id>.svg, as package does, with its tests and the check of the declaration; and Files' placeholder becomes the set's drawing.
  - Branch kit/t869-own-icons, from main once today's build is on it. Reading and drafting until then.
- 2026-12-26T08:13Z Step 1 is drafted and waits for today's build to be on main; then it goes on kit/t869-own-icons and through the workflow.
  - service-files writes Icon=<id> and the drawing at icons/hicolor/scalable/apps/<id>.svg. The check of the drawing is package's own, moved to one file that both commands use.
  - An app with no kit.icon gets three files, as before. A drawing that is not there, or no square SVG, is refused with its name, and nothing is written.
  - Files' placeholder is replaced by the set's drawing. It is a copy, since the drawing must be in the app's own folder; a test fails while the two differ.
  - All tests of the command package pass on the Mac.
  - Found: today's apps/files.bst accepts exactly three files, and integrity G8 runs the command in the installed folder, which holds no drawing. Both need the base's change in the same commit as the pin that brings this command.
  - That change is written, and its two scripts were run against the new command on a scratch root in the Linux machine. Not run: the element's build, and G8 on an image.
- 2026-12-26T08:44Z Step 1 is pushed: kit/t869-own-icons at e8def1a79, from main with today's build (013dce3f2). All 88 tests of the command package pass on the Mac.
  - Running: the kit workflow, 51923558454, and a hosted job that puts Files' new entry through desktop-file-validate.
- 2026-12-26T09:10Z Step 1 is checked and ready to land: kit/t869-own-icons at e8def1a79.
  - The kit workflow is green on arm64 (run 51923558454): unit, pictures, conformance and all six behaviour parts. The two new tests ran in its unit job and passed.
  - desktop-file-validate accepts Files' entry with its Icon= line, and refuses an entry broken on purpose (hosted run 51923793290).
  - Not run: x86_64 and macOS, which the workflow leaves out as nothing of theirs changed; the element's build and G8 on an image, which come with the pin.
- 2026-12-26T12:35Z Step 1 is on main in 6db3698b0: the framework writes an app's icon and its line in the entry, for an app built into the image as for an installed one. The image takes it with its next pin.
- 2026-12-28T02:39Z Back in the queue: nobody works on it. Step 1 is on main; the one reader for the launcher, the dock and the bar is left.
