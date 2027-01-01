---
id: T3031
title: Review Flatport app icon formats across Rouge and other Linux desktops
status: queued
owner: flatpak-coordinator
area: os
created: 2027-01-01
updated: 2027-01-01T10:44Z
blocked: waiting for the owner's answer
waiting: the owner
---

## Goal

Review the icon shape and format shipped inside Flatport Flatpaks across desktop environments (GNOME, KDE, and other Linux desktops vs Rouge). Today Flatport ships curated squircle PNG icons inside hicolor for all users; decide whether to keep one shared icon shape for everyone or provide distinct icon shapes/variants for Rouge versus other desktops.

## Choice

How should Flatport handle app icon shapes across Rouge and other Linux desktops (GNOME, KDE, etc.)?

1. Keep one curated squircle icon in hicolor for all desktops (consistent Flatport identity everywhere, simplest packaging, though squircles stand out slightly next to GNOME's varied silhouettes)
2. Ship standard/upstream desktop icon shapes in hicolor for GNOME/KDE/other distros, and provide Rouge-styled squircles separately (e.g., via a Rouge icon theme or dedicated variant)
3. Review live side-by-side screenshots on GNOME, KDE, and Rouge first before deciding

Lean: 3

## Done when

- [ ] Icon shape strategy decided for Flatport packages on Rouge vs GNOME/KDE/other Linux desktops
- [ ] Packaging guidelines and validator rules updated to match the decision

## Log

- 2027-01-01T10:44Z asked: How should Flatport handle app icon shapes across Rouge and other Linux desktops (GNOME, KDE, etc.)? (1: Keep one curated squircle icon in hicolor for all desktops (consistent Flatport identity everywhere, simplest packaging, though squircles stand out slightly next to GNOME's varied silhouettes); 2: Ship standard/upstream desktop icon shapes in hicolor for GNOME/KDE/other distros, and provide Rouge-styled squircles separately (e.g., via a Rouge icon theme or dedicated variant); 3: Review live side-by-side screenshots on GNOME, KDE, and Rouge first before deciding)
