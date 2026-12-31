---
id: T2849
title: Files — Show all PDF pages in Peek with desktop 84
status: in-progress
owner: apps-coordinator
area: apps
created: 2026-12-31
updated: 2026-12-31T02:28Z
parent: T102
---

## Goal

Use the shared page viewer in Files for the selection and the file dialog. Keep the thumbnail choice with the window and let Page Up and Page Down turn pages while the list has the keyboard.

Kit needs the Files changes together with T102 for desktop 84. The close button review stays in T650 and T2306.

## Done when

- [ ] Page keys work for a PDF with several pages. Thumbnail visibility belongs to the window.
- [ ] The file dialog checks cover stepping, dismissal and a pending read with the new panel. Review the Files checks on both Linux processors.
- [ ] Kit has the reviewed Files revision. It lands on main together with the shared viewer.

## Log

- 2026-12-31T02:27Z started: Kit supplied the shared panel at c6a1505eb4. Files needs its page commands and a revised dialog check before Kit can include it in desktop 84.
- 2026-12-31T02:28Z Started the Files changes on kit/t2849-files84 from Kit’s c6a1505eb4. I’ll check the selection and dialog paths against the shared viewer.
