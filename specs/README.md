# Specs

One file per area. Each spec separates decisions from open questions.

| Spec | Area | Status |
| --- | --- | --- |
| [00-vision.md](00-vision.md) | Product vision, the seven pillars, the owner's refinements | Draft |
| [open-questions.md](open-questions.md) | Every open question and every decision | Maintained by the orchestrator |
| [01-base-system.md](01-base-system.md) | Comparative analysis of bases | Superseded by D18; kept as the record of alternatives |
| [02-desktop-environment.md](02-desktop-environment.md) | Compositor, UI toolkit, agent interface, agent desktops, GTK theme | Proposed, awaiting owner decision. Compositor proof done (section 10); UI framework proofs in progress on `spike/*` branches |
| [03-app-model.md](03-app-model.md) | Flatpak or OCI, `~/apps/` layout | Decided: Flatpak (D21). Layout and access rules to be revised for D22 to D25 |
| [04-state-model.md](04-state-model.md) | Users, the three folders, per-user encryption, and what the machine may hold | Revised for D22 to D28; its open points are Q6, Q14 and Q47 to Q52 |
| [05-agent-runtime.md](05-agent-runtime.md) | Agent environments, isolation, safeguards | Proposed, awaiting owner decision |
| [06-build-pipeline.md](06-build-pipeline.md) | Fedora bootc image slice, kept in `reference/fedora-bootc/` as the comparison baseline | Implemented in part: aarch64 builds; not bit-for-bit (one metadata string differs) |
| [07-from-source-base.md](07-from-source-base.md) | The from-source base: freedesktop-sdk, BuildStream, bootc delivery | Decided (D18); first two weeks planned in section 8 |
| [10-reactive-data.md](10-reactive-data.md) | How a SQLite database drives app UI reactively | Requirement recorded; design not started |

Planned, not yet written:

- Dev environments
- Agent manager app
