---
id: T920
title: Packaging — Carry the read-only viewer declaration into desktop entries
status: in-progress
owner: t656-app-package
area: kit
created: 2026-12-23
updated: 2026-12-23T16:53Z
parent: T625
---

## Goal

Preview must declare read-only opening from its first package (D239). The declaration in kit/docs/proposals/open-file.md currently stops the package command before it writes an entry.

To reproduce, add "opens": ["image/png"] and "opensReadOnly": true to the kit section of a windowed sample. Run kit-react package with the framework descriptor. Repeat with --id org.example.PreviewTrial.

At T883 commit 649ad75fa the command reports “kit.opensReadOnly is not a field of the declaration” for both IDs on both targets. Apps used a generated viewer declaration and framework descriptor.

T844 covers the installed grants. This task covers writing the declaration that both opening routes read.

## Done when

- [ ] A viewer with opens and opensReadOnly set to true produces X-Rouge-OpensReadOnly=true through package and service-files. Check the shipped and trial IDs, accepted kinds and file arguments.
- [ ] Keep existing editors unchanged. Check invalid declarations against the documented contract, update the app guide and tell Apps and OS which commit to try with T103 and T844.

## Log

- 2026-12-23T16:53Z started
