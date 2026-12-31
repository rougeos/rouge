---
id: T2567
title: Licensing (D477): switch web/ to GPL-3.0-only and update site licensing copy
status: done
owner: branding-coordinator
area: branding
created: 2026-12-29
updated: 2026-12-29T09:02Z
---

## Goal

Decision D477 (owner, 2026-12-29, superseding D122) places `web/` under `GPL-3.0-only` (along with the rest of the repo except `kit/`, which is `MIT OR Apache-2.0`).

- Update `web/package.json` and add/update `web/LICENSE` (or defer cleanly to root `LICENSE` once Kit flips it) to `GPL-3.0-only`.
- Check public website pages, footers, and any licensing copy under `web/` so nothing still describes Rouge as wholly MIT; reflect D477 accurately.

## Done when

- [x] web/ carries GPL-3.0-only in web/LICENSE and web/package.json
- [x] Public website copy, legal/footer text, and RFD/licensing pages accurately reflect D477 (GPL-3.0-only repo default, kit/ under MIT OR Apache-2.0)

## Log

- 2026-12-29T08:50Z started: Checking the website packages, generated decision pages, footer, and active design branches against D477. Keeping the desktop and OS build inputs untouched.
- 2026-12-29T08:52Z Found the old MIT identifier on both packages, both root lockfile entries and the site footer. The guide, Cosmos, audience and curated archive drafts also have licensing copy. The original D122 record already marks D477 as its successor. I will preserve the original text and verify that readers can follow the link.
- 2026-12-29T08:54Z Both first-party package manifests and the two lockfile root entries now say GPL-3.0-only. Object comparisons found no other lockfile changes. Added the unmodified GNU GPL v3 text and a non-shipping entry in the notice inventory. The notices file check passed for all 54 texts and 44 locks. Tokens, screenshots, six help tests, the production build and TypeScript passed.
- 2026-12-29T08:57Z Reviewed seven offscreen website views at widths from 320 to 1280 pixels. The footer now links to D477 and wraps each license separately without the placeholder domain. D122 shows a superseded notice and links to D477. The archive lists D477 and D477 links back to D122. No horizontal overflow or browser errors.
- 2026-12-29T08:58Z Included the service interface exception from the owner’s D477 clarification in the website README. The web workflow is running on 8a545894e8, based on the updated decision at 80d1a1e4cf.
- 2026-12-29T08:58Z The web workflow passed in 29 seconds on 8a545894e8 (run 52486347716). The notice checker also passed on the branch after picking up the D477 update.
- 2026-12-29T08:58Z checked: web/ carries GPL-3.0-only in web/LICENSE and web/package.json
- 2026-12-29T08:59Z Landed the site changes at 4ca969258a. The notice inventory passed again on main. The website notice is separate from the Kit and root changes in T2563. Running a clean install from the merged commit and updating copy in the five older local previews.
- 2026-12-29T08:59Z Checked the merged main commit after npm ci. Tokens, screenshots, six help tests, Worker build and TypeScript passed. Reopened all seven browser views. D477 renders the service interface exception on mobile and desktop, and the footer links to it across the site.
- 2026-12-29T09:00Z The five local design branches now have the same D122 and D477 records, website license and package metadata. TypeScript and the notice inventory passed on each. The curated archive still publishes 18 entries with no broken links or source drift, so its footer opens D477 in the repository.
- 2026-12-29T09:02Z Built and opened all five local previews offscreen. Checked the developer page, the Cosmos feature tab and guide page 19 on phone and desktop. No browser errors or horizontal overflow in the sampled views.
  - Local preview commits are T1645 1d19488cd3, T1649 9c8509edb9, T1663 41bb7f0f2e, T1665 f349c3d3a7 and T1669 bf5a698ef. Design reviews stay open.
- 2026-12-29T09:02Z checked: Public website copy, legal/footer text, and RFD/licensing pages accurately reflect D477 (GPL-3.0-only repo default, kit/ under MIT OR Apache-2.0)
- 2026-12-29T09:02Z done

## Result

The website and preview tool use GPL-3.0-only on main at 4ca969258a. The footer identifies the Kit license and links to D477 for the exceptions. D122 points to its successor.

The web workflow, clean local build and notice inventory passed. The five design previews carry the same correction locally and remain in review.
