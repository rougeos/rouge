---
id: T2543
title: Declared app menus: path inside Flatpak packages
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-29
updated: 2026-12-29T09:52Z
priority: high
---

## Goal

Decide the file path inside a Flatpak package where declared menu-bar definitions (T2537) live, so public Flatport packages can ship menus without leaking our internal codename.

Kit drafted the declared-menus format (T2537) using /app/share/rouge/menus.json. Because flatport/catalog is a public repository that stays brand-neutral, shipping files under /app/share/rouge/ would expose the internal codename before Q79 settles the final OS name.

## Choice

Which file path should Flatpak packages use for declared menu-bar files (T2537)?

Kit designed a small menus.json file so apps that do not expose their own menu bar (such as Chrome or Spotify) can still have full menu-bar items on our desktop, without extra permissions. The draft used /app/share/rouge/menus.json, which cannot go into the public flatport/catalog repository because it contains our internal codename.

(a) A brand-neutral path now (/app/share/desktop-menus/menus.json) — public-safe immediately, lets Flatport ship menus today, and could even become a cross-desktop convention. Cost: does not carry our OS or Flatport brand.

(b) Under Flatport's name (/app/share/flatport/menus.json) — public-safe immediately and tied to Flatport. Cost: packages outside Flatport would still have to use a Flatport-named path.

(c) Wait for the final OS name (Q79), then use /app/share/<os-name>/menus.json — matches our own OS branding. Cost: Flatport cannot commit menu files to its public repo until Q79 is decided.

1. Brand-neutral path now (/app/share/desktop-menus/menus.json) (Recommended)
2. Flatport path (/app/share/flatport/menus.json)
3. Wait for the final OS name (Q79)

## Answer

- 2026-12-29T06:28Z option 1: Brand-neutral path now (/app/share/desktop-menus/menus.json) (Recommended)

## Done when

- [x] Owner chooses the path inside Flatpak packages for declared menu files
- [ ] Kit updates declared-menus.md and its reader to use the chosen path, and flatpak-coordinator adopts it

## Log

- 2026-12-29T05:00Z asked: Which file path should Flatpak packages use for declared menu-bar files (T2537)? Kit designed a small menus.json file so apps that do not expose their own menu bar (such as Chrome or Spotify) can still have full menu-bar items on our desktop, without extra permissions. The draft used /app/share/rouge/menus.json, which cannot go into the public flatport/catalog repository because it contains our internal codename. (a) A brand-neutral path now (/app/share/desktop-menus/menus.json) — public-safe immediately, lets Flatport ship menus today, and could even become a cross-desktop convention. Cost: does not carry our OS or Flatport brand. (b) Under Flatport's name (/app/share/flatport/menus.json) — public-safe immediately and tied to Flatport. Cost: packages outside Flatport would still have to use a Flatport-named path. (c) Wait for the final OS name (Q79), then use /app/share/<os-name>/menus.json — matches our own OS branding. Cost: Flatport cannot commit menu files to its public repo until Q79 is decided. (1: Brand-neutral path now (/app/share/desktop-menus/menus.json) (Recommended); 2: Flatport path (/app/share/flatport/menus.json); 3: Wait for the final OS name (Q79))
- 2026-12-29T05:42Z priority: high
- 2026-12-29T06:28Z answered: option 1 (Brand-neutral path now (/app/share/desktop-menus/menus.json) (Recommended))
- 2026-12-29T06:29Z The owner chose the neutral place: /app/share/desktop-menus/menus.json. The reader, its tests and the format's document use it on kit/joint-70, with the record D280. It lands with the 70th joint branch.
- 2026-12-29T06:29Z checked: Owner chooses the path inside Flatpak packages for declared menu files
- 2026-12-29T09:52Z The reader and the format's document with the neutral path are on main (70th build, 321a7949e8). Left: the flatpak side takes the path into its packages.
