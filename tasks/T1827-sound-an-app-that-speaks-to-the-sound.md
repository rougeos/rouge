---
id: T1827
title: Sound: an app that speaks to the sound server directly is silent at first
status: queued
owner: os-coordinator
area: os
created: 2026-12-26
updated: 2026-12-26T22:58Z
parent: T1733
---

## Goal

An app that speaks to the sound server directly has sound from the start, and gets no more by it than an app that goes the usual way.

Today the direct way is refused (spec 03, "for now"), since it also reaches the camera and what is on the screen. In a trial with three apps one was silent until its sound system was changed by hand (T1740). 191 of Flathub's 4,224 apps ask for it, 26 of them for nothing else.

To find out first: whether the server can be told to show such an app the outputs only, and the microphone once the person has said yes (T1733).

## Done when

- [ ] It is known what such an app would see and do with the direct way, with the server's own rules for apps, tried and not read
- [ ] The owner has ruled on it, with a recommendation (D184: each default permission is the owner's)
- [ ] The voice chat of T1740 has sound at its first start
