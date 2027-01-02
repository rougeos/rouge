---
id: T3219
title: Settings: Appearance, with the theme, the accent and the wallpaper
status: in-progress
owner: apps-coordinator
area: apps
created: 2027-01-02
updated: 2027-01-02T10:08Z
parent: T3217
---

## Goal

The Appearance area of the approved Settings (T372): the tabs Theme and Wallpaper, with what works in the system today.

The tab Dock & Windows follows after the owner's word on T3184.

Left out until there is a system for it: a lock screen with a picture of its own, and the collections of photos, whose license is not settled (T2788).

## Done when

- [ ] Light, dark and automatic, the accent color and the wallpaper are changed from the page, and the desktop and open apps follow at once
- [ ] A change made elsewhere shows on the page at once, and a refused one goes back and says so
- [ ] What cannot be read is not shown as off or as a default
- [ ] Tested on both processors, and seen on an installed image

## Log

- 2027-01-02T09:20Z blocked: Waiting for the list of areas and the tabs from T3218, a matter of hours
- 2027-01-02T09:34Z unblocked: The frame's list of areas and tabs is pushed (kit/t3218-settings-frame, 9b82c51a5d)
- 2027-01-02T09:34Z started
- 2027-01-02T09:38Z Read the approved design and the system's sources. No system behind: lock screen picture, own picture (no file dialog for one file), photo collections, scroll bars, translucency. Offered pictures: gradient and the five that ship with setup.
- 2027-01-02T09:47Z Appearance built on kit/t3219-appearance: Theme and Wallpaper tabs; Settings' 193 node tests and types pass; pictures compared with the design. Window checks next, as hosted jobs.
- 2027-01-02T10:08Z Hosted window checks: arm64 passed (185 checks, run 53281027783); the four pictures from the real window look as approved (run 53281904177). x86_64 is running.
