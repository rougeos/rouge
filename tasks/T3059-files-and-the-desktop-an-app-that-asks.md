---
id: T3059
title: Files and the desktop: an app that asks to open the Trash folder gets a window or a no
status: done
owner: apps-coordinator
area: apps
created: 2027-01-01
updated: 2027-01-01T15:07Z
parent: T2885
---

## Goal

An app can ask the system to open a folder. For ~/trash the answer is “delivered”, and nothing is shown, whether Files is open or closed. Seen with image 40 on x86_64, 2027-01-01. Other places outside Files are refused, as they should be.

With the Trash view (T2885) such a request is to open it. Until then the answer is no, and never yes with nothing shown.

## Done when

- [x] A request for ~/trash opens the Trash view, or is refused where there is none
- [x] A test of the request, seen to fail before

## Log

- 2027-01-01T13:16Z On kit/t3059-trash-ask a request for ~/trash is refused, like other places outside Files; a small change in Kit, green on both processors. The Trash view (T2885) has to bring the folder back and open its view: as it stands it would not open on such a request.
- 2027-01-01T13:23Z Read and accepted for desktop 92: kit/t3059-trash-ask, 239d95ee33. The change is in Kit’s crate, as Files cannot say no by itself there. Shown to Kit. The Trash view (T2885) brings the place back together with opening its view.
- 2027-01-01T13:25Z Kit has joined it into desktop 92 (kit/joint-92, 2db3c50f0a).
- 2027-01-01T15:07Z checked: A request for ~/trash opens the Trash view, or is refused where there is none
- 2027-01-01T15:07Z checked: A test of the request, seen to fail before
- 2027-01-01T15:07Z done

## Result

An app that asks to open the Trash folder is told no, as nothing can show it yet. The Trash view (T2885) brings it back with its view. On main with desktop 92 (466f14c760).
