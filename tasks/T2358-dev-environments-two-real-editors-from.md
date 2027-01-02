---
id: T2358
title: Dev environments: two real editors, from start to end
status: in-progress
owner: os-coordinator
area: os
created: 2026-12-28
updated: 2027-01-02T07:35Z
blocked: Waits for T3200 (containers from inside an environment); then both editors are tried again with no setting changed
parent: T826
---

## Goal

VS Code and Zed work in an environment as a developer expects: files, terminal, containers, and a server that opens in the browser at localhost.

It waits for the links and the dialog.

## Done when

- [ ] Both are tried in their windows on the test PC: files, terminal, containers
- [x] A server started in the environment opens at localhost in the browser
- [x] What does not work is written down with its cause

## Log

- 2026-12-29T19:01Z blocked: Waits for T2356 and T2357
- 2026-12-31T04:34Z blocked: Waits for T2357. The links (T2356) are on main.
- 2026-12-31T16:25Z started
- 2026-12-31T16:25Z The dialog that links an app is on main since desktop 80 (Apps checked), so nothing here waits for the rest of T2357. Started on the test PC, image 35.
- 2026-12-31T16:38Z Tried VS Code and Zed from Flathub on the test PC, image 35, linked to an environment (Debian).
  - Works in both: the project's files with the link alone, edits saved, a terminal and a build task in the environment once the app's shell leads there.
  - A server started in VS Code's terminal opened in Firefox at localhost:8123.
  - Containers: the environment's engine runs one from outside. Inside the environment and in the linked app there is no Docker or Podman client and no DOCKER_HOST yet (T2939).
  - Does not work, with its cause:
  - The editors' own terminal opens in the app's sandbox, and Zed does not start once linked: the new task for the linked app's shell.
  - VS Code's own dialogs open hidden behind its window: T2968.
  - After Start Again the app comes back behind another window: T2969.
  - Zed's first start ends in the link question, then says "Run the command again", though the person ran none and Zed has closed.
  - The first press on Link did nothing with VS Code and worked with Zed; not explained.
- 2026-12-31T16:38Z checked: A server started in the environment opens at localhost in the browser
- 2026-12-31T16:38Z checked: What does not work is written down with its cause
- 2026-12-31T16:38Z blocked: Waits for T2970 (the editors' own terminal) and T2939 (containers from inside); then both are tried again with no setting changed
- 2027-01-01T07:00Z Tried on the test PC with image 37, VS Code and Zed from Flathub, both linked, no setting changed in either.
  - VS Code: its terminal opens in the environment, in the project's folder. A file made there is in the project and belongs to the person.
  - Zed: starts while linked, opens its project, and its terminals are in the environment.
  - VS Code's Open Folder dialog comes in front with the keyboard (T2968), and Escape gives the keyboard back to VS Code.
  - Left: containers from inside (T2939).
- 2027-01-01T17:23Z The editor from Flatport (com.visualstudio.code), installed from Software and linked to an environment, works from start to end on image 41, x86_64: 14 of 14 (Apps, run 53169426590). Terminal in the environment's folder, a folder opened through the system's dialog, an edit saved, a task run in the environment, the file seen in Files. Not tried: debugging, extensions, arm64.
- 2027-01-02T07:35Z blocked: Waits for T3200 (containers from inside an environment); then both editors are tried again with no setting changed
