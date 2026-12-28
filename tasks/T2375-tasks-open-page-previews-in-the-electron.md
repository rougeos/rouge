---
id: T2375
title: Tasks: open page previews in the Electron web preview window
status: in-progress
owner: t2375-open-page
area: kit
created: 2026-12-28
updated: 2026-12-28T16:08Z
blocked: Waits for the owner: a press on Open Page in the Tasks app, to see that the preview window opens. Everything is on main.
---

## Goal

Owner, 2026-12-28: "The open page system should instead use the electron system that was built for web previews."

Right now preview: page opens the URL in the default browser via open, without the side-by-side task thread panel.

Update kit/apps/tasks/src/preview.ts and web/dev/preview-mac (plus web/dev/preview-app/main.mjs) so clicking Open Page launches the dedicated Electron web preview window pointed at the URL from build/preview/targets.json, with the live Task Thread sidebar beside it and without spawning a rouge/web Vite dev server.

## Done when

- [ ] preview: page tasks open in the dedicated Electron web preview window with the live Task Thread sidebar.
- [x] The URL from build/preview/targets.json loads directly in the Electron preview webview (no rouge worktree or Vite spawn required) and status.json lifecycle works as for web previews.
- [ ] Tests pass and changes are landed on main.

## Log

- 2026-12-28T11:45Z Owner, 2026-12-28 (follow-up): "(This way it closes the dev server automatically after)."
  - So for local/external web repos (e.g. flatport/catalog/website), the Electron preview launcher should own the dev server lifecycle (start on open, auto-close on window close/exit) just like web previews, rather than leaving an external dev server or tunnel running.
- 2026-12-28T11:57Z started: Lead assigned the web preview launcher to Branding. Kit will wire the Tasks button and land the combined work. Keeping the existing launch command for both kinds of preview.
- 2026-12-28T11:58Z Flatpak confirmed its project has a local Vite executable and uses the root route. Reusing the preview process supervisor with a private devServer directory and optional route. Existing HTTPS targets open directly.
  - Kit has the status contract for wiring page previews to the launcher.
- 2026-12-28T12:01Z The launcher resolves page previews from the private store, skips the web worktree and dependency installation, and compares a target fingerprint before reusing an open window. The task and status records contain no private address or project path.
- 2026-12-28T12:02Z Electron now opens hosted targets without a server. Local projects start Vite under the same supervisor as web previews. Both share the production shell, the task thread and sandboxed guest. Checking the lifecycle off screen with an isolated task and project.
- 2026-12-28T12:04Z Off-screen Electron passed a live thread and isolated guest check on a temporary board. Reopening reused the same PID. Changing the project route replaced it. Native window close, --close and SIGKILL all reaped the server group, including a worker that ignored SIGTERM.
- 2026-12-28T12:04Z Also opened a temporary project with a real Vite binary, then an ordinary branch preview of the existing website, in the same off-screen test. Each loaded its guest and thread with Node unavailable in the guest. The website worktree stayed clean.
- 2026-12-28T12:06Z A hosted-page check served a fixture inside the guest session and saw the exact HTTPS request, including its query. Electron opened the page and thread with no Vite process or web dependency install. Added an off-screen regression script and documented both private target forms.
- 2026-12-28T12:06Z checked: The URL from build/preview/targets.json loads directly in the Electron preview webview (no rouge worktree or Vite spawn required) and status.json lifecycle works as for web previews.
- 2026-12-28T12:06Z The launcher is in signed local commit 56ef9d8ae on branding/t2375-launcher. Run node web/dev/test-page-preview.mjs for the off-screen checks.
  - Kit owns the remaining Tasks button, status display, documentation for that button, verification from Tasks and landing. Page previews call the same launcher with --task ID. The status branch is @page and the route is /.
- 2026-12-28T12:06Z assigned: kit-coordinator
- 2026-12-28T12:13Z assigned: t2375-open-page
- 2026-12-28T12:13Z started
- 2026-12-28T12:17Z Kit half on kit/t2375-open-page: the Tasks button starts web/dev/preview-mac for a page and reads its status like a website's. Node tests 12/12, six put-back faults each red; tools/task_test.py 72 OK. Pushed for the arm64 run.
- 2026-12-28T12:36Z arm64 run 52293169055 on 9bde24216 passed, the three new page tests among them. Ready for the coordinator.
- 2026-12-28T12:47Z Done, to be landed: kit/t2375-open-page at 696d03572. A claude.ai page opens in the browser, any other in the preview window. Tasks node tests 65/65, task_test 72 OK. Left: landing and the Tasks app swap.
- 2026-12-28T12:48Z On main: af992b496. Left: the Tasks app that runs on this machine is started again from main, at a quiet moment; then the flatpak coordinator is told.
- 2026-12-28T14:28Z Kit coordinator: on main and in the owner's Tasks app. It waits for the owner to press Open Page once; nobody works on it until then.
- 2026-12-28T16:08Z blocked: Waits for the owner: a press on Open Page in the Tasks app, to see that the preview window opens. Everything is on main.
