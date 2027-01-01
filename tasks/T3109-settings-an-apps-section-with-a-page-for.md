---
id: T3109
title: Settings: an Apps section with a page for each app, Terminal's text size first
status: queued
owner: apps-coordinator
area: apps
created: 2027-01-01
updated: 2027-01-01T20:01Z
parent: T3098
---

## Goal

In Settings a person opens Apps, then an app, and finds everything about it on one page: its own settings, what it may use, and how much room it takes.

The owner settled the place on January 1: “Just Apps -> App for now.” (D578). How it looks is not decided and is shown to the owner first, over sample data.

Terminal is the first app with a setting of its own, the text size (the default is being settled in T507). Apps without settings have a page without that section.

The rows are drawn by Settings from what the app describes. The spec is 18-settings.md, “Settings of our own apps”. The real path needs T3106, T3107 and the system’s part.

## Done when

- [ ] The owner has seen the Apps section and an app's page in a preview, and said that the design is right
- [ ] Terminal's text size is changed in Settings and an open Terminal follows at once, on an installed image on both processors
- [ ] The seven checks of the pilot in the spec pass
