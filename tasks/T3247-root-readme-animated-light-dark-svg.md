---
id: T3247
title: Root README: animated light/dark SVG screenshot gallery (GitHub-safe)
status: in-progress
owner: branding-coordinator
area: branding
created: 2027-01-02
updated: 2027-01-02T11:05Z
waiting: the owner
preview: page README gallery
---

## Goal

Design and build a GitHub-README-safe animated SVG screenshot gallery (light/dark <picture> switching, @media (prefers-reduced-motion: reduce), smooth CSS @keyframes carousel + synchronized SMIL pill dots, self-contained base64 assets) for the Rouge repository root README, inspired by m-uvex/loaf's zero-JS SVG carousel technique.

Owner request (2027-01-02, relayed via flatpak-coordinator #22702): build the same style of animated/interactive README screenshot gallery SVG for the Rouge repo.

Scope:
- Self-contained light & dark SVGs (with <picture> prefers-color-scheme switching and prefers-reduced-motion fallback) so GitHub's camo proxy renders everything cleanly with zero broken external assets.
- Use clean, public screenshots of Rouge's current desktop and first-party apps (Desktop, Files, Terminal, Notes, Preview, Settings/Launcher — no personal/local paths or placeholder slop).
- Keep click-to-expand linking repo-local for now while public website deployment is on hold (easy to point at a static viewer page once deployed).
- Present a local review / preview to the owner in Tasks before landing into root README.md, keeping existing Branding design previews intact.

## Thread

- 2027-01-02T11:05Z agent, iteration 1: Open Page shows a draft of the README with six rotating screenshots. It opens on Preview and Files together on the desktop.
  - Try Light, Dark and Reduce motion at the top. Click the picture to browse the stills at full size. The controls are only in this preview.
  - your turn: Is the opening picture and the pace right for the README, or what would you change?

## Done when

- [x] Light, dark, and reduced-motion self-contained SVG gallery built with clean public Rouge screenshots and verified in browser / GitHub Markdown preview
- [ ] Owner reviewed and approved via Tasks before landing in root README.md

## Log

- 2027-01-02T10:50Z started: Lead confirmed a local design round. Checking which desktop and app screens have public sample data with Apps and Kit. The root README stays untouched until the owner approves.
- 2027-01-02T10:51Z Kit pointed to Current desktop (T3125), which uses the real menu bar, dock, app windows and a drawn background. I’ll keep the mock content visible and check each image for personal details.
  - The gallery will open a page of full-size pictures in the repository. No outside viewer or website deployment is needed.
- 2027-01-02T10:55Z The desktop review checkout has a matching Terminal renderer. It captured both appearances offscreen. The older website entry for Files now shows a missing-window error, so I’m looking at the app’s own sample and the desktop version. I’ll refresh the chosen views from main before publishing.
- 2027-01-02T10:57Z The desktop review rendered eight scenes in both appearances. I checked the images and the source of the lighthouse illustration. It’s original artwork from Preview. The notes, terminal session and folder entries all use example data.
  - Apps confirmed the examples and flagged upcoming changes to the Files sidebar and icons. I’m using Launcher for this round and keeping the commands to take the final pictures again.
- 2027-01-02T10:59Z Created light and dark SVG drafts with six embedded screenshots. Both are under 810 KB. The opening desktop shows Preview and Files. Individual scenes move closer to the app windows so the text stays larger.
  - The local GitHub Flavored Markdown renderer preserved the picture sources and the link to the six full-size views. The root README and the existing previews are unchanged.
- 2027-01-02T11:02Z The dark preview cycled through all six scenes and returned to the desktop. With reduced motion emulated on a narrow screen, the page saw the preference but its embedded SVG kept advancing. I’ll select a still in the outer picture as well, then inspect it across a slide change.
- 2027-01-02T11:04Z preview: page README gallery
- 2027-01-02T11:05Z The page now selects a still directly for reduced motion, in addition to the SVG’s own fallback. At 390 px in light mode and 992 px in dark mode, the pictures stayed identical across the 4.3-second slide change.
  - I opened the local GitHub Flavored Markdown preview in headless Chromium, switched themes and followed the gallery link through Notes to its 2880 × 1800 picture. The controls at the top are for the review only.
  - These captures use the desktop review checkout. Final captures from main and a check on GitHub itself remain for after approval.
- 2027-01-02T11:05Z checked: Light, dark, and reduced-motion self-contained SVG gallery built with clean public Rouge screenshots and verified in browser / GitHub Markdown preview
