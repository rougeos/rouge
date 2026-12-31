---
id: T2893
title: Apps on the runtime in the image get its video and graphics parts
status: queued
owner: os-coordinator
area: os
created: 2026-12-31
updated: 2026-12-31T07:41Z
parent: T2890
---

## Goal

An app from Flathub or Flatport that uses the freedesktop runtime plays the same videos and uses the same graphics card on this system as on any other.

Development and test images carry that runtime themselves, so that it is not downloaded. Flatpak then never fetches the parts that normally come with it: the extra video formats, the video hardware support and the Nvidia driver's half for apps. Found while reading for T2890; it is so today.

What is not known yet is which apps a person sees it in: many bring their own video code.

## Done when

- [ ] Measured on a development image: which formats and which graphics support an app on the runtime in the image lacks against the same app on Flathub's runtime, on arm64 and x86_64.
- [ ] The parts that fit are fetched with the first app that needs them and updated with the apps, from the first source in the image's order that has them.
- [ ] A test installs such an app and finds the parts mounted; a computer without a network still opens the app.
