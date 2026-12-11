# Specs

One file per area. Each spec separates decisions from open questions.

| Spec | Area | Status |
| --- | --- | --- |
| [00-vision.md](00-vision.md) | Product vision, the seven pillars, the owner's refinements | Draft |
| [open-questions.md](open-questions.md) | Every open question and every decision | Maintained by the orchestrator |
| [01-base-system.md](01-base-system.md) | Base system, update model, reproducibility | Decided: Fedora image mode (bootc). Under review, see Q38 |
| [02-desktop-environment.md](02-desktop-environment.md) | Compositor, UI toolkit, agent interface, agent desktops, GTK theme | Proposed, awaiting owner decision. Compositor proof done (section 10); UI framework proofs in progress on `spike/*` branches |
| [03-app-model.md](03-app-model.md) | Flatpak or OCI, `~/apps/` layout | Proposed, awaiting owner decision |
| [04-state-model.md](04-state-model.md) | Filesystem layout, user model, statelessness | Proposed, awaiting owner decision |
| [05-agent-runtime.md](05-agent-runtime.md) | Agent environments, isolation, safeguards | Proposed, awaiting owner decision |
| 06-build-pipeline.md | Image build, pinning, reproducibility probe, CI | In progress |
| [07-from-source-base.md](07-from-source-base.md) | What a from-source base (freedesktop-sdk, BuildStream) would mean for us | Proposed, awaiting owner decision (Q38) |
| [10-reactive-data.md](10-reactive-data.md) | How a SQLite database drives app UI reactively | Requirement recorded; design not started |

Planned, not yet written:

- Dev environments
- Agent manager app
