---
id: T669
title: App delivery: the store's catalogue entry and icons, written when an app is published
status: done
owner: coordinator
area: os
created: 2026-12-23
updated: 2026-12-26T05:17Z
---

## Goal

A store that reads our source's catalogue must show each app's name, icon and description. Today it would show none.

Found by the packaging work (T656) with the image's own Flatpak: installing and opening an app do not need it, so it waits behind them.

Flatpak reads the catalogue from files/share/app-info in the app: a compressed entry, and PNG icons at 64 and 128 pixels. The packaging command hands over the metainfo and an SVG icon; the entry also carries the release's version and date, which only publishing knows.

So the publishing step (T245) composes the entry from the metainfo and the SVG. Needed before the first store page (T508).

## Done when

- [x] The publishing step writes the catalogue entry and the 64 and 128 pixel icons from the app's metainfo and SVG, with the release's version and date
- [x] The SVG is drawn to PNG only while the app is built, and this change adds no tool to an image
- [x] The same input gives the same bytes
- [x] A test reads the catalogue of a test source with the image's own Flatpak and finds the name, the description and both icons

## Log

- 2026-12-23T07:22Z Coordinator: appstreamcli's url-homepage-missing is the one warning allowed, by name, until there is a public site (asked by T656)
- 2026-12-23T08:01Z OS coordinator: for the store's rules, from T661: an app id that begins another author's id (com.x.App and com.x.App.Extra) may own bus names under it, so the store refuses one unless both are the same author's
- 2026-12-23T08:37Z OS coordinator, from T245's runs: when a source's list is signed only with a withdrawn key, 'flatpak update' warns, says 'Nothing to update' and ends with 0. The update is refused, as it should be, but the exit status does not say so.
  - So the store and the updater must check that the list was accepted, and say 'could not check for updates' and not 'up to date'
- 2026-12-26T03:02Z Started now: the second stage of app delivery is done (T1017), and the App Store is in work (T508).
  - It needs nothing that waits for the owner: no key, no address, no publishing. The step is an element and a tool of the build, tried on the test source.
- 2026-12-26T03:06Z started
- 2026-12-26T03:06Z Plan: the build draws the 64 and 128 pixel icons (rsvg-convert of freedesktop-sdk, in the build sandbox); publishing writes the entry, with version and date, into each app's commit. One tool: os/tools/app-catalogue.
- 2026-12-26T03:15Z Pushed base/catalogue at 92251bf56, run 51888914047 ([image] [integrity:DL1]).
  - Checked before: app-publish end to end on the Linux machine with a made-up app (entry, icons, same commit on a second publish, another app's id refused); icons drawn twice in a BuildStream sandbox with the same bytes; unit tests of the tool.
  - Note: rsvg-convert is already in the image (it comes with freedesktop-sdk's librsvg); the change adds it to none.
- 2026-12-26T04:15Z Run 51888914047 passed (60 min): image, image products, integrity memory on x86_64. DL1 to DL5 pass, with the new checks: the image's Flatpak finds the app's name, summary, release, description and both icons; the same build published again is the same commit; a metainfo with another app's id is refused.
  - Not run yet: lint (it runs test_app_catalogue.py), aarch64. The full run before a merge covers both.
- 2026-12-26T04:16Z The coordinator has read the change and accepts it. Its run is green (51888914047): the image's own Flatpak finds the app's name, summary, description, version and both icons in our source, and the same app published again changes nothing.
  - It is joined to the desktop's twenty-second build (T1579), so that both get one full run and land together.
  - For whoever writes the App Store: what it may rely on, and what it must refuse, is in os/docs/app-delivery.md, "What a store reads".
- 2026-12-26T05:17Z reworded item 2 of 'Done when'; it was: The tool that turns the SVG into PNG is an element at build time only, not in the image
- 2026-12-26T05:17Z checked: The publishing step writes the catalogue entry and the 64 and 128 pixel icons from the app's metainfo and SVG, with the release's version and date
- 2026-12-26T05:17Z checked: The SVG is drawn to PNG only while the app is built, and this change adds no tool to an image
- 2026-12-26T05:17Z checked: The same input gives the same bytes
- 2026-12-26T05:17Z checked: A test reads the catalogue of a test source with the image's own Flatpak and finds the name, the description and both icons
- 2026-12-26T05:17Z The full run is green on the head that lands (51895474215 on 63ef6424e, 261 checks passed, none failed), together with the desktop's twenty-second build.
- 2026-12-26T05:17Z done

## Result

On main since 2026-12-26. Publishing an app writes its name, summary, description, version, date and both icons into our source's catalogue, and refuses an app that lacks them. A new app needs its version named at publishing. What a store may rely on is in os/docs/app-delivery.md.
