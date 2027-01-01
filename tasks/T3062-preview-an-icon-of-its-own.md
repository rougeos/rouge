---
id: T3062
title: Preview: an icon of its own
status: in-progress
owner: apps-coordinator
area: apps
created: 2027-01-01
updated: 2027-01-01T18:21Z
blocked: waiting for the owner's answer
waiting: the owner
parent: T103
preview: canvas kit/t3062-preview-icon: Preview icon
---

## Goal

Preview is in the image since image 40 and stands in the dock and the launcher with a stand-in, a grey tile with a ring.

It needs an icon in the family of our other apps: Files, Notes, Terminal, Settings, Task Manager and Software. It should say that one looks at pictures and documents with it. Two or three directions are drawn for the owner to choose from, seen in the dock beside the others, in its smallest and its largest size, on light and dark.

## Choice

Which icon should Preview have? Open Preview shows all three, large, small and in the dock. I recommend B, as it alone says pictures and documents.

1. A, the loupe
2. B, the picture and the page
3. C, the page with a picture
4. None of these, draw others

Lean: 2

## Thread

- 2027-01-01T13:04Z agent, iteration 1: Three icons for Preview, each large, small, and in the dock beside our other apps, on light and dark.
  - A: a loupe over a photograph, in magenta. It says “look at” best, and it is hard to read at the smallest size.
  - B: a picture in front of a written page, in orange and red. The only one that says pictures and documents. I would take this one.
  - C: a page with a picture on it, in sky blue. The cleanest when small, but it looks like a file, and its blue is near Files.
  - The color can be changed for each. B’s is not far from the orange planned for Mail.

## Done when

- [ ] The owner has chosen one
- [ ] It is in the package, and seen in the dock and the launcher of an installed image

## Log

- 2027-01-01T12:52Z started: Three directions are being drawn for the owner to choose from.
- 2027-01-01T12:53Z started: t3062-icon: worktree on kit/t3062-preview-icon from joint-92; reading the other apps' icons and the icon style rules
- 2027-01-01T12:56Z t3062-icon: three directions drawn and pushed (kit/t3062-preview-icon 1842d9d869). No Mac module matches this branch's Rust, so its module is built by the hosted module job, for the stills and for Open Preview.
- 2027-01-01T13:03Z t3062-icon: head f1f26e7918 on kit/t3062-preview-icon. Canvas entry Apps/Preview, Preview icon: A a loupe over a photograph, B a picture and a page, C a page with a picture; stills taken off screen, light and dark, and looked at. The Mac module for Open Preview is kept (run 53141566951). apps/preview/icon.svg is unchanged. My ranking: B, C, A. Waiting for the coordinator's look.
- 2027-01-01T13:04Z preview: canvas kit/t3062-preview-icon: Preview icon
- 2027-01-01T13:04Z asked: Which icon should Preview have? Open Preview shows all three, large, small and in the dock. I recommend B, as it alone says pictures and documents. (1: A, the loupe; 2: B, the picture and the page; 3: C, the page with a picture; 4: None of these, draw others)
- 2027-01-01T18:21Z Merges cleanly into desktop 93; Preview's types and tests pass; all stills identical, each icon draws. The branch holds the three drawings and their canvas entry only: the chosen one still has to be made the app's icon. Nothing landed.
