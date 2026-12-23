---
id: T1017
title: Preview — Include the confined picture helper in the shared Flatpak extension
status: queued
owner: coordinator
area: os
created: 2026-12-23
updated: 2026-12-23T22:30Z
parent: T245
---

## Goal

T1014 found that Preview inside a Flatpak cannot read even one PNG. Kit needs a fixed path to the T675 helper and its image decoders in the extension built for T245.

Start with images. Keep the PDF programs a separate decision as recorded in T701. The reader must work without granting Preview access to a folder.

## Done when

- [ ] Agree on a fixed path with Kit and verify that the shared extension carries the helper and its image decoders on both architectures. Record the added size.
- [ ] Check a confined read from a generated image on the full platform with Kit. Record what was tested in T701, separately from a disposable runtime and the document access trial.

## Log

- 2026-12-23T22:30Z From T1016: Kit's one call for pictures is the only thing that starts the extension's helper, at /app/lib/kit/libexec/rouge/picture-helper with its decoders beside it. Nothing else is needed from the extension for pictures.
