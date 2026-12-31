---
id: T2300
title: Desktop: the menus of apps from the store in our menu bar
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-28
updated: 2026-12-28T05:57Z
---

## Goal

An app from the store shows its menus in our menu bar, as our own apps do.

1,061 of Flathub's 4,224 apps ask for the name that this goes through, `com.canonical.AppMenu.Registrar`. They may reach it (D451), and nothing answers it on our system yet.

Global menus are decided (D151), and what an app without menus gets is T083. This is the part in between: an app that has menus and offers them.

First to find out: which way apps offer a menu for a Wayland window, since the name itself was made for X11 windows, and how many of the most used apps really send one here.

## Done when

- [ ] Written down: how the menus of GTK, Qt and Electron apps reach the desktop on Wayland and under X11, tried with one app of each
- [ ] Their menus stand in our menu bar and work, for an app in a sandbox
- [ ] A menu is shown only with a window of the app that offered it, and the app is known by its sandbox

## Log

- 2026-12-28T05:57Z Placed in the desktop's plan behind the owner's answer in T741, which asks how the menus of others' apps are to come into our bar. The study (the first item) can be done before it.
