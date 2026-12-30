---
id: T2783
title: Web engine: the image brings what shuts its pages in
status: in-progress
owner: os-coordinator
area: os
created: 2026-12-30
updated: 2026-12-30T11:24Z
parent: T2732
---

## Goal

A page in the browser runs in a small sandbox of its own, inside the app's. If a page breaks into the program that draws it, it still reaches nothing of the person's.

The framework's half is ready (T2732). The image has to bring a small helper program, zypak, and the engine's folder and launcher in the form the framework expects. The framework's half alone would show no page, so this comes first or in the same image.

With it, the condition goes that nobody signs in to an account in Cosmos.

## Done when

- [ ] The helper is built from source at its pinned commit for both processors, with its licence texts, and passes the library check
- [ ] The web engine's extension holds the engine and the helper in a folder of their own for each version, so that an update under an open app never mixes files
- [ ] The launcher starts the engine through the helper, and a package without it shows no page and says why
- [ ] On the image, a test with an installed app shows that a page is shut in: no files of the person, no network of its own, no other process, and it is red when the helper is missing or runs pages open
- [ ] Cosmos opens a page on an image with 16 KiB memory pages with all of this in

## Log

- 2026-12-30T11:21Z Taken from the desktop's coordinator, with what the image has to bring. The trials use the framework's branch; it goes on main only after the outside readings and with the framework's build.
- 2026-12-30T11:21Z started
- 2026-12-30T11:24Z Read the framework's side. Writing the helper's element and the engine's new layout; short trials on hosted runners first.
