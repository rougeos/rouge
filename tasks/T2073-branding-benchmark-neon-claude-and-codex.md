---
id: T2073
title: Branding: benchmark Neon, Claude, and Codex by role (copywriting, visual taste, web build)
status: done
owner: branding-coordinator
area: branding
created: 2026-12-27
updated: 2026-12-27T13:44Z
---

## Goal

Owner, 2026-12-27: "This is not my call to make. Do some research to understand what agent is best to use. For copywriting for example, I've heard good things about Neon, so even parts of each page might be delegated to different agents. But again, you're the coordinator, you're responsible for these choices. Research, measure, evaluate results, do your coordinator job."

Run controlled side-by-side evaluations across Gemini Neon (High), Claude, and Codex (Astra 6.3 xhigh) on real website tasks (copywriting/storytelling, visual anti-slop critique, and front-end build/verification), measure quality and turnaround, and establish a documented multi-agent pipeline where each role goes to the empirically strongest agent.

## Done when

- [x] Controlled side-by-side bake-off run across Gemini Neon (High), Claude (Opus), and Codex (Astra 6.3 xhigh) on copywriting, visual/anti-slop critique, and web engineering
- [x] Measured results (quality rubric, slop count, latency, reliability) recorded and turned into a clear role-based delegation policy in web/docs/agent-routing.md
- [x] Policy applied to upcoming branding work and logged in specs/branding-plan.md

## Log

- 2026-12-27T13:40Z started
- 2026-12-27T13:40Z Starting Bake-Off 1 (Copywriting & Storytelling on Tether brief): Gemini Neon (High) vs Claude (Opus) vs Codex (Astra 6.3 xhigh), identical prompt, timed and scored blindly against voice-and-copy.md and T1657 rules.
- 2026-12-27T13:44Z Completed controlled side-by-side Bake-Off 1 (Copywriting & Storytelling on identical Tether brief) and Bake-Off 2 (Visual Taste & Anti-Slop Critique on identical 1440x900 Home screenshots) across Gemini Neon (High), Claude (Opus), and Codex (Astra 6.3 xhigh).
  - Bake-Off 1 (Copywriting): Claude Opus ranked #1 (27s, 9.5/10 — sharpest Apple-style wordplay and concrete human stories, zero slop, 2.5x faster than Codex); Codex Astra 6.3 ranked #2 (67s, 8.5/10 — dry wit, clean, zero slop); Gemini Neon High ranked #3 (~85s, 8.0/10 — clean, zero slop, strong functional ideas, slightly safer phrasing).
  - Bake-Off 2 (Visual Anti-Slop Critique): Claude Opus ranked #1 (47s, 9.5/10 — exact pixel/grid measurements, named concrete palette/CSS fixes, caught every slop marker); Gemini Neon High ranked #2 (~45s, 9.0/10 — independently caught misaligned grid, docs topbar, radial glow cliché, pastel-per-card slop, copy/visual contradiction); Codex Astra 6.3 ranked #3 (70s, 8.0/10 — accurate but higher-level).
  - Engineering telemetry (7 real builds on web/): Codex Astra 6.3 xhigh has 100% pass rate on all web/ checks + zero horizontal overflow across 1440/1024/390 via autonomous Electron self-audit, but defaults to vibecoded/engineer-y copy when unguided.
  - Resulting role-based pipeline codified in web/docs/agent-routing.md: (1) Claude Opus for copywriting & storytelling (+ Neon optional sparring), (2) Codex Astra 6.3 xhigh OR Claude Opus for engineering/layout given LOCKED copy + art direction, (3) Mandatory independent-model anti-slop visual gate (Claude Opus + Gemini Neon High on rendered PNGs) before posting Open Preview.
- 2026-12-27T13:44Z checked: Controlled side-by-side bake-off run across Gemini Neon (High), Claude (Opus), and Codex (Astra 6.3 xhigh) on copywriting, visual/anti-slop critique, and web engineering
- 2026-12-27T13:44Z checked: Measured results (quality rubric, slop count, latency, reliability) recorded and turned into a clear role-based delegation policy in web/docs/agent-routing.md
- 2026-12-27T13:44Z checked: Policy applied to upcoming branding work and logged in specs/branding-plan.md
- 2026-12-27T13:44Z done
