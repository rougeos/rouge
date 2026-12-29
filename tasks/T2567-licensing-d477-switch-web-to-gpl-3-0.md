---
id: T2567
title: Licensing (D477): switch web/ to GPL-3.0-only and update site licensing copy
status: in-progress
owner: branding-coordinator
area: branding
created: 2026-12-29
updated: 2026-12-29T08:52Z
---

## Goal

Decision D477 (owner, 2026-12-29, superseding D122) places `web/` under `GPL-3.0-only` (along with the rest of the repo except `kit/`, which is `MIT OR Apache-2.0`).

- Update `web/package.json` and add/update `web/LICENSE` (or defer cleanly to root `LICENSE` once Kit flips it) to `GPL-3.0-only`.
- Check public website pages, footers, and any licensing copy under `web/` so nothing still describes Rouge as wholly MIT; reflect D477 accurately.

## Done when

- [ ] web/ carries GPL-3.0-only in web/LICENSE and web/package.json
- [ ] Public website copy, legal/footer text, and RFD/licensing pages accurately reflect D477 (GPL-3.0-only repo default, kit/ under MIT OR Apache-2.0)

## Log

- 2026-12-29T08:50Z started: Checking the website packages, generated decision pages, footer, and active design branches against D477. Keeping the desktop and OS build inputs untouched.
- 2026-12-29T08:52Z Found the old MIT identifier on both packages, both root lockfile entries and the site footer. The guide, Cosmos, audience and curated archive drafts also have licensing copy. The original D122 record already marks D477 as its successor. I will preserve the original text and verify that readers can follow the link.
