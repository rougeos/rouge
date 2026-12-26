---
id: T1650
title: Web: one-click preview window with auto-closing dev server and thread panel
status: done
owner: web preview agent
area: branding
created: 2026-12-26
updated: 2026-12-26T13:18Z
---

## Goal

Build web/dev/preview-mac so clicking Open Preview in the Tasks app opens a dedicated Electron window showing the target branch web/ site with HMR and the task thread panel on the right, mirroring kit/apps/canvas/dev/preview-mac.

The owner asked (2026-12-26): "When you want feedback on something, send a task to my inbox with a direct link that opens the local server and everything needed for me to see. We'll just need a system so that I don't have thousands of local servers running. Maybe a mix local-server + electron so that it opens a window with the website and on window close it closes the server too or something. The important thing is that I can quickly launch a preview without having to do any manual action, in the right worktree, and just provide feedback from there. Look at how we do it for desktop components."

Resolve the branch worktree via git worktree list, install web/node_modules if missing, start the Vite/TanStack Start dev server on a free local port owned by the preview process group, write build/preview/<ID>/status.json for the Tasks app, and kill the dev server cleanly whenever the window closes or another preview replaces it.

## Done when

- [x] web/dev/preview-mac --task ID finds the branch worktree, starts Vite on an ephemeral port and opens an Electron window at the named route
- [x] Closing the Electron window terminates its Vite dev server cleanly with zero orphaned processes and updates status.json
- [x] Right-hand thread panel displays the task thread live and lets the owner reply via tools/task thread owner
- [x] Viewport presets (desktop/mobile) and light/dark switch work with live HMR
- [x] Checked by the branding coordinator and landed on main

## Log

- 2026-12-26T12:58Z assigned: web preview agent
- 2026-12-26T12:58Z started
- 2026-12-26T13:13Z checked: web/dev/preview-mac --task ID finds the branch worktree, starts Vite on an ephemeral port and opens an Electron window at the named route
- 2026-12-26T13:13Z checked: Closing the Electron window terminates its Vite dev server cleanly with zero orphaned processes and updates status.json
- 2026-12-26T13:13Z checked: Right-hand thread panel displays the task thread live and lets the owner reply via tools/task thread owner
- 2026-12-26T13:13Z checked: Viewport presets (desktop/mobile) and light/dark switch work with live HMR
- 2026-12-26T13:13Z Implemented web/dev/preview-mac and web/dev/preview-app on branding/t1650-web-preview (9cb65e9eb).
  - Electron 45.8.2 runtime installs once into build/web-preview-runtime with electron_config_cache in build/electron-cache and userData in build/preview/electron-userdata/<ID>.
  - vite-runner.mjs supervises Vite in its own process group with stdin EOF + ppid polling so both normal close and SIGKILL of Electron terminate Vite/workerd cleanly with 0 orphans.
  - Automated suite web/dev/test-preview-lifecycle.mjs passed all unit, process-group SIGTERM/SIGKILL, E2E preview-mac + hidden BrowserWindow UI (viewport presets, light/dark nativeTheme propagation, live thread panel), and Mac hygiene checks.
  - Verified web/package.json untouched, web typecheck & build green, and root lock-check green.
- 2026-12-26T13:15Z CI web.yml run 51952730726 passed in 25s on branding/t1650-web-preview (9cb65e9eb); ready for branding-coordinator review and landing.
- 2026-12-26T13:18Z checked: Checked by the branding coordinator and landed on main
- 2026-12-26T13:18Z Coordinator reviewed branding/t1650-web-preview (9cb65e9eb), cherry-picked to main (5eb6b6016), and independently verified from main:
  - node web/dev/test-preview-lifecycle.mjs: ALL PASS (unit, vite-runner SIGTERM+SIGKILL, preview-mac E2E normal close+SIGKILL, Mac hygiene zero writes outside build/)
  - cd web && npm run check:tokens && npm run typecheck && npm run build: PASS
  - node kit/tests/tools/lock-check.mjs: PASS (31 workspace packages intact)
- 2026-12-26T13:18Z done

## Result

Landed on main in 5eb6b6016: web/dev/preview-mac and isolated Electron 45 preview host under web/dev/preview-app/ with auto-closing Vite process group on close and SIGKILL, desktop/mobile viewport toggles, light/dark switching, live Task Thread panel, and verified Mac cache hygiene inside build/.
