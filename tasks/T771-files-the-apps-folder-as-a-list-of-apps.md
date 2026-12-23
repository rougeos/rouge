---
id: T771
title: Files: the apps folder as a list of apps that start on a double click
status: in-progress
owner: Files actions agent
area: apps
created: 2026-12-23
updated: 2026-12-23T11:50Z
---

## Goal

The apps folder in Files looks like a list of apps, and a double click on one starts it.

The owner, 2026-12-23: "I'm thinking we could also do a cool thing where the files app shows the apps folder as a list of apps with their icons and names instead of the com.rougeos.Files folder names. And double clicking one launches the app. A little like on macOS."

It is an idea, not a settled design: a design round with the owner comes first.

What the base brings, and points for the design (from the OS coordinator):
- ~/apps holds one folder per app, named by its id. The name (in the person's language) and the icon come from the app's desktop entry, as in the launcher.
- Not every app has a folder: a built-in app has one only once it has kept something, and a folder can outlive its app until the clean-up of T770. So the list is the installed apps, not only the folders.
- Deleting an app here is removing it: its program and its data go (T770). On macOS the data stays. The person is told so before, and history can bring both back. A built-in app cannot be removed, only reset.
- A way to open an app's own folder, like macOS's Show Package Contents, for a person who looks for its data.
- ~/apps is outside Home, which is ~/user: Files' limit to Home (T630, T632) is for requests of other apps, not for this place in its own sidebar.

## Done when

- [ ] A design round with the owner: where the list is found, what a row shows, what delete says
- [ ] Files shows installed apps by name and icon, and a double click starts one, seen in the image
- [ ] Deleting an app there removes it, with T770

## Log

- 2026-12-23T11:47Z Coordinator (OS): the owner added to the idea, 2026-12-23:
  - 'The downside is if we want to delete an app but keeps its data. That would still show the app there. Unless we also sort by installed/uninstalled in that folder (and keep uninstalled app data as a sort of greyed out thing at the bottom).'
  - So the list has two parts: installed apps, then apps that were removed with their data kept, greyed out.
  - The base's part (T770) keeps such an app's name and icon in its folder, since they go with the program otherwise.
  - For the design round: what a double click on a greyed one does (offer to install it again, its data being there), its size, and the two ways to delete
- 2026-12-23T11:47Z assigned: Files actions agent
- 2026-12-23T11:47Z started: Start with a Files design sample using generated apps. Show one installed app with no data folder and distinguish a built-in app from a removable app. No real launch, file access or deletion. The owner will review the entry point and actions in this task.
- 2026-12-23T11:49Z Starting in the real Files shell with a generated Apps location and separate installed and uninstalled rows. The latter remain clickable. Kit Table supports secondary icons, but its text fades only for disabled rows. Asked for a selectable muted row.
  - The sample will show the storage consequence in the dialog before a simulated action. No external launch or path is connected.
- 2026-12-23T11:50Z T772 asks Kit for a dimmed row that remains selectable. Use a status label while that work proceeds. T770 will distinguish installed apps from those removed with data retained. Asked Kit how Files can reuse the desktop list and start an app by ID.
