---
id: T3059
title: Files and the desktop: an app that asks to open the Trash folder gets a window or a no
status: queued
owner: apps-coordinator
area: apps
created: 2027-01-01
updated: 2027-01-01T12:46Z
parent: T2885
---

## Goal

An app can ask the system to open a folder. For ~/trash the answer is “delivered”, and nothing is shown, whether Files is open or closed. Seen with image 40 on x86_64, 2027-01-01. Other places outside Files are refused, as they should be.

With the Trash view (T2885) such a request is to open it. Until then the answer is no, and never yes with nothing shown.

## Done when

- [ ] A request for ~/trash opens the Trash view, or is refused where there is none
- [ ] A test of the request, seen to fail before
