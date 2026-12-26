---
id: T1651
title: Tasks and tools/task: add web preview kind for branding design rounds
status: done
owner: t1651-web-preview
area: kit
created: 2026-12-26
updated: 2026-12-26T14:14Z
---

## Goal

Add a third preview kind, web <branch>: <route> (for example preview: web branding/t1645-home: /), alongside canvas and page in tools/task, specs/14-task-board.md, kit/apps/tasks/src/preview.ts and previewButton.tsx.

Blocks branding design rounds (T1645, T1649) where the owner asked (2026-12-26) for one-click launch from their Tasks inbox into a dedicated local preview window in the right worktree that stops its local dev server on close, matching how desktop component previews work.

When preview is web <branch>: <route>, Open Preview should spawn web/dev/preview-mac --task ID and read the same build/preview/<ID>/status.json states as canvas. tools/task preview ID --branch <branch> --route <route> (with checked branch and route path) should write it, and tools/task thread iteration should not require canvas commits on a web preview.

## Done when

- [x] tools/task preview and validate support web <branch>: <route> with checked branch and route syntax
- [x] tools/task thread iteration works on a web preview without checking kit/apps/canvas/src commits
- [x] kit/apps/tasks Open Preview spawns web/dev/preview-mac --task ID and tracks build/preview/<ID>/status.json
- [x] Unit tests in tools/task_test.py and kit/apps/tasks pass and land on main

## Log

- 2026-12-26T12:56Z assigned: t1651-web-preview
- 2026-12-26T12:58Z started
- 2026-12-26T13:03Z Pushed 3d0d9fbcc on kit/t1651-web-preview. Passing on the Mac: tools/task_test.py 65, apps/tasks node tests 57.
  - 19 faults put back one at a time, each turned its test red.
  - Type check running as hosted job gh-51951650954.
- 2026-12-26T13:05Z Hosted job gh-51951650954: typecheck OK, apps/tasks 57 pass, 0 fail, 0 skipped.
  - Ready to land: kit/t1651-web-preview at 3d0d9fbcc. Not seen drawn; no web/dev/preview-mac yet (T1650).
- 2026-12-26T13:05Z checked: tools/task preview and validate support web <branch>: <route> with checked branch and route syntax
- 2026-12-26T13:05Z checked: tools/task thread iteration works on a web preview without checking kit/apps/canvas/src commits
- 2026-12-26T13:05Z checked: kit/apps/tasks Open Preview spawns web/dev/preview-mac --task ID and tracks build/preview/<ID>/status.json
- 2026-12-26T13:09Z a9b735c06: website in one word, shorter building line, comment back on parsePreview.
  - Canvas entry drawn off-screen, web state looked at in light and dark. tsc -p kit passed, apps/tasks 57 pass.
- 2026-12-26T14:14Z checked: Unit tests in tools/task_test.py and kit/apps/tasks pass and land on main
- 2026-12-26T14:14Z done

## Result

On main in 49a01ff0a: a website preview opens from its task with one press, beside the canvas previews; the whole runs 51953988217 (kit) and 51949990269 (desktop) read job by job.
