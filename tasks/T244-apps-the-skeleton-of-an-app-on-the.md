---
id: T244
title: Apps: the skeleton of an app on the framework, and how it is packaged for our OS (proposal first)
status: in-progress
owner: app skeleton agent
area: kit
created: 2026-12-19
updated: 2026-12-19T05:48Z
---

## Goal

Brick 4 of the desktop part's plan, the piece with no task yet: the written path for an app that does not live in kit/apps. The apps' coordinator, on its first day, needs to know how an app on the framework is created, laid out, built, run while developing (on macOS and on our OS), tested, and packaged for our OS. Spec 13 says packaging is not designed ('a Node app as a Flatpak', spec 03: every app the user installs is a Flatpak, D21). This task is the proposal, with the options and their costs measured where they can be, and the questions that are the owner's put to the owner; then the skeleton itself (a template app and the command that makes one), once the proposal is agreed.

## Done when

- [x] A proposal read by the coordinator: where an app lives (in this repository or its own), its layout and declaration (id, name, icon, windows), the commands to create, run, check and build it; how it runs while developing on macOS and inside our OS image; and packaging for our OS: the options (the framework and Node as a Flatpak runtime or extension shared by our apps, bundled in each app, or provided by the host image to first-party apps), each with size, start time, update story and what it needs from the base system, measured where possible.
- [ ] The owner's choices put to the owner through the inbox, with a recommendation.
- [ ] Built after the choices: a template app and a command that creates one, a doc for the apps' coordinator, and one existing app (the Tasks app) moved onto it as the proof; checked by the coordinator and on main.

## Log

- 2026-12-19T05:39Z started
- 2026-12-19T05:43Z Read the specs (03, 13, 15-17), kit docs and the CLI; measured sizes from existing builds under build/ (Node 26.15 arm64, the arm64 native module, the Tasks bundle, the fonts); read Flatpak's docs and source for extensions, BaseApps, host-os and reserved paths, and freedesktop-sdk's flatpak_image elements
- 2026-12-19T05:46Z Proposal pushed to kit/t244 (kit/docs/proposals/app-skeleton.md); measuring Node stripped and its start on the remote machine
- 2026-12-19T05:47Z Measured on the remote machine: Node 26.15 arm64 stripped 117.4 MB (26.8 MB xz, 41.8 MB gzip) against 153.2 MB; node -e 0 in 8 to 11 ms either way; bubblewrap could not run in the container (no user namespaces), so the sandbox's start cost is left to the experiment. Proposal complete on kit/t244 at 37f9205b: recommendation (d) system apps and the shell in the image, (a) a Flatpak runtime of ours for other first-party apps; four questions for the owner in section 7, for the coordinator to put in the inbox
- 2026-12-19T05:48Z The proposal is written (kit/docs/proposals/app-skeleton.md on kit/t244, read by the coordinator): first-party apps in a top-level apps/ folder of this repository sharing one workspace with the framework; the shell's pieces, Files, Settings and the app store as elements of the image, not Flatpaks; every other first-party app a small Flatpak on a Flatpak runtime of ours holding Node, the native module and the fonts (about 195 MB on disk, 45 to 70 MB to download; an app's bundle a third of a megabyte). Measured: the sizes; not measured: start time in the sandbox, and several facts about Flatpak marked as assumed, with an experiment that would check them. Two of the owner's questions land on the base system (a runtime, a remote, signing; unsandboxed system apps), so its coordinator is asked first; the question about reasons in the permission dialog is passed to it.
- 2026-12-19T05:48Z checked: A proposal read by the coordinator: where an app lives (in this repository or its own), its layout and declaration (id, name, icon, windows), the commands to create, run, check and build it; how it runs while developing on macOS and inside our OS image; and packaging for our OS: the options (the framework and Node as a Flatpak runtime or extension shared by our apps, bundled in each app, or provided by the host image to first-party apps), each with size, start time, update story and what it needs from the base system, measured where possible.
