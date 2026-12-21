---
id: T277
title: Flatpak permissions: block everything by default, then an audit of each one (A keep, B tweak, C remove)
status: queued
owner: coordinator
area: os
created: 2026-12-21
updated: 2026-12-21T02:43Z
---

## Goal

The audit the owner asked for on 2026-12-21 (D184): 'I refuse the existing Linux behavior as the default. Let's start from a "block everything" philosophy. We'll audit every permission and decide whether: A. It's acceptable to restore current flatpak behavior. B. It's acceptable to keep the permission, but the behavior should be tweaked. or C. We should remove it altogether.' Produce the table the owner rules on: every permission a Flatpak app can be given on our image, static (what a manifest declares: files, devices, sockets, shared namespaces, features, names on the two buses, environment, persistent folders, and anything else Flatpak's metadata knows) and dynamic (every portal), each with what it gives on our image (measured, extending test F8 of spec 03 section 5), who asks for it (how many apps on Flathub, and which well-known ones), what breaks without it, and a proposed A, B (with the tweak) or C. And the mechanism: how 'everything blocked unless we allowed it' is enforced so that it fails closed, a permission kind we never listed included.

## Done when

- [ ] The list of permission kinds is complete against Flatpak's own documentation and source at our version, and against the portals in the image
- [ ] Each row measured on our image where it can be, and marked not measured where it cannot
- [ ] The mechanism for the default block proposed and tried in a VM with three real apps from Flathub: what they get, what breaks
- [ ] The table put to the owner in groups they can rule on, and their rulings recorded in spec 03
