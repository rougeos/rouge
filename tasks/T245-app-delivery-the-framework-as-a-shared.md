---
id: T245
title: App delivery: the framework as a shared Flatpak piece and a signed source for first-party apps
status: queued
owner: coordinator
area: os
created: 2026-12-19
updated: 2026-12-19T05:49Z
---

## Goal

First-party apps are delivered as small Flatpaks on one shared copy of the app framework (Node, the native module, fonts), from a signed source of ours: the OS side of the desktop's packaging proposal (kit task T244)

## Done when

- [ ] The form is chosen from a comparison with measurements: a whole Flatpak runtime of ours built from our freedesktop-sdk pin, against the framework as a shared Flatpak extension over the stock platform;
  - sizes, who carries the platform's security updates, the graphics extensions on Nvidia and on a hardware variant
- [ ] Where it is served from (an OCI remote on our registry or an ostree repository), how it is signed and with which key, and how an installed machine trusts it: proposed to the owner, with the name
- [ ] Built by BuildStream from the same Node element as the image, published by the workflow, and an app installed per user from it starts in the session
