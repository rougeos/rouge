---
id: T2563
title: Licensing (D477): root GPL-3.0-only, kit MIT OR Apache-2.0, desktop GPL-3.0-only, and notices checks
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-29
updated: 2026-12-29T08:56Z
---

## Goal

Decision D477 (owner, 2026-12-29, superseding D122) switches the repository default license to `GPL-3.0-only` while keeping the `kit/` app framework dual-licensed `MIT OR Apache-2.0`, with external GPL code kept strictly separate under its own `NOTICE`.

Kit owns the shared root scaffolding and license-check updates so the other areas can update their folders cleanly without breaking CI:

- Replace root `LICENSE` with `GPL-3.0-only` (and add a short header or README note pointing to `kit/`'s `MIT OR Apache-2.0` exception).
- Add `kit/LICENSE-MIT`, `kit/LICENSE-APACHE`, and `kit/LICENSE`, and update `kit/` Cargo/npm manifests to `MIT OR Apache-2.0`.
- Verify the boundary so nothing shipped to third-party app developers links or embeds GPL code (review `kit/system/` — which links `os/who` — and `kit/crates/core/src/password_calls.rs`'s `include_str!` of `.varlink` files).
- Update `desktop/` manifests to `GPL-3.0-only`.
- Update `settings-notices.toml`, `kit/tests/ci/notices.py`, and `kit/system/tests/spdx.py` to recognize Rouge's split license (`GPL-3.0-only` + `MIT OR Apache-2.0`) so `os`, `apps`, `mac`, and `branding` can flip their folders cleanly.

Schedule after Build 70 lands so nothing in flight is disturbed.

## Done when

- [ ] Root LICENSE is GPL-3.0-only (noting kit/ exception), and kit/ carries LICENSE-MIT, LICENSE-APACHE, and a short kit/LICENSE explaining MIT OR Apache-2.0
- [ ] kit/ crates and packages shipped to third-party app developers declare MIT OR Apache-2.0 and link zero GPL-3.0-only code (including checking kit/system/ and kit/crates/core/src/password_calls.rs)
- [ ] desktop/ crates and packages declare GPL-3.0-only
- [ ] settings-notices.toml, kit/tests/ci/notices.py, and kit/system/tests/spdx.py support the D477 split license cleanly and pass CI

## Log

- 2026-12-29T08:50Z assigned: kit-coordinator
- 2026-12-29T08:50Z The two borders are settled (lead, 2026-12-29).
  - Inside kit/, these are GPL-3.0-only: the desktop's shell (kit/apps/shell and shell-*), kit/apps/lock, kit/apps/tasks and kit/system. The rest of kit/ is MIT OR Apache-2.0, and the check refuses an import from it into one of those folders.
  - The services' interface files (os/**/*.varlink) are MIT OR Apache-2.0, each with its line at the top.
  - Work starts when the 70th build is on main.
- 2026-12-29T08:56Z Owner (2026-12-29) approved T2570 (2-stage move of kit/system/ -> desktop/system/, kit/apps/shell* + lock -> desktop/, kit/apps/tasks + website-shots -> tools/) ahead of T2563 so kit/ is 100% MIT OR Apache-2.0 with zero internal GPL carve-outs. Sequence T2563 right behind T2570 after Build 70 lands and kit-coordinator rotates.
