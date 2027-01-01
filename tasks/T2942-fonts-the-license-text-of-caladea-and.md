---
id: T2942
title: Fonts: the license text of Caladea, and the SemiBold of three rare scripts
status: done
owner: os-coordinator
area: os
created: 2026-12-31
updated: 2027-01-01T02:30Z
---

## Goal

Two small gaps in the image's fonts, found while the default fonts were researched (T2941).

Caladea is in every image and its license text is not. Every other font set has one.

Weight 600 is not found for Sora Sompeng: its SemiBold file names itself as a family of its own. Gunjala Gondi and New Tai Lue have no SemiBold in the image, probably because their files are spelled Semibold and our element looks for SemiBold.

It goes with the next change of the image's fonts (T2934 or T2941), so that computers fetch the font layers once.

## Done when

- [x] Every font set in the image has its license text
- [x] Weight 600 of the three scripts gives their SemiBold, or os/docs/fonts.md says why not

## Log

- 2026-12-31T14:31Z started
- 2026-12-31T14:31Z Both gaps are repaired in image 37's branch; the build on both processors is still to show it.
  - Caladea: its license text (Apache 2.0, as the font files themselves say) comes with the image.
  - The three scripts keep Bold for weight 600. The release has their SemiBold files, but each names itself a family of its own, so no program that asks for the family would get it. The one we had, Sora Sompeng's, is left out; os/docs/fonts.md says why.
  - The check of the image now asks for each family by its own name. On the test PC that finds this one file and passes the other 51.
- 2027-01-01T02:30Z checked: Every font set in the image has its license text
- 2027-01-01T02:30Z checked: Weight 600 of the three scripts gives their SemiBold, or os/docs/fonts.md says why not
- 2027-01-01T02:30Z done

## Result

Caladea's licence text is in the image. Gunjala Gondi, New Tai Lue and Sora Sompeng draw the weight 600 as Bold, and os/docs/fonts.md says why: their files name a family of their own. On main with image 37.
