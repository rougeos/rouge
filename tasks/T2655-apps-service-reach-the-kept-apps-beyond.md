---
id: T2655
title: Apps service: reach the kept apps beyond the first 200
status: queued
owner: os-coordinator
area: os
created: 2026-12-29
updated: 2026-12-29T20:47Z
---

## Goal

The apps service lists at most 200 removed apps whose data is kept, and says how many more there are.

An app that shows them needs a way to reach the rest.

## Done when

- [ ] With 201 kept apps, every one can be reached through the service
- [ ] Agreed with the apps' and the desktop's coordinators before it is built

## Log

- 2026-12-29T20:32Z Apps: pages in the order of the app ids are fine, with a way to tell that the list changed between two pages. If one of 201 goes away after the first page, the last must still be reached, or the reader be told to begin again.
- 2026-12-29T20:47Z From the desktop, with it: a mark in List and Watch that also changes when an app is put back with the flatpak command, or when a kept app's folder is deleted.
  - Opening or copying a kept app's data takes 'only if it is still this install', as Remove does. Files checks again after it has opened the source (T1865), so this is a second lock.
