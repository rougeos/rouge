---
id: T2935
title: Pictures: one store of thumbnails, for Files and for wallpapers
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-31
updated: 2026-12-31T11:09Z
---

## Goal

The owner on the Wallpaper page of Settings (T372), 2026-12-31:

"Yes cache thumbnails."

The plan is `kit/docs/proposals/wallpaper-thumbnails.md` on the branch of T372. Files' store of thumbnails and its queue move into the library, and each app keeps a file of its own.

With 35 photos, the page's pictures were all there after about 1 s; from thumbnails, after 0.05 s. That was measured on a busy Mac, so it is rough.

## Done when

- [ ] Files keeps its thumbnails through the shared store, with nothing changed for a person, and Apps has agreed to the move
- [ ] The Wallpaper page opens from kept thumbnails, measured against today
- [ ] A picture that changed, or a screen of another scale, gets a new thumbnail; the oldest go first when the store is full
