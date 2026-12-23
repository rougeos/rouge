---
id: T1075
title: Files — Check that Save identifies the entire destination
status: done
owner: Files dialogs agent
area: apps
created: 2026-12-23
updated: 2026-12-23T22:14Z
parent: T659
---

## Goal

The Save trial needs to show where an app proposes to put a document. Listing labels can depend on sibling names. A suggested path can arrive before any ancestor listing, and a typed backslash can look like the escape for a byte in a Linux name.

Trace the destination shown to the person through to the folder and name sent on confirmation. Use a private trial with generated folders. Keep the current preview unchanged.

## Done when

- [x] Check deep paths, identically named folders under different parents, byte names, literal escape text, text controls and changed suggestions. Include entry through a folder link and a missing parent listing.
- [x] Compare a proposed display with the exact names and folder bytes sent by the current adapter for new and existing names. A label must never become the path used for Save.
- [x] Give T659 reproducible cases and a recommendation that keeps ordinary names readable. Reserve the visual choice for review. Record whether a shared Kit control is needed.

## Log

- 2026-12-23T22:01Z started
- 2026-12-23T22:02Z The existing byte label is disambiguated only when a sibling listing is available. Checking a display from exact dialog keys that needs no ancestor reads, keeping raw input and confirmation separate.
- 2026-12-23T22:04Z A cold parent and a warm one produced the same exact destinations through T1069. The sibling label for byte FF gained a suffix when listed. Replacement, missing-folder and link-hint fallback checks passed. The available identity helper lacks linkedFolders, so checking for an existing compatible guest build.
- 2026-12-23T22:05Z The real dialog, link and navigation controllers entered both generated aliases and confirmed the resolved folder bytes. Linux realpath supplied link answers behind Kit’s public wrapper because both existing guest helpers lack that native method. Native identity checks and the adapter ran directly. Pin answers were controlled.
- 2026-12-23T22:05Z Three isolated Linux arm64 runs at d8026bdf7 produced identical records for 25 handoffs, including two Replace confirmations and 22 distinct destinations. Delayed hints and a stale Replace did not displace the current edit. Blank and invalid drafts sent nothing.
  - For T659, derive a read-only full label from current folder keys and the literal draft. Try doubling typed backslashes before escaping byte and control characters. Keep exact dialog values for confirmation. Existing Kit text is sufficient to try, with long names, joining characters and bidirectional text still for design review.
- 2026-12-23T22:05Z checked: Check deep paths, identically named folders under different parents, byte names, literal escape text, text controls and changed suggestions. Include entry through a folder link and a missing parent listing.
- 2026-12-23T22:05Z checked: Compare a proposed display with the exact names and folder bytes sent by the current adapter for new and existing names. A label must never become the path used for Save.
- 2026-12-23T22:05Z checked: Give T659 reproducible cases and a recommendation that keeps ordinary names readable. Reserve the visual choice for review. Record whether a shared Kit control is needed.
- 2026-12-23T22:05Z blocked: Waiting for Apps review. Save layout and installed checks remain with T659.
- 2026-12-23T22:14Z Apps repeated the arm64 trial and matched the complete result file byte for byte. Checked the two different folder encodings, the long name and the stale choice records. T1079 is the visual trial. No production formatter was chosen.
- 2026-12-23T22:14Z done

## Result

All 25 controlled Save handoffs preserved the expected folder and leaf bytes. The trial distinguished all 22 destinations without waiting for the parent listing.

Link replies used a local substitute behind Kit. The desktop and live grants are still unverified. T1079 covers the visual comparison.
