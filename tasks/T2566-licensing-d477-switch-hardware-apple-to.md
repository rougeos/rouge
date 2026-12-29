---
id: T2566
title: Licensing (D477): switch hardware/apple/ to GPL-3.0-only
status: done
owner: mac-coordinator
area: mac
created: 2026-12-29
updated: 2026-12-29T15:28Z
---

## Goal

Decision D477 (owner, 2026-12-29, superseding D122) sets the repository default license (including `hardware/apple/`) to `GPL-3.0-only`, while keeping external GPL code strictly separate with its own `NOTICE` and license text.

Once Kit lands the shared `settings-notices.toml` / `notices.py` D477 scaffolding:

- Update `hardware/apple/biometrics/LICENSE`, `hardware/apple/fwextract/LICENSE`, `hardware/apple/hil/LICENSE`, `hardware/apple/sep/LICENSE`, and their `Cargo.toml` license fields to `GPL-3.0-only`.
- Keep external GPL code strictly separate (including the Apple Silicon kernel fork, D195).
- Verify `kit/tests/ci/notices.py` and `os/tools/check-sources` pass.

## Done when

- [x] Rouge-authored hardware/apple/*/LICENSE files and Cargo.toml license fields declare GPL-3.0-only
- [x] External GPL code remains strictly separate with its own NOTICE and license text
- [x] settings-notices.toml and os/tools/check-sources pass

## Log

- 2026-12-29T08:50Z Acknowledged D477 (97e6830886). Queued behind T2563 (Kit shared root LICENSE + settings-notices.toml / notices.py scaffolding); will flip hardware/apple/*/LICENSE, Cargo.toml manifests, and docs to GPL-3.0-only as soon as T2563 lands.
- 2026-12-29T08:50Z assigned: mac-coordinator
- 2026-12-29T15:24Z started
- 2026-12-29T15:28Z checked: Rouge-authored hardware/apple/*/LICENSE files and Cargo.toml license fields declare GPL-3.0-only
- 2026-12-29T15:28Z checked: External GPL code remains strictly separate with its own NOTICE and license text
- 2026-12-29T15:28Z checked: settings-notices.toml and os/tools/check-sources pass
- 2026-12-29T15:28Z Switched hardware/apple/ to GPL-3.0-only (D477): replaced all 4 LICENSE files (biometrics, fwextract, hil, sep), updated both Cargo.toml manifests, flipped 23 SPDX headers (and added SPDX header to second-implementation.py), updated 4 READMEs and uboot-audit.md, and moved hardware/apple/*/LICENSE off the not-yet-switched block into Rouge's own code in settings-notices.toml. Verified: notices.py --files PASS, notices.py --under hardware PASS, os/tools/check-sources 43/43 PASS, fwextract 94/94 PASS, hil 56/56 PASS, sep second-implementation 64/64 PASS.
- 2026-12-29T15:28Z done

## Result

Switched all Rouge-authored files under hardware/apple/ to GPL-3.0-only and updated settings-notices.toml per D477; all notice, source, and unit checks pass.
