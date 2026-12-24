---
id: T1147
title: Updates: a new font is not found, an old cache hides it
status: in-progress
owner: t576-default-apps
area: os
created: 2026-12-24
updated: 2026-12-24T01:16Z
parent: T373
---

## Goal

After an update that brings a new font, programs do not find it. On the lab PC, updated on 2026-12-24, neither Inter nor Fira Code exists for any program that is not ours, though both are installed for everyone.

fontconfig keeps a cache in each person's folder and trusts it as long as the font folder's date is the same. In our image every folder carries one fixed date, so the date never changes. The image's own cache is right, but the person's older one wins.

With an empty cache folder both fonts are found at once. A fresh account never shows the fault, so no test of ours sees it. A font taken out of the image would be the other half: a cache that names a file that is gone.

## Done when

- [ ] A person's old font cache, made under an image with other fonts, does not hide a font of the new image, and does not name one that is gone; the same inside a sandboxed app
- [ ] A test starts with such an old cache and is red without the repair
- [ ] The first call for a font still builds no cache on a fresh account (T373's test F1), and two builds of the image are still the same
- [ ] Other caches that trust a file's or a folder's date are looked for in the image, each with what an update does to it, and those with the same fault are named here
- [ ] Seen on the lab PC after an update: a GTK window draws in the system's font

## Log

- 2026-12-24T01:14Z started
- 2026-12-24T01:16Z Read in the source (fontconfig 2.18.4, freedesktop-sdk's build-oci, our own layer steps):
  - A cache is valid when the folder's date is exactly the one written in it. Among several valid ones the newest file wins, so a person's file always beats the image's. The reading in the goal is right.
  - One exception: a folder and a cache both dated 0 win over everything. That is upstream's rule for systems with no dates. It does not help an app whose runtime cannot read the image's cache format: there a folder dated 0 makes the app's old cache valid for ever.
  - build-oci writes one date on every entry of the layer, whatever the tree has. A date of our own must be put in where we rewrite that layer.
  - fc-cache lowers a folder's date to the build's date when it is later, so dates from content must lie before the build's date.
  - Next: a trial of the ways with the real library.
