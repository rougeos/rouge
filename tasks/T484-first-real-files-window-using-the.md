---
id: T484
title: First real Files window using the existing prototype design
status: in-progress
owner: Files window agent
area: apps
created: 2026-12-22
updated: 2026-12-22T13:22Z
parent: T117
---

## Goal

Begin the real app in apps/files using Kit. Reuse the Files design for browsing Home without writes. Give the owner a focused preview with fixture data before visual verification.

## Done when

- [ ] A focused preview is available with Home, all entries and opening subfolders. The owner approves the design.
- [ ] A real read-only listing uses the folder cache. Verify the window from the workspace after design approval.

## Log

- 2026-12-22T13:20Z started: Reviewing the prototype, design round and app structure before making the focused Files entry.
- 2026-12-22T13:21Z The focused window keeps the unified layout, joined navigation and table. The cache supplies names and kinds without a separate metadata read for each row.
- 2026-12-22T13:22Z Scaffolded io.rouge.Files with the Kit template. The window uses a cache subscription, hints on first selection, keeps search and selection per visit and limits the Mac preview to fixtures.
