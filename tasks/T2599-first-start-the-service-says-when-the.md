---
id: T2599
title: First start: the service says when the store made the package itself, so that the dialog names no maker who did not
status: done
owner: first-start-label
area: os
created: 2026-12-29
updated: 2026-12-29T18:12Z
---

## Goal

The first-start dialog says "Publisher confirmed" for every app from our own store. For most of them the store made the package, and the app's maker had no part in it.

Decided by the lead coordinator, 2026-12-29: never "Publisher confirmed" unless the maker verified it; "Packaged by Flatport" for the packages that the store made. The switches stay as D443 has them.

The dialog is the desktop's (T2598). The base has to tell it which of the two an app is, with one optional word, `is_packaged_by_source`, in what the services say about an app and in the question.

## Done when

- [x] For an app of a store that the image confirms as a whole, the word is true without the maker's own mark in the store's list, and false with it; the maker's address comes with the mark
- [x] It is left out where the list could not be read, and for apps of other stores
- [x] Who counts as confirmed, and where the switches start, is as before

## Log

- 2026-12-29T11:24Z started
- 2026-12-29T12:09Z Both services give the new word, with unit tests for each case; local commit, waiting for the coordinator to read it.
- 2026-12-29T12:09Z checked: For an app of a store that the image confirms as a whole, the word is true without the maker's own mark in the store's list, and false with it; the maker's address comes with the mark
- 2026-12-29T12:09Z checked: It is left out where the list could not be read, and for apps of other stores
- 2026-12-29T12:09Z checked: Who counts as confirmed, and where the switches start, is as before
- 2026-12-29T12:10Z Read, and right. The apps service and the question at an app's first start now say whether the store made the package itself or the app's maker verified it. No switch starts differently for it.
  - It waits for a word from the store's coordinator about its list; then it goes with the next image.
- 2026-12-29T13:50Z Written and checked. It lands as soon as the published list of apps is rebuilt; the rebuild runs today.
- 2026-12-29T13:58Z The published list is rebuilt and clean on both processors. The change is in the twenty-eighth joint branch, and the desktop's coordinator knows the word to read.
- 2026-12-29T15:38Z Built and in image 28, whose full run is going. It closes when that image is on main.
- 2026-12-29T17:18Z Built and in image 28, whose second full run is in its tests. It closes when that image is on main.
- 2026-12-29T18:12Z On main with images 27 and 28 (5388602ded), after a green full run on both architectures.
- 2026-12-29T18:12Z done
