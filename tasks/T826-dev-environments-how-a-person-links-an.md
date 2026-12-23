---
id: T826
title: Dev environments: how a person links an app to one, designed before it is built
status: in-progress
owner: coordinator
area: os
created: 2026-12-23
updated: 2026-12-23T14:19Z
blocked: waiting for the owner's answer
waiting: the owner
---

## Goal

A short design, one to two pages, of how a person links an app to a dev environment, agreed with the apps coordinator before anything is built.

The owner chose the way on 2026-12-23 (T475, D409): the app stays a sandboxed app and is given the environment's own container engine; an engine per app stands beside it; programs inside an environment with a window on the desktop come later.

The trial's scripts are in the untracked build/t475/scripts (rebuilt on 2026-12-23 from the agent's record, after I had deleted the folder by mistake).

## Choice

Linking an app to a dev environment: four choices before we build it.

You chose that an editor stays a sandboxed app and is given the container engine of one environment. The apps and desktop coordinators have agreed on how it would look. Nothing is built, and nothing waits for this today.

How it would work:
- An environment has a name, the folders you gave it (Projects/site, say) and its own containers.
- You link the editor to "work". The apps menu then has "Editor" and "Editor in work", and the menu bar shows "work" beside the app's name.
- Taking the link away cuts the connection at once. The editor stays open, and the containers go on.
- An editor is open in one environment at a time. Opening "Editor in home" while it is open in "work" offers "Close and open in home".

The four choices, each with my recommendation:

a) Where do environments live for a person? In Settings: a page for each environment, with its folders, its linked apps and what is running. Terminal can lead there. The other way is an app of its own.

b) Which apps can be linked? Only apps known to work with containers, such as code editors. Their package says so, or a list of ours does. Any other app would gain nothing and only reach more of your files.

c) What does the person read before a link is made? "Editor can read and change everything in work: its folders (Projects/site) and what runs there." With a second link, one more line: the editor can then reach both, whichever way it is opened.

d) Does every account start with one environment? Yes, made when it is first needed, with Projects as its folder, so that the Terminal and an editor work without setting anything up. The other way is that a person always makes the first one.

1. All four as recommended (Recommended)
2. I answer point by point

## Done when

- [ ] One helper of the base is described: what starts an engine, what it sees, where its socket is placed, what ends it, and what cleans it up when the app or the environment is removed
- [ ] One app open on two environments at once: what happens, for an app that can and for one that cannot
- [ ] Taking a link away says what happens to a connection that is already open
- [ ] What the person sees is agreed with the apps coordinator: where a link is made, its entry in the apps menu, how a window and a terminal show their environment
- [ ] A link follows the environment through a rename and a restart
- [ ] The permission the person gives is written for the ceiling, and goes to the owner as D190 asks

## Log

- 2026-12-23T14:15Z started
- 2026-12-23T14:15Z Coordinator: a first draft of the design is written (untracked, build/t826/design.md) and goes to the apps and desktop coordinators.
  - One service of the base for each signed-in person holds the environments and the links, and passes the app's bytes on to the engine itself. So taking a link away closes what is open, which the trial could not do.
  - A link belongs to the app, not to a window: an app linked to two environments can reach both. A running app has one environment at a time.
  - A link is kept in the app's own record under the environment's id, so it survives a rename and goes with the app.
  - Three questions for the owner come after the coordinators' answers: which apps can be linked, what the switch says, and whether an account starts with one environment.
- 2026-12-23T14:17Z Coordinator: the desktop coordinator agrees with the draft; four points are taken in (draft 2): a link has an id that never changes, so that it can be pinned; the service answers for a running copy, not for an app; the dialog offers to close and reopen instead of only refusing; nothing more is said when a link is taken away. Waiting for the apps side.
- 2026-12-23T14:19Z asked: Linking an app to a dev environment: four choices before we build it. You chose that an editor stays a sandboxed app and is given the container engine of one environment. The apps and desktop coordinators have agreed on how it would look. Nothing is built, and nothing waits for this today. How it would work: - An environment has a name, the folders you gave it (Projects/site, say) and its own containers. - You link the editor to "work". The apps menu then has "Editor" and "Editor in work", and the menu bar shows "work" beside the app's name. - Taking the link away cuts the connection at once. The editor stays open, and the containers go on. - An editor is open in one environment at a time. Opening "Editor in home" while it is open in "work" offers "Close and open in home". The four choices, each with my recommendation: a) Where do environments live for a person? In Settings: a page for each environment, with its folders, its linked apps and what is running. Terminal can lead there. The other way is an app of its own. b) Which apps can be linked? Only apps known to work with containers, such as code editors. Their package says so, or a list of ours does. Any other app would gain nothing and only reach more of your files. c) What does the person read before a link is made? "Editor can read and change everything in work: its folders (Projects/site) and what runs there." With a second link, one more line: the editor can then reach both, whichever way it is opened. d) Does every account start with one environment? Yes, made when it is first needed, with Projects as its folder, so that the Terminal and an editor work without setting anything up. The other way is that a person always makes the first one. (1: All four as recommended (Recommended); 2: I answer point by point)
