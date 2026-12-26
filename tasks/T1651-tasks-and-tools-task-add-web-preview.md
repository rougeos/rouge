---
id: T1651
title: Tasks and tools/task: add web preview kind for branding design rounds
status: queued
owner: unassigned
area: kit
created: 2026-12-26
updated: 2026-12-26T12:54Z
---

## Goal

Add a third preview kind, web <branch>: <route> (for example preview: web branding/t1645-home: /), alongside canvas and page in tools/task, specs/14-task-board.md, kit/apps/tasks/src/preview.ts and previewButton.tsx.

Blocks branding design rounds (T1645, T1649) where the owner asked (2026-12-26) for one-click launch from their Tasks inbox into a dedicated local preview window in the right worktree that stops its local dev server on close, matching how desktop component previews work.

When preview is web <branch>: <route>, Open Preview should spawn web/dev/preview-mac --task ID and read the same build/preview/<ID>/status.json states as canvas. tools/task preview ID --branch <branch> --route <route> (with checked branch and route path) should write it, and tools/task thread iteration should not require canvas commits on a web preview.

## Done when

- [ ] tools/task preview and validate support web <branch>: <route> with checked branch and route syntax
- [ ] tools/task thread iteration works on a web preview without checking kit/apps/canvas/src commits
- [ ] kit/apps/tasks Open Preview spawns web/dev/preview-mac --task ID and tracks build/preview/<ID>/status.json
- [ ] Unit tests in tools/task_test.py and kit/apps/tasks pass and land on main
