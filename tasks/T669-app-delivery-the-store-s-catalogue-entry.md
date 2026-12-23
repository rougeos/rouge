---
id: T669
title: App delivery: the store's catalogue entry and icons, written when an app is published
status: queued
owner: coordinator
area: os
created: 2026-12-23
updated: 2026-12-23T08:37Z
---

## Goal

A store that reads our source's catalogue must show each app's name, icon and description. Today it would show none.

Found by the packaging work (T656) with the image's own Flatpak: installing and opening an app do not need it, so it waits behind them.

Flatpak reads the catalogue from files/share/app-info in the app: a compressed entry, and PNG icons at 64 and 128 pixels. The packaging command hands over the metainfo and an SVG icon; the entry also carries the release's version and date, which only publishing knows.

So the publishing step (T245) composes the entry from the metainfo and the SVG. Needed before the first store page (T508).

## Done when

- [ ] The publishing step writes the catalogue entry and the 64 and 128 pixel icons from the app's metainfo and SVG, with the release's version and date
- [ ] The tool that turns the SVG into PNG is an element at build time only, not in the image
- [ ] The same input gives the same bytes
- [ ] A test reads the catalogue of a test source with the image's own Flatpak and finds the name, the description and both icons

## Log

- 2026-12-23T07:22Z Coordinator: appstreamcli's url-homepage-missing is the one warning allowed, by name, until there is a public site (asked by T656)
- 2026-12-23T08:01Z OS coordinator: for the store's rules, from T661: an app id that begins another author's id (com.x.App and com.x.App.Extra) may own bus names under it, so the store refuses one unless both are the same author's
- 2026-12-23T08:37Z OS coordinator, from T245's runs: when a source's list is signed only with a withdrawn key, 'flatpak update' warns, says 'Nothing to update' and ends with 0. The update is refused, as it should be, but the exit status does not say so.
  - So the store and the updater must check that the list was accepted, and say 'could not check for updates' and not 'up to date'
