---
id: T3237
title: Launcher: allow horizontal two-finger trackpad swipe between app pages
status: queued
owner: kit-coordinator
area: kit
created: 2027-01-02
updated: 2027-01-02T10:31Z
parent: T219
---

## Goal

Support two-finger horizontal trackpad swiping between pages of the app grid in desktop/apps/shell-launcher (AppGrid / PageDots), matching macOS Launchpad feel.

The owner, 2027-01-02: "Report: in launcher: allow page swipe between app pages."

Today desktop/apps/shell-launcher/src/appGrid.tsx only renders the active page and only turns pages via clicking PageDots or keyboard navigation; two-finger horizontal trackpad swipes do nothing.

Behavior:
- Two-finger horizontal swipe on the trackpad slides smoothly between adjacent app pages (one page per stroke at most, snapping cleanly to the nearest page or committing on a quick flick, springing back on a weak swipe, and bouncing gently at the first/last page).
- PageDots stay in sync with the active page, and clicking a dot or using PageUp/PageDown/arrows continues to work smoothly (leaving search-field focus intact).
- With Reduce Motion enabled, swiping still switches pages cleanly without sliding animation.
- Can build on T1605 paginated scrolling once the January renderer move (T3121) lands, or directly on our swipe/scroll handling if simpler — keep off-screen pages lazy so many installed apps stay fast (preserving T1641 icon loading discipline).

## Done when

- [ ] Two-finger horizontal trackpad swipe moves smoothly between app pages in shell-launcher (with snap, quick flick, weak-swipe springback, edge resistance, and Reduce Motion support)
- [ ] PageDots, keyboard navigation, search focus, and lazy icon loading remain intact
- [ ] Automated launcher swipe tests pass on both x86_64 and aarch64
