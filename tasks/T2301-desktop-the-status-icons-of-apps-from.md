---
id: T2301
title: Desktop: the status icons of apps from the store in our menu bar
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-28
updated: 2026-12-28T05:57Z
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
