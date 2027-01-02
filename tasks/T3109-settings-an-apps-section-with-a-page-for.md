---
id: T3109
title: Settings: an Apps section with a page for each app, Terminal's text size first
status: in-progress
owner: apps-coordinator
area: apps
created: 2027-01-01
updated: 2027-01-02T00:42Z
waiting: the owner
parent: T3098
preview: canvas kit/t3109-app-settings: Prototypes/Settings/App settings: Try it; Prototypes/Settings/App settings: Terminal’s page; Prototypes/Settings/App settings: an app without any; Prototypes/Settings/App settings: before the value is known; Prototypes/Settings/App settings: cannot be read; Prototypes/Settings/App settings: search for “text size”
---

## Goal

In Settings a person opens Apps, then an app, and finds everything about it on one page: its own settings, what it may use, and how much room it takes.

The owner settled the place on January 1: “Just Apps -> App for now.” (D578). How it looks is not decided and is shown to the owner first, over sample data.

Terminal is the first app with a setting of its own, the text size (the default is being settled in T507). Apps without settings have a page without that section.

The rows are drawn by Settings from what the app describes. The spec is 18-settings.md, “Settings of our own apps”. The real path needs T3106, T3107 and the system’s part.

## Thread

- 2027-01-01T20:20Z agent, iteration 1: Is this the right look for an app’s own settings, and the right order on its page?
  - You decided that they stand in Settings, under Apps and the app’s name. Here is the first: Terminal, with one setting, the size of its text.
  - In Open Preview, start with “Try it”. Choose another Text Size in Settings, and the sample Terminal window beside it changes at once.
  - First choice: Terminal’s own settings come at the top of its page, above its permissions (camera, microphone, your files). I put them there because they are what you come for when you press Command-comma in Terminal. They could also come last. Then every app’s page would start with its permissions, whether the app has settings or not.
  - Second choice: a search for “text size” finds the setting for the whole screen first and Terminal’s second. Pressing Return opens the top one. I’d keep that order, as most people mean the whole screen.
  - The other examples show an app without settings of its own, whose page has only the rest, and what you see if Terminal’s settings fail to load.
  - Only the look is asked here. None of it works in the system yet. Terminal’s icon and its size of 38 MB are samples.

## Done when

- [ ] The owner has seen the Apps section and an app's page in a preview, and said that the design is right
- [ ] Terminal's text size is changed in Settings and an open Terminal follows at once, on an installed image on both processors
- [ ] The seven checks of the pilot in the spec pass

## Log

- 2027-01-01T20:03Z started
- 2027-01-01T20:07Z Worktree and branch kit/t3109-app-settings made from the T372 design branch (main has no Settings prototype) with main merged in. Terminal's page, Try It, loading, unreadable and search entries are written and type check. Making the macOS module with the terminal engine to draw them.
- 2027-01-01T20:18Z preview: canvas kit/t3109-app-settings: Prototypes/Settings/App settings: Try it; Prototypes/Settings/App settings: Terminal’s page; Prototypes/Settings/App settings: an app without any; Prototypes/Settings/App settings: before the value is known; Prototypes/Settings/App settings: cannot be read; Prototypes/Settings/App settings: search for “text size”
- 2027-01-01T20:19Z Design drawn over sample data, pushed at 3db70513d: Terminal's page with Text Size first, Try It beside a shell, an app without settings, before the value arrives, unreadable with Try Again, and search for text size. Type check and the three style and color tests pass. All six entries drawn light and dark; choosing 14 pt filmed, the shell changes at once. Preview is set. Not posted in the thread: the apps coordinator looks first.
- 2027-01-01T20:20Z Looked at by the coordinator, all entries as pictures and the change of size as a film: the shell beside Settings follows at once. Corrected at 1b6f1f45f4: Terminal is part of the system, so its page has no Uninstall, and it sees none of the person's files by itself.
  - Not tried: a press on a search result, and Try Again.
  - This branch is for the design only. Its merge with main dropped two details of the back swipe of T372, so it is never merged back into that branch.
- 2027-01-01T21:20Z The form of an app's description of its settings is agreed with OS (T3108). Each app's page has the same command name. Rows are switches, choices, status rows and buttons. A row that an older image does not know is left out there, and the others stay. Apps writes the build step that makes the description from the app's translated texts.
- 2027-01-01T22:33Z Kit’s way for an app to open its own page in Settings is built and not landed yet (T3107). When the design here is approved and Terminal’s page exists, Terminal declares kit.hasSettings in its package.json; the Settings command and Command-comma then appear. OS adds two lines to Terminal’s rights in the same change as its pin.
- 2027-01-01T22:59Z The system’s part for apps’ own settings is built and read by OS, and comes with image 45 (T3108). What our part has to keep to:
  - the call is SettingsPages(); all descriptions together are at most 900 KiB, and one that does not fit is “too_large”
  - while an app’s page is open in Settings, the apps service lists that app as running. Software, Settings and Task Manager must not take that for an open window
  - a page writes its settings file only at the first change, so that an app that was never opened does not count as having data
  - /app/bin/settings-page is checked in our own build step, as the system’s build does not check it
- 2027-01-01T23:17Z More from OS for our packages (T3108):
  - /app/bin/settings-page is a regular file that can be run, never a link, also not to another file in /app/bin. Our build step checks both
  - a page never ends with a status from 64 to 69, as those are the starter’s own
  - a description with no group, or a group with no row, stops the image’s build
- 2027-01-02T00:26Z The owner, 2027-01-01, on Terminal (T507): “ALso, let's try 12pt for the in terminal font size.” So 12 points is the default of Terminal’s text size here.
- 2027-01-02T00:42Z Kit’s call to an app’s own page is built (T3107, kit/t3107-own-settings, for desktop 97) and read by the coordinator.
  - An app says `hasSettings` in its package and then has Command-comma and the Settings item in its menu.
  - Until this task’s page is there, such a call opens App Permissions. The lines for that in useSettingsWindow.ts (14dd8db1e0) go out again with the page.
  - Terminal says it only with its page, and on an image with the settings service (46 or later).
