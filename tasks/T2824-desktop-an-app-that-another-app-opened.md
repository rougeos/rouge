---
id: T2824
title: Desktop: an app that another app opened and that ended at once is told as well
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-30
updated: 2026-12-30T23:57Z
parent: T2794
---

## Goal

An app that another app opens through the portal runs in a scope of its own, which has no exit status. If it ends at once, nothing is said.

T2794 brings the dialog for apps that the desktop itself opens. This is what is left of it. It comes after that dialog is on an image and was seen with a real app.

## Done when

- [ ] It is known, from a real case on an image, how the end of such a start can be told apart from an ordinary one
- [ ] An app started through the portal that ends with a fault before it shows a window is told to the person once, as any other
