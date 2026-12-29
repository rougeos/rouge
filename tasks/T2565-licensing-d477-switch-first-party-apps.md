---
id: T2565
title: Licensing (D477): switch first-party apps/ to GPL-3.0-only
status: in-progress
owner: apps-coordinator
area: apps
created: 2026-12-29
updated: 2026-12-29T08:52Z
blocked: Kit must land T2563 after desktop 70. Then update the Apps license and manifests, the five workspace lockfile entries, the Files README and preview metadata, and run the notice checks.
---

## Goal

Decision D477 (owner, 2026-12-29, superseding D122) sets first-party apps under `apps/` to `GPL-3.0-only` (while `kit/` stays `MIT OR Apache-2.0` and external GPL code stays strictly separate so individual apps can still be relicensed later for cross-platform app stores).

Once Kit lands the shared `settings-notices.toml` / `notices.py` D477 scaffolding:

- Update `apps/` license files and manifests (`package.json`, `apps/app-store/catalog-reader/Cargo.toml`, and `apps/LICENSE` if needed) to `GPL-3.0-only`.
- Keep external GPL code out of Rouge-authored app files.
- Verify `kit/tests/ci/notices.py` stays green.

## Done when

- [ ] apps/ carries GPL-3.0-only license metadata across apps/LICENSE, package.json files, and apps/app-store/catalog-reader/Cargo.toml
- [ ] settings-notices.toml and license notice checks pass

## Log

- 2026-12-29T08:51Z assigned: apps-coordinator
- 2026-12-29T08:51Z started: Checking the app manifests against the scope of D477. The metadata change follows Kit’s shared license and notice checks in T2563.
- 2026-12-29T08:52Z Found five app package manifests and five matching workspace entries in the root npm lockfile, all marked MIT. The catalog reader also declares MIT. The Files README and the Files entry in Software’s preview repeat the old license. There is no apps/LICENSE yet.
  - Keep the third-party dependency entries and icon notices unchanged. I asked Kit to coordinate the shared lockfile and notice list before the Apps change.
- 2026-12-29T08:52Z blocked: Kit must land T2563 after desktop 70. Then update the Apps license and manifests, the five workspace lockfile entries, the Files README and preview metadata, and run the notice checks.
