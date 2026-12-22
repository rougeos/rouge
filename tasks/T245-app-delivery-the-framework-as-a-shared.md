---
id: T245
title: App delivery: the framework as a shared Flatpak piece and a signed source for first-party apps
status: in-progress
owner: coordinator
area: os
created: 2026-12-19
updated: 2026-12-22T03:25Z
---

## Goal

First-party apps are delivered as small Flatpaks on one shared copy of the app framework (Node, the native module, fonts), from a signed source of ours: the OS side of the desktop's packaging proposal (kit task T244)

## Done when

- [ ] The form is chosen from a comparison with measurements: a whole Flatpak runtime of ours built from our freedesktop-sdk pin, against the framework as a shared Flatpak extension over the stock platform;
  - sizes, who carries the platform's security updates, the graphics extensions on Nvidia and on a hardware variant
- [ ] Where it is served from (an OCI remote on our registry or an ostree repository), how it is signed and with which key, and how an installed machine trusts it: proposed to the owner, with the name
- [ ] Built by BuildStream from the same Node element as the image, published by the workflow, and an app installed per user from it starts in the session

## Log

- 2026-12-22T03:24Z started
- 2026-12-22T03:25Z Coordinator: started, stage 1 only, with an agent: a proposal with measurements for the owner on the shared framework's form and on the source and its trust, ending in one app installed per user from a throwaway-signed local source in a VM, with the refusals seen. Nothing is published, no real key is made, nothing goes into the image or a workflow before the owner has chosen.
  - Why now: an apps coordinator exists since 2026-12-21 and relays the owner's sentence that most apps ship as their own signed Flatpak from our registry; this is what unblocks it. The first app does not wait for it: it runs from the image's copy on the dev image.
  - From the apps side's research (T388): the image's offline workspace resolver refuses patterns on purpose; nothing is broken while the framework lists each folder, and the desktop's coordinator is asked to say before a pattern is pinned
