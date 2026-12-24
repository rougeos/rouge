---
id: T1017
title: Preview — Include the confined picture helper in the shared Flatpak extension
status: queued
owner: coordinator
area: os
created: 2026-12-23
updated: 2026-12-24T11:46Z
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
- 2026-12-23T23:45Z Written on base/desktop-pin5 (T1110), not pushed and not run on an image yet.
  - The extension carries the helper and its decoders at the agreed path, the image's own files. The PDF decoder is left out until Poppler's two programs come (T701).
  - The build stops if a decoder links a library that is neither in the stock platform's list nor brought by one that is. It prints the added size.
  - DL1 starts it from inside the TEST app with the framework's own command: a JPEG, a PNG, and a refusal without a sandbox of its own. The platform there is a stand-in, with the stock platform's own flatpak-spawn.
  - The image test runs on x86_64 alone; on aarch64 the build is what is checked.
- 2026-12-24T11:46Z Apps T1419 decoded a real JPEG and PNG with the saved Preview bundle, image helper and native module in a fresh arm64 TEST account on 51564225700. Pixel hashes matched and each image was released.
  - This headless process used the image directly, outside Flatpak. A confined read through /app/lib/kit/libexec/rouge/picture-helper and flatpak-spawn on the stock Platform still needs verification. T1422 prepares Preview for the matching extension.
