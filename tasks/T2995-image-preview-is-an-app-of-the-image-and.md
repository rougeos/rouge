---
id: T2995
title: Image: Preview is an app of the image, and opens pictures and PDFs
status: done
owner: os-coordinator
area: os
created: 2027-01-01
updated: 2027-01-01T19:44Z
parent: T103
---

## Goal

Put Preview (com.rougeos.Preview, apps/preview) in the image as a sandboxed app, as Notes and Terminal are, so that a picture or a PDF can be looked at on a new computer.

It is the built-in viewer of the system (D168, D510). It reads a given document and cannot change it (D239, T844).

It was packaged and tried on image 37 under a trial id, on both processors. It opened JPEG, PNG and PDF files, each in its own window, could not write or replace them, and saw no neighbor and no folder of the person. It asks for the window and the graphics device only: no network, no folders.

The app is on kit/t103-land at 212fc81559, for desktop 90. Files opens documents from desktop 90 too (T2992); before that nothing on the system opens one by hand.

## Done when

- [x] The image builds Preview from the same revision as its framework and refuses a right that is not on its list, on arm64 and x86_64.
- [x] It is the default for image/jpeg, image/png and application/pdf where the person has not chosen another app.
- [x] On an installed image a double click in Files opens a picture and a PDF in it, and the file cannot be changed from there.

## Log

- 2027-01-01T05:56Z assigned: agent-preview-image
- 2027-01-01T05:58Z started
- 2027-01-01T06:08Z On local branch base/preview-app (from the desktop 90 tree): Preview's element, rights list, default for JPEG, PNG and PDF, G7 rows and docs. Source checks pass; no image built yet.
- 2027-01-01T06:22Z Ready on local branch base/preview-app (ce472e123d): source checks pass; bst show resolves both elements; the package is not built and nothing ran on an image.
- 2027-01-01T06:25Z assigned: os-coordinator
- 2027-01-01T06:25Z The base's part is written and read through: Preview is an app of the image, the default for JPEG, PNG and PDF, with a window and the graphics card as its only rights. A document is given to it for reading only.
  - A test opens a picture and a PDF as Files does, looks for them on the screen, and tries to change them from Preview's sandbox.
  - A trial image with it and one Home is being built and tested now.
- 2027-01-01T08:47Z The image's test has a new row: while a picture or a PDF is open, the desktop's menu bar has Preview's name and then File and View, and no longer Preview's name once it is closed. The reader was tried on the test PC's desktop with another app in front; the row itself runs for the first time with the next trial of one Home.
- 2027-01-01T11:43Z checked: The image builds Preview from the same revision as its framework and refuses a right that is not on its list, on arm64 and x86_64.
- 2027-01-01T11:43Z checked: It is the default for image/jpeg, image/png and application/pdf where the person has not chosen another app.
- 2027-01-01T11:43Z On main with image 40 (4699e2b22a). G7 is green: a picture and a PDF open in Preview as Files opens them, its menus are in the bar while it is in front, and its sandbox can only read the document. Left: a real double click in Files, seen on the test PC with image 40.
- 2027-01-01T12:46Z On TEST image 40 (x86_64) a double click in Files opens nothing, because opening documents (T2992) is not in desktop 90. Preview does open a picture and a PDF from the dock's Downloads card, and changes no file. The last item stays open.
- 2027-01-01T12:46Z Correction: desktop 90 has Preview itself, but not opening from Files. That is T2992, which waits for the owner. On image 40 a document opens by hand only from the Downloads card in the dock.
- 2027-01-01T13:52Z On the test PC with image 40, Preview opens a picture and a PDF when they are opened with the system's default app. A double click in Files still opens folders only: that comes with desktop 92 (T2992), and item 3 waits for it.
  - That the file cannot be changed is not true yet for every way of opening: T3003.
- 2027-01-01T19:44Z checked: On an installed image a double click in Files opens a picture and a PDF in it, and the file cannot be changed from there.
- 2027-01-01T19:44Z done

## Result

Preview is an app of the image since image 41. On an installed image 42 a double click in Files opens a PNG, a JPEG and a PDF in it, each in a window in front, on the test PC (x86_64) and the M1 Air, and the files stay unchanged.
