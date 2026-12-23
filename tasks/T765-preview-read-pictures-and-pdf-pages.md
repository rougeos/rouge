---
id: T765
title: Preview — Read pictures and PDF pages through the Kit decoder interface
status: in-progress
owner: Preview window agent
area: apps
created: 2026-12-23
updated: 2026-12-23T11:26Z
parent: T103
---

## Goal

Use Kit T681 in the Preview controller after the T738 document source. Replace the sample interface with the actual shared result types and default reader. Retain deterministic tests that supply a controlled reader.

Keep the original untouched and release handles and decoded pictures at the right time. An app running low on picture memory must not imply that the document is damaged. Keep the design round, actual decoder in the image and Flatpak support separate.

## Done when

- [ ] Use the Kit result, format list and reader. Verify a real call in an environment without the helper, with no fallback decoder. Keep the T738 source and T710 page behavior intact.
- [ ] Cover noRoom and cancellation while changing pages. Release only owned resources, never show stale content, and avoid an unbounded retry loop. Report remaining platform gaps.
- [ ] Review the app changes, workspace lock and tests, then land after T681 and T738 with both Linux architectures green.

## Log

- 2026-12-23T11:26Z started: Checking T738 and Kit T681’s actual picture interface and aligning error handling with Files. Keeping the integration separate from the sample and image.
