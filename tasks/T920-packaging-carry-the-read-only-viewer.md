---
id: T920
title: Packaging — Carry the read-only viewer declaration into desktop entries
status: done
owner: t656-app-package
area: kit
created: 2026-12-23
updated: 2026-12-23T18:08Z
parent: T625
---

## Goal

Preview must declare read-only opening from its first package (D239). The declaration in kit/docs/proposals/open-file.md currently stops the package command before it writes an entry.

To reproduce, add "opens": ["image/png"] and "opensReadOnly": true to the kit section of a windowed sample. Run kit-react package with the framework descriptor. Repeat with --id org.example.PreviewTrial.

At T883 commit 649ad75fa the command reports “kit.opensReadOnly is not a field of the declaration” for both IDs on both targets. Apps used a generated viewer declaration and framework descriptor.

T844 covers the installed grants. This task covers writing the declaration that both opening routes read.

## Done when

- [x] A viewer with opens and opensReadOnly set to true produces X-Rouge-OpensReadOnly=true through package and service-files. Check the shipped and trial IDs, accepted kinds and file arguments.
- [x] Keep existing editors unchanged. Check invalid declarations against the documented contract, update the app guide and tell Apps and OS which commit to try with T103 and T844.

## Log

- 2026-12-23T16:53Z started
- 2026-12-23T16:54Z The declaration takes opensReadOnly, and both kit-react package and kit-react service-files write X-Rouge-OpensReadOnly=true: bd57a22c2 on kit/t920-read-only-viewer, from main.
  - Held to the contract in open-file.md: true or false only, refused for an app with no window, and it needs no kinds.
  - The command-line package's 68 tests pass on macOS. A sample viewer, packaged with the real command for both targets and both ids, has the line each time, and the image's own check of entries finds no fault in it.
  - Not done here: that such an app gets its files for reading alone (T625, T844).
  - The same tests run on Linux now.
- 2026-12-23T16:56Z service-files refuses a field it does not know, with the same words as package: 8f3993c91. The coordinator asked for it.
  - All 10 declarations on main pass. 69 of 69 tests pass on macOS. The Linux run is started again on this head; the one before it was stopped.
- 2026-12-23T16:57Z checked: A viewer with opens and opensReadOnly set to true produces X-Rouge-OpensReadOnly=true through package and service-files. Check the shipped and trial IDs, accepted kinds and file arguments.
- 2026-12-23T16:57Z checked: Keep existing editors unchanged. Check invalid declarations against the documented contract, update the app guide and tell Apps and OS which commit to try with T103 and T844.
- 2026-12-23T16:57Z Linux too: 69 of 69 tests pass on 8f3993c91 (gh-51387829855). Ready to land; nothing more to do here.
  - Not tried: a package installed on the image, and a viewer that is given a file.
- 2026-12-23T18:08Z done

## Result

On main in d526a1ebd. An app that only shows files says so in its package, and an unknown field there is refused.
