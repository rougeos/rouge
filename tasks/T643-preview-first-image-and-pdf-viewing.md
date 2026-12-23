---
id: T643
title: Preview — First image and PDF viewing window
status: queued
owner: apps coordinator
area: apps
created: 2026-12-23
updated: 2026-12-23T06:18Z
parent: T103
---

## Goal

Show a local picture and a multipage PDF in the second first-party app. The initial design uses sample content and ordinary Kit controls for zoom, fit and page navigation.

Keep the viewing path useful whatever the editing decision in T103. Reuse the image work with Files and Quick Look. Take new storage, decoding and delivery choices to the owner.

## Done when

- [ ] Identify what Kit and OS can already display and what is missing for safe image and PDF viewing.
- [ ] Review a focused design with the owner using sample content.
- [ ] Verify opening real local images and PDFs from a clean install on both architectures, including an unreadable item.

## Log

- 2026-12-23T06:17Z Asked Kit and OS which image and PDF capabilities are already present. T103 covers editing scope. Viewing can proceed independently.
- 2026-12-23T06:18Z OS confirmed existing PDF tools and added page rendering to T640. The first window design can use a sample page. The shared decoder interface still needs review.
