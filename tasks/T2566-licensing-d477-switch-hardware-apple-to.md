---
id: T2566
title: Licensing (D477): switch hardware/apple/ to GPL-3.0-only
status: queued
owner: mac-coordinator
area: mac
created: 2026-12-29
updated: 2026-12-29T08:50Z
---

## Goal

Decision D477 (owner, 2026-12-29, superseding D122) sets the repository default license (including `hardware/apple/`) to `GPL-3.0-only`, while keeping external GPL code strictly separate with its own `NOTICE` and license text.

Once Kit lands the shared `settings-notices.toml` / `notices.py` D477 scaffolding:

- Update `hardware/apple/biometrics/LICENSE`, `hardware/apple/fwextract/LICENSE`, `hardware/apple/hil/LICENSE`, `hardware/apple/sep/LICENSE`, and their `Cargo.toml` license fields to `GPL-3.0-only`.
- Keep external GPL code strictly separate (including the Apple Silicon kernel fork, D195).
- Verify `kit/tests/ci/notices.py` and `os/tools/check-sources` pass.

## Done when

- [ ] Rouge-authored hardware/apple/*/LICENSE files and Cargo.toml license fields declare GPL-3.0-only
- [ ] External GPL code remains strictly separate with its own NOTICE and license text
- [ ] settings-notices.toml and os/tools/check-sources pass

## Log

- 2026-12-29T08:50Z Acknowledged D477 (97e6830886). Queued behind T2563 (Kit shared root LICENSE + settings-notices.toml / notices.py scaffolding); will flip hardware/apple/*/LICENSE, Cargo.toml manifests, and docs to GPL-3.0-only as soon as T2563 lands.
- 2026-12-29T08:50Z assigned: mac-coordinator
