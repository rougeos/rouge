---
id: D477
title: The repository is GPL-3.0-only, with kit under MIT OR Apache-2.0, external GPL kept separate, and a CLA for relicensing
status: decided
date: 2026-12-29
decided_by: owner
supersedes: [D122]
superseded_by: []
refined_by: []
specs:
  - specs/02-desktop-environment.md
  - specs/13-app-framework.md
---

# D477: The repository is GPL-3.0-only, with kit under MIT OR Apache-2.0, external GPL kept separate, and a CLA for relicensing

The repository defaults to `GPL-3.0-only` (covering the OS, compositor, shell, services, first-party apps, Apple Silicon hardware code, website, tools, specs, and docs), while the app framework in `kit/` is dual-licensed `MIT OR Apache-2.0`. External GPL-licensed code stays strictly separate from Rouge-authored code with its own `NOTICE` and license text, and external contributions will require a Contributor License Agreement (CLA) granting relicensing rights.

**Status:** decided on 2026-12-29 by the owner. Supersedes [D122](D122-mit-license.md).

## Context

[D122](D122-mit-license.md) put the repository under MIT "for now" at the start of the project. As the custom Rust compositor, desktop shell, system services, and first-party apps matured, the owner revisited licensing to prevent a third party (such as a hardware vendor or OEM) from taking Rouge's OS, desktop, and apps into a closed-source fork without sharing improvements back.

At the same time, Rouge wants third-party commercial and closed-source apps to build natively on its UI framework (`kit/`), and wants to keep the option to publish first-party apps cross-platform (including on app stores whose terms conflict with `GPL-3.0-only`, such as the Apple App Store) or enter commercial licensing deals later.

## Options considered

1. **Stay MIT (or move wholly to Apache-2.0).** Lowest contributor friction and adds Apache-2.0's patent grant, but allows closed-source forks of the OS, compositor, and apps.
2. **GPL-3.0-only across the entire repository.** Blocks closed forks everywhere, but prevents closed-source third-party apps from linking against `kit/`.
3. **Split license with strict separation of external GPL code and a CLA (chosen).**
   - Default repository license: `GPL-3.0-only` (`os/`, `desktop/`, `apps/`, `hardware/`, `web/`, `tools/`, `specs/`, `decisions/`, `agents/`, `tasks/`, `reports/`, `lab/`). Desktop shell apps (`kit/apps/shell*`, `kit/apps/lock`), `kit/system/`, and internal tools (`kit/apps/tasks`, `kit/apps/website-shots`) move out of `kit/` into `desktop/` and `tools/` (T2570) so the directory boundary matches the license 1-to-1.
   - App framework (`kit/`) and OS service interface schemas (`os/**/*.varlink`): dual-licensed `MIT OR Apache-2.0` (`kit/LICENSE-MIT`, `kit/LICENSE-APACHE`, plus an SPDX header on each `.varlink` file), keeping anything shipped to third-party app developers (and service interface definitions apps speak to) free of GPL dependencies. Service implementations behind those `.varlink` files stay `GPL-3.0-only`, and kernel-loaded code (such as `os/system-programs/rule.bpf.c`) stays `MIT OR GPL-2.0-only` (D438) for Linux GPLv2 compatibility.
     The same holds for the compositor's window protocols (`desktop/compositor/protocols/*.xml`) and the interfaces' examples (`os/**/examples.jsonl`): the framework generates its client code from the one and tests itself with the other (lead coordinator, 2026-12-29).
     And the library that translates for a Mac's video decoder (`os/video-translator`): it is loaded into apps, closed ones too, which is why we write it ourselves ([D444](D444-our-own-translator-to-a-macs-video-decoder.md); lead coordinator, 2026-12-29).
   - External GPL code: kept strictly separate, never mixed into Rouge-authored source files, each carrying its own `NOTICE` and license text.
   - CLA: require a Contributor License Agreement before accepting external pull requests, allowing the project owner to relicense Rouge-authored code (for example, individual first-party apps for cross-platform app stores) down the road.

## Why

- **Blocks closed forks of the OS, desktop, and apps:** `GPL-3.0-only` requires anyone who distributes modified binaries of the OS, compositor, services, apps, or website to publish their source under the same terms, without auto-opting into a future `GPL-4.0`.
- **Protects the third-party app ecosystem:** Dual-licensing `kit/` as `MIT OR Apache-2.0` matches Rust ecosystem norms, adds Apache-2.0's explicit patent grant and defensive patent retaliation, lets commercial third-party apps ship on Rouge, and remains one-way compatible with `GPL-3.0-only` apps and desktop components.
- **Preserves future relicensing freedom:** Keeping external GPL code strictly separate from Rouge-authored files and adding a CLA before external contributions arrive ensures Rouge retains clean copyright/relicensing rights over its own apps and components if cross-platform app-store distribution requires a different license later.
- **Simplicity:** Making `GPL-3.0-only` the root default with `kit/` as the single permissive exception avoids per-directory ambiguity across tooling, website, and docs.

## Costs and accepted consequences

- **Prior commits remain MIT:** Because `rougeos/rouge` was already public under MIT, commits published before the license switch remain available under MIT to anyone who already holds them; history is not rewritten. The new license governs the repository going forward.
- **CLA friction:** Requiring a CLA adds friction for outside open-source contributors compared to a permissive repo with no CLA. Legal review of the CLA text is needed before external pull requests are accepted.
- **Boundary discipline:** `kit/` crates and packages shipped to third-party app developers must never link or embed `GPL-3.0-only` code; CI license checks (`settings-notices.toml`, `kit/tests/ci/notices.py`, `os/tools/check-sources`) must enforce this split.
- **External GPL stays separate:** Even though the root repo is now `GPL-3.0-only`, code from external GPL projects is still not mixed into Rouge-authored files, specifically to protect relicensing flexibility.

## Supersedes and superseded by

Supersedes [D122](D122-mit-license.md).

## Where the detail lives

- [02-desktop-environment.md](../specs/02-desktop-environment.md): compositor and desktop architecture.
- [13-app-framework.md](../specs/13-app-framework.md): the `kit/` app framework boundary.
- [D139](D139-open-source-product-standard.md): commercial product standard and closed cloud services.
- `settings-notices.toml`, `kit/tests/ci/notices.py`, and `os/tools/own-elements`: automated license notice checks.
