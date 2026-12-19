---
id: T244
title: Apps: the skeleton of an app on the framework, and how it is packaged for our OS (proposal first)
status: in-progress
owner: app skeleton agent
area: kit
created: 2026-12-19
updated: 2026-12-19T05:39Z
---

## Goal

Brick 4 of the desktop part's plan, the piece with no task yet: the written path for an app that does not live in kit/apps. The apps' coordinator, on its first day, needs to know how an app on the framework is created, laid out, built, run while developing (on macOS and on our OS), tested, and packaged for our OS. Spec 13 says packaging is not designed ('a Node app as a Flatpak', spec 03: every app the user installs is a Flatpak, D21). This task is the proposal, with the options and their costs measured where they can be, and the questions that are the owner's put to the owner; then the skeleton itself (a template app and the command that makes one), once the proposal is agreed.

## Done when

- [ ] A proposal read by the coordinator: where an app lives (in this repository or its own), its layout and declaration (id, name, icon, windows), the commands to create, run, check and build it; how it runs while developing on macOS and inside our OS image; and packaging for our OS: the options (the framework and Node as a Flatpak runtime or extension shared by our apps, bundled in each app, or provided by the host image to first-party apps), each with size, start time, update story and what it needs from the base system, measured where possible.
- [ ] The owner's choices put to the owner through the inbox, with a recommendation.
- [ ] Built after the choices: a template app and a command that creates one, a doc for the apps' coordinator, and one existing app (the Tasks app) moved onto it as the proof; checked by the coordinator and on main.

## Log

- 2026-12-19T05:39Z started
