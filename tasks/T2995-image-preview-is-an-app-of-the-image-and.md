---
id: T2995
title: Image: Preview is an app of the image, and opens pictures and PDFs
status: queued
owner: os-coordinator
area: os
created: 2027-01-01
updated: 2027-01-01T04:29Z
parent: T103
---

## Goal

Put Preview (com.rougeos.Preview, apps/preview) in the image as a sandboxed app, as Notes and Terminal are, so that a picture or a PDF can be looked at on a new computer.

It is the built-in viewer of the system (D168, D510). It reads a given document and cannot change it (D239, T844).

It was packaged and tried on image 37 under a trial id, on both processors. It opened JPEG, PNG and PDF files, each in its own window, could not write or replace them, and saw no neighbor and no folder of the person. It asks for the window and the graphics device only: no network, no folders.

The app is on kit/t103-land at 212fc81559, for desktop 90. Files opens documents from desktop 90 too (T2992); before that nothing on the system opens one by hand.

## Done when

- [ ] The image builds Preview from the same revision as its framework and refuses a right that is not on its list, on arm64 and x86_64.
- [ ] It is the default for image/jpeg, image/png and application/pdf where the person has not chosen another app.
- [ ] On an installed image a double click in Files opens a picture and a PDF in it, and the file cannot be changed from there.
