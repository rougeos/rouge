---
id: T2821
title: Tabs: what a browser needs, with page icons and many tabs
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-30
updated: 2026-12-30T23:15Z
parent: T2814
---

## Goal

The shared tabs control is made with Terminal first. Cosmos has more tabs, and shows the page's own icon in each.

From Apps, 2026-12-30: this is for tabs across the top. Tabs in the sidebar wait for the review of T2058, and also need to scroll up and down apart from the sideways gesture that changes the profile (T2061).

It starts once the owner has settled the look on T2814.

## Done when

- [ ] A tab takes the page's own icon as a picture, and shows a plain icon while there is none or it cannot be read
- [ ] A title or an icon that changes keeps its tab: nothing moves, and the keyboard's place stays
- [ ] With 150 tabs, adding, closing and choosing one stay smooth, measured, and the selected tab is brought into view however it was chosen
