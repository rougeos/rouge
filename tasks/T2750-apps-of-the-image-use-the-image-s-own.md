---
id: T2750
title: Our own apps are drawn by an Nvidia card
status: queued
owner: os-coordinator
area: os
created: 2026-12-30
updated: 2026-12-31T03:03Z
---

## Goal

Our own apps take their graphics files from the image alone, whatever the person has installed. For Nvidia cards the image carries none for them yet (Q57), so on such a computer they are most likely drawn without the card.

That comes from reading the sources, on 2026-12-30: first see on the test PC whether it is so, and what it costs a person.

The M1 is not touched by this.

## Done when

- [ ] An app of the image gets the image's own graphics files, languages and codecs, whatever the person has installed
- [ ] On a computer with an Nvidia card our own apps are drawn by the card, also before the person has installed anything (Q57)

## Log

- 2026-12-30T09:08Z Correction: this task first said that Flatpak looks in the person's installation first. For apps of the image it does not; our own change to Flatpak sees to that. The first item holds by it, and still needs a check that shows it.
- 2026-12-30T09:08Z reworded the title; it was: Apps of the image use the image's own graphics files, not the person's
- 2026-12-30T09:08Z reworded the goal; it was:
  - Our own apps come with the image, but Flatpak looks for their extensions (graphics files, languages, codecs) in the person's own installation first. So the same app of ours can run with other graphics files on two computers, depending on what else is installed.
  - For Nvidia cards the image carries no extension yet (Q57): our apps have the right one only after the person installed some other app that brought it.
  - Found while Software's right to install was read (T516), on 2026-12-30. Image 32 only makes sure that our apps go on working either way.
- 2026-12-31T03:03Z Coordinator: seen on the test PC with image 33, so it is no longer only read in the source. The browser was drawn by the processor (llvmpipe), in a new account and before any other app was installed. The desktop itself is drawn by the Nvidia card. What it costs a person, in processor time and in smoothness, is still to be measured.
