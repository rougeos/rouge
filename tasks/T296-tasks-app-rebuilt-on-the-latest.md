---
id: T296
title: Tasks app: rebuilt on the latest components
status: in-progress
owner: typing agent
area: kit
created: 2026-12-21
updated: 2026-12-21T04:57Z
---

## Goal

The owner, 2026-12-21:

"Can we rebuild the tasks app using the latest version of the components? I think you might also have an agent already working on tasks app changes, you can hand it that task too."

The Tasks app was written early and the library has moved since: dialogs with large controls and a fixed one-line title (T286), the standard app window and its toolbar, sidebars and lists that bounce, radios that wrap, inline text runs, controller hooks (done, T287), the new icon and text colors.

To do:
- read the whole app against the library as it is on main and the three guides (component style, app structure, review checklist);
- replace everything hand-made or outdated with the library's component where one exists;
- say what the library lacks where the app still needs its own.

Then the coordinator restarts the owner's Tasks app on the result.

Given to the agent already working in this app on the typing lag (T293), after its fix there.

## Done when

- [ ] A list of what in the app differed from the library, each item replaced or kept with its reason
- [ ] The app's checks and pictures pass; pictures that change are listed with why
- [ ] The owner's Tasks app is restarted on the new build by the coordinator
- [ ] The owner has looked
