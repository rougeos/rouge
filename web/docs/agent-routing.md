# Branding & Website Multi-Agent Delegation Policy

Measured benchmark and role-routing playbook for `web/` (`T2073`, 2026-12-27). Every stage of a page goes to the agent that empirically performs best at that role rather than handing copy, art direction, engineering, and visual critique to a single generalist.

## Measured Bake-Off Results (2026-12-27)

### Bake-Off 1 — Product Copywriting & Storytelling
Identical standalone product brief (`Tether` continuity app) scored blindly against `web/docs/voice-and-copy.md` and `T1657` rules (present tense, concrete human stories, 2–6 word Apple-style taglines, zero AI slop):

| Agent | Latency | Slop / Rule Violations | Score | Observed Strength |
| --- | --- | --- | --- | --- |
| **Claude Opus** (`claude -p --model opus`) | **27 s** | 0 | **9.5 / 10** | Fastest; sharpest wordplay (`Drop everything.`, `Copy that. Over here.`, `Let sleeping phones lie.`), warmest specific human stories |
| **Codex Astra 6.3** (`codex exec`) | 67 s | 0 | 8.5 / 10 | Dry, punchy humor (`Six digits. No memory test.`); slower than Claude |
| **Gemini Neon High** (`Gemini Neon (High)`) | ~85 s | 0 | 8.0 / 10 | Clean, zero slop, strong functional angles (`Calls hold the music.`, `No cloud detours.`), slightly more literal phrasing |

### Bake-Off 2 — Visual Taste & Anti-Slop Critique
Identical `1440×900` rendered screenshots of the Home page evaluated for visual craft, hierarchy, grid discipline, and AI-slop markers:

| Agent | Latency | Score | Observed Strength |
| --- | --- | --- | --- |
| **Claude Opus** (`claude -p --model opus`) | **47 s** | **9.5 / 10** | Exact pixel/grid measurements, surgical CSS/palette prescriptions, immediately caught pastel-per-card slop and copy/screenshot mismatch |
| **Gemini Neon High** (`Gemini Neon (High)`) | **~45 s** | **9.0 / 10** | Independent model family; caught broken horizontal grid alignment, docs-template topbar, radial glow cliché, and clipart inconsistency |
| **Codex Astra 6.3** (`codex exec`) | 70 s | 8.0 / 10 | Accurate high-level diagnosis (`y=462` hero drop, yellow haze); less prescriptive CSS/art direction |

### Engineering & Self-Audit Telemetry (Real `web/` Builds)
- **Codex Astra 6.3 (`xhigh`):** 7 end-to-end builds (`T1645`, `T1649` v2/v3, `T1663` v2, `T1665`, `T1669` v2/v3); 100% pass rate across all `web/` checks (`test:help`, `check:tokens`, `check:shots`, `check:rfds`, `typecheck`, `build`) and 0 horizontal overflow across `1440 / 1024 / 390` via autonomous headless Electron audit. Main weakness: when left to invent copy and art direction unguided, slips into engineer-y phrasing or AI pastel/glow clichés.

## Role-Based Pipeline (Default for All New & Revised `web/` Work)

1. **Stage 1 — Copywriting & Storytelling (`Claude Opus`, optional `Gemini Neon High` headline sparring):**
   - Produce locked present-tense marketing copy, witty 2–6 word taglines, and section story beats *before* engineering starts (~30 s).
2. **Stage 2 — Implementation & Responsive Verification (`Codex Astra 6.3 xhigh` or `Claude Opus`):**
   - Build strictly against the **locked Stage 1 copy**, our non-grey editorial visual system, `kit/docs/component-style.md` hygiene, and mandatory headless Electron screenshots across `1440 / 1024 / 390` in both Light and Dark modes.
   - Continue testing `Claude Opus` on scoped UI builds so engineering reliability stays empirically measured across both harnesses.
3. **Stage 3 — Independent Anti-Slop Visual Gate (`Gemini Neon High` + `Claude Opus`, NEVER the builder alone):**
   - Before posting any Open Preview to Tasks, feed the rendered `1440×900` and `390×844` PNGs to an independent model family (different from whoever built Stage 2) for a ~45 s anti-slop, grid-alignment, and visual-craft audit. Fix any real flaw before the owner sees the preview.
- **Visual Craft Standard:** Every Stage-2 build and Stage-3 visual gate also enforces [web/docs/pro-design-craft.md](pro-design-craft.md) (optical typography, concentric radii, 90% neutral tonal surfaces, multi-layered window elevation, zero rainbow gradient box/icon spam, and 10-point studio audit).
