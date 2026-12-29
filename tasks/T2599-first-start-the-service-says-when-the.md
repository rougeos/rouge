---
id: T2599
title: First start: the service says when the store made the package itself, so that the dialog names no maker who did not
status: in-progress
owner: first-start-label
area: os
created: 2026-12-29
updated: 2026-12-29T11:24Z
---

## Goal

The first-start dialog says "Publisher confirmed" for every app from our own store. For most of them the store made the package, and the app's maker had no part in it.

Decided by the lead coordinator, 2026-12-29: never "Publisher confirmed" unless the maker verified it; "Packaged by Flatport" for the packages that the store made. The switches stay as D443 has them.

The dialog is the desktop's (T2598). The base has to tell it which of the two an app is, with one optional word, `is_packaged_by_source`, in what the services say about an app and in the question.

## Done when

- [ ] For an app of a store that the image confirms as a whole, the word is true without the maker's own mark in the store's list, and false with it; the maker's address comes with the mark
- [ ] It is left out where the list could not be read, and for apps of other stores
- [ ] Who counts as confirmed, and where the switches start, is as before

## Log

- 2026-12-29T11:24Z started
