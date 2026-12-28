---
id: T2301
title: Desktop: the status icons of apps from the store in our menu bar
status: in-progress
owner: t2301-status-icons
area: kit
created: 2026-12-28
updated: 2026-12-28T14:39Z
---

## Goal

An app from the store that keeps running without a window shows its icon in our menu bar, so that a person sees it and can end it.

489 of Flathub's 4,224 apps ask for it through `org.kde.StatusNotifierWatcher`. No portal does the same. They may reach it (D451), and nothing answers it on our system yet.

It belongs to the rule that no app runs in the background unseen (D85), and to the owner's ruling that an app ends with its last window unless it has a status icon (T486).

## Done when

- [ ] The icon of a chat app and of a sync app from Flathub stands in the menu bar, with its menu, and goes when the app ends
- [ ] The icon is shown as the app's, known by its sandbox, and can not be taken for one of the system's
- [ ] An app sees its own icon only, not the list of the others

## Log

- 2026-12-28T05:57Z Placed in the desktop's plan ahead of T2300: it is what a person misses first, and it decides whether an app may go on without a window (T486). It begins after the network menu's round, since both add to the bar's right side.
- 2026-12-28T14:34Z assigned: t2301-status-icons
- 2026-12-28T14:38Z started: Read the design, the helper and the menu reader of T741; the plan follows
- 2026-12-28T14:38Z -
- 2026-12-28T14:39Z The plan. A new family of the desktop's helper, `kit-system statusIcons`, owns `org.kde.StatusNotifierWatcher`.
  - Where it runs: a process of its own, a child of the desktop's program on a pipe, as the families `player` and `units`. It has the name only while the bar watches the source, on a connection that has no other name. The compositor and the desktop's JavaScript never see what an app sent, only cleaned lines.
  - Whose an icon is: the bus gives the process behind the connection, and its control group and Flatpak's own facts say the app and its running instance (`kit-artwork`'s `process.rs`, as for the media players). What an app says of itself names nobody. Where it gives another connection's name, that one must be of the same running instance. A program that is in no sandbox gets no icon.
  - What an app learns of the others: nothing. The list answers with the caller's own icons, no signal is sent to anybody, and nobody can register as a host.
  - Pictures: an app sends raw pixels. They are bounded by their size before they are looked at, and scaled to 48 pixels at most in the helper. A picture in a file is decoded by the base's picture helper alone, as for the songs. With no picture of its own an app has its icon from the store.
  - An app that hangs: each icon has a task and a time limit of its own, and the last line stands meanwhile.
  - The pieces, each to land alone:
  - 1. The family and its checks with a stand-in app. Nothing on the desktop watches it yet, so nothing changes for a person.
  - 2. The icons in the bar, in a group of their own before the system's items, named by the app's name from the store. Then the pictures that are files.
  - 3. The menu: the app's rows between its name and our "Quit", which ends the app by its unit and so works for any. One reader of menus, T741's.
  - 4. The rule of T486: registrations that outlast a restart of the desktop first, then the end of an app with neither a window nor an icon.
