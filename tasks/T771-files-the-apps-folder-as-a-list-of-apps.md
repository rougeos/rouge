---
id: T771
title: Files: the apps folder as a list of apps that start on a double click
status: queued
owner: unassigned
area: apps
created: 2026-12-23
updated: 2026-12-23T11:46Z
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
