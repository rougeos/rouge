# Specs

One file per area. Each spec separates decisions from open questions.

| Spec | Area | Status |
| --- | --- | --- |
| [00-vision.md](00-vision.md) | Product vision, the seven pillars, the owner's refinements | Draft |
| [open-questions.md](open-questions.md) | Every open question and every decision | Maintained by the orchestrator |
| [01-base-system.md](01-base-system.md) | Comparative analysis of bases | Superseded by D18; kept as the record of alternatives |
| [02-desktop-environment.md](02-desktop-environment.md) | Compositor, UI toolkit, agent interface, agent desktops, GTK theme | Proposed, awaiting owner decision. Compositor proof done (section 10); UI framework proofs in progress on `spike/*` branches |
| [03-app-model.md](03-app-model.md) | Apps as Flatpaks: `~/apps/` layout, runtime cache, access rules | Decided: Flatpak (D21). Being revised for D32 to D34 (app data only in `apps/`, no shared cache) |
| [04-state-model.md](04-state-model.md) | Users, the three folders, per-user encryption, and what the machine may hold | Being revised for D32 to D34; its open points are Q6, Q48 to Q52, Q54, Q55 |
| [05-agent-runtime.md](05-agent-runtime.md) | Agent environments, isolation, safeguards | Partly decided (D23, D28), revised for D18 to D31. Open: Q20 to Q22, Q29, Q49, Q53, Q56 |
| [06-build-pipeline.md](06-build-pipeline.md) | Fedora bootc image slice, kept in `reference/fedora-bootc/` as the comparison baseline | Implemented in part: aarch64 builds; not bit-for-bit (one metadata string differs) |
| [07-from-source-base.md](07-from-source-base.md) | The from-source base: freedesktop-sdk, BuildStream, bootc delivery | Decided (D18); first two weeks planned in section 8 |
| [10-reactive-data.md](10-reactive-data.md) | How a SQLite database drives app UI reactively | Requirement recorded; design not started |

Planned, not yet written:

- Dev environments
- Agent manager app
