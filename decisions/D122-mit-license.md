---
id: D122
title: The license is MIT, for now
status: superseded
date: 2026-12-11
decided_by: owner
supersedes: []
superseded_by: [D477]
refined_by: [D193, D195, D221, D423, D438]
specs:
  - specs/02-desktop-environment.md
---

# D122: The license is MIT, for now

The project's code is released under the MIT license, for now. Code from GPL-licensed projects stays reference only.

**Status:** decided on 2026-12-11 by the owner. "For now" is the owner's wording. It closed open question Q12. A `LICENSE` file with the MIT text is at the repository root.

## Context

The owner had said the project is "probably open source" ([D2](D002-product-for-others.md)). The license mattered for code reuse:

- **GPL-3.0** would allow copying code from niri and COSMIC's compositor, which are GPL-3.0. It requires anyone who distributes a changed version to publish its source under the same terms.
- **A permissive license** (MIT or Apache-2.0) lets others reuse our code with few conditions, keeps Olo's MIT code usable, and suits a wider audience. It means GPL code cannot be copied in.

The orchestrator first leaned to GPL-3.0. The owner asked what Universal Blue does. Read from each project's repository on 2026-12-11: Universal Blue's images are Apache-2.0; freedesktop-sdk and GNOME's OS build are MIT; Smithay is MIT; niri and COSMIC's compositor are GPL-3.0; COSMIC's toolkit is MPL-2.0. The orchestrator then suggested Apache-2.0 for the OS build and deciding the desktop's license later.

## Options considered

1. GPL-3.0.
2. Apache-2.0 for the OS build, the desktop later. The orchestrator's last suggestion.
3. MIT. Chosen.

## Why

The owner: "Ok. Let's do MIT for now." No further reason was given.

## Costs and accepted consequences

- Code from GPL projects (niri, COSMIC's compositor) stays reference only: it can be read, not copied.
- MIT, unlike Apache-2.0, has no explicit patent grant. This was not discussed.
- "For now" leaves room to change. Changing the license later is harder once others have contributed code.

## Supersedes and superseded by

Supersedes nothing. It closed Q12. Superseded by [D477](D477-gpl3-with-permissive-kit-and-cla.md) on 2026-12-29 (split license: `GPL-3.0-only` default, `kit/` under `MIT OR Apache-2.0`, external GPL kept separate, and a CLA for relicensing).

## Where the detail lives

- [02-desktop-environment.md](../specs/02-desktop-environment.md): which compositor projects are GPL and what that meant for code reuse.
- The `LICENSE` file at the repository root.
