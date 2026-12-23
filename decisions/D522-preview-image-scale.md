---
id: D522
title: Preview uses one screen point per image pixel at 100%
status: decided
date: 2026-12-23
decided_by: Apps coordinator following the owner’s preference
supersedes: []
superseded_by: []
refined_by: []
refines: [D510]
specs:
  - specs/17-first-party-apps.md
---

# Preview uses one screen point per image pixel at 100%

At Actual Size, an image 864 pixels wide occupies 864 points on both a 1× and a 2× display.

**Decided on 2026-12-23 by the Apps coordinator following the owner’s preference in T643.**

## Context

The owner wanted new image windows to fit the picture, with space around pictures smaller than the minimum window. The first samples looked the same under either interpretation of 100% because their display scale was 1×.

## Options and rationale

T643 compared an 864 × 540 image at two sizes on a simulated 2× screen. Matching display pixels gave a picture 432 points wide. Matching points gave a picture 864 points wide.

The owner wrote in T643 on 2026-12-23

> My first choice would be 1 pixel image = 1 point. But check what macOS does. Rest looks good.

[Apple’s guide to Preview defaults](https://support.apple.com/guide/preview/if-images-or-pdfs-arent-the-correct-size-prvw15556/mac) and [its image settings](https://support.apple.com/guide/preview/change-preview-settings-prvw5518ecc0/mac) agree with that preference. Apple also offers matching the print dimensions. The comparison concerns image zoom alone.

## Consequences

An image pixel covers two display pixels along each axis at 2×. A large picture may need to open fitted to the available area. The person can still choose Actual Size. A picture smaller than the minimum window stays centered at its own size.

## Relationship to earlier decisions

This refines [D510](D510-preview-starts-with-viewing.md) and supersedes no decision. The initial PDF window and opening another document remain in [Q512](../specs/open-questions.md). See [Image size in Preview](../specs/17-first-party-apps.md#image-size-in-preview).
