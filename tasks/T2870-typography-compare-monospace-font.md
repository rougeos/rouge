---
id: T2870
title: Typography — Compare monospace font candidates (Fira Code, JetBrains Mono, and open alternatives)
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-31
updated: 2026-12-31T05:21Z
---

## Goal

Set up a focused Open Preview comparison of monospace font candidates so the owner can choose the system monospace font (currently Fira Code with ligatures off, chosen 'for now' in D62).

Owner, 2026-12-30:

Can we setup a comparison of fira code and jetbrains mono so that I can make a call? I'm having second thoughts. And feel free to include other open fonts.

Include Fira Code (current baseline), JetBrains Mono, and a curated set of strong open-source (SIL OFL 1.1 / Apache-2.0) monospace fonts such as Geist Mono, IBM Plex Mono, Commit Mono, and Monaspace Neon (all with ligatures off by default, regular + medium/semibold/bold weights).

Show realistic contexts in both light and dark mode, with both an in-place font switcher (to feel height, weight, and width differences directly) and side-by-side comparison cards:
- Terminal view at 11 pt and 12 pt (shell prompt, git status, compiler output, box-drawing/alignment, 0O1lI disambiguation)
- Code blocks at 12 pt and 13 pt (Rust and TypeScript snippets with dense punctuation and numbers)
- Inline monospace mixed inside ordinary Inter sentences at 11, 13, and 14 pt on the same baseline (connecting directly to T2864)

Keep candidate font files on the preview branch only until the owner decides; if the owner picks a new font, track updating kit/fonts/files/, D62/D97/D98, fontconfig, and web/ separately or as the follow-up step.

## Done when

- [ ] Publish a focused Open Preview canvas entry comparing Fira Code, JetBrains Mono, and curated open-source monospace alternatives in Terminal, code, and inline-with-Inter contexts (light and dark, in-place toggle + side-by-side).
- [ ] Note each candidate's license, x-height / cap-height match against Inter, weight/italic coverage, and box-drawing / symbol coverage in the thread.
- [ ] Record the owner's font choice and update D62 (and follow-up rollout tasks if switching from Fira Code).
