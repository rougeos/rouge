---
id: T3247
title: Root README: animated light/dark SVG screenshot gallery (GitHub-safe)
status: in-progress
owner: branding-coordinator
area: branding
created: 2027-01-02
updated: 2027-01-02T10:51Z
---

## Goal

Design and build a GitHub-README-safe animated SVG screenshot gallery (light/dark <picture> switching, @media (prefers-reduced-motion: reduce), smooth CSS @keyframes carousel + synchronized SMIL pill dots, self-contained base64 assets) for the Rouge repository root README, inspired by m-uvex/loaf's zero-JS SVG carousel technique.

Owner request (2027-01-02, relayed via flatpak-coordinator #22702): build the same style of animated/interactive README screenshot gallery SVG for the Rouge repo.

Scope:
- Self-contained light & dark SVGs (with <picture> prefers-color-scheme switching and prefers-reduced-motion fallback) so GitHub's camo proxy renders everything cleanly with zero broken external assets.
- Use clean, public screenshots of Rouge's current desktop and first-party apps (Desktop, Files, Terminal, Notes, Preview, Settings/Launcher — no personal/local paths or placeholder slop).
- Keep click-to-expand linking repo-local for now while public website deployment is on hold (easy to point at a static viewer page once deployed).
- Present a local review / preview to the owner in Tasks before landing into root README.md, keeping existing Branding design previews intact.

## Done when

- [ ] Light, dark, and reduced-motion self-contained SVG gallery built with clean public Rouge screenshots and verified in browser / GitHub Markdown preview
- [ ] Owner reviewed and approved via Tasks before landing in root README.md

## Log

- 2027-01-02T10:50Z started: Lead confirmed a local design round. Checking which desktop and app screens have public sample data with Apps and Kit. The root README stays untouched until the owner approves.
- 2027-01-02T10:51Z Kit pointed to Current desktop (T3125), which uses the real menu bar, dock, app windows and a drawn background. I’ll keep the mock content visible and check each image for personal details.
  - The gallery will open a page of full-size pictures in the repository. No outside viewer or website deployment is needed.
