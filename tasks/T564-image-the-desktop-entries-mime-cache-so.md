---
id: T564
title: Image: the desktop entries' MIME cache, so that an app's declared file kinds are found
status: queued
owner: coordinator
area: os
created: 2026-12-22
updated: 2026-12-22T18:26Z
---

## Goal

Asked by the desktop coordinator for its T558 (an app declares the kinds of file it opens; the declaration becomes MimeType= in its generated desktop entry, which the image installs as written).

Read on the lab PC (main's dev image, 2026-12-22):

- The MIME database is in the image: /usr/share/mime/mime.cache and globs2 from shared-mime-info, with update-mime-database. A file's kind can be read from its name.
- The desktop entries' MIME cache is not: there is no /usr/share/applications/mimeinfo.cache and no update-desktop-database in the image.
- Tried: with a desktop entry that declares MimeType= and no cache beside it, GIO finds no app for the kind ('No default applications', none registered). With a cache file naming the kind, it finds the app. So standard callers (GIO, and through it the file portal) see an app's kinds only through that cache.
- The same gap for installed Flatpak apps: Flatpak's trigger for it is in the image (/usr/share/flatpak/triggers/desktop-database.trigger) and calls a tool that is not there, so an installed app's kinds are not found either.

What to build: the tool in the image (desktop-file-utils, if freedesktop-sdk has it; else an element), the cache built over /usr/share/applications when the image is built, in a way that gives the same bytes every build, and a check that an installed Flatpak app's kinds are found after its install.

Not part of this: who opens a kind by default (a design note of the desktop's, to come).

## Done when

- [ ] update-desktop-database is in the image; where it comes from is written down
- [ ] The image's own entries have their cache, built with the image, the same bytes in two builds
- [ ] An image test: an entry of ours that declares a kind is found for it by GIO
- [ ] An image test: after a Flatpak app is installed for a person, its declared kind is found
