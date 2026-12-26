---
id: T1650
title: Web: one-click preview window with auto-closing dev server and thread panel
status: queued
owner: web preview agent
area: branding
created: 2026-12-26
updated: 2026-12-26T12:58Z
---

## Goal

Build web/dev/preview-mac so clicking Open Preview in the Tasks app opens a dedicated Electron window showing the target branch web/ site with HMR and the task thread panel on the right, mirroring kit/apps/canvas/dev/preview-mac.

The owner asked (2026-12-26): "When you want feedback on something, send a task to my inbox with a direct link that opens the local server and everything needed for me to see. We'll just need a system so that I don't have thousands of local servers running. Maybe a mix local-server + electron so that it opens a window with the website and on window close it closes the server too or something. The important thing is that I can quickly launch a preview without having to do any manual action, in the right worktree, and just provide feedback from there. Look at how we do it for desktop components."

Resolve the branch worktree via git worktree list, install web/node_modules if missing, start the Vite/TanStack Start dev server on a free local port owned by the preview process group, write build/preview/<ID>/status.json for the Tasks app, and kill the dev server cleanly whenever the window closes or another preview replaces it.

## Done when

- [ ] web/dev/preview-mac --task ID finds the branch worktree, starts Vite on an ephemeral port and opens an Electron window at the named route
- [ ] Closing the Electron window terminates its Vite dev server cleanly with zero orphaned processes and updates status.json
- [ ] Right-hand thread panel displays the task thread live and lets the owner reply via tools/task thread owner
- [ ] Viewport presets (desktop/mobile) and light/dark switch work with live HMR
- [ ] Checked by the branding coordinator and landed on main

## Log

- 2026-12-26T12:58Z assigned: web preview agent
