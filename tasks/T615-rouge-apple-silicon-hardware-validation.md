---
id: T615
title: Rouge Apple Silicon hardware validation matrix and 100% M1/M5 support scorecard
status: in-progress
owner: mac-coordinator
area: mac
created: 2026-12-23
updated: 2026-12-23T04:51Z
---

## Goal

Build Rouge's own automated hardware validation matrix and regression runner under hardware/apple/hil/ (inspired by aurora-silicon/hardware-validation, 100% MIT, integrated with rouge-hil.py), targeting 100% hardware feature support on M1 and M5 Macs.

Owner direction (2026-12-22):
- 'Also we can probably benefit from this: https://github.com/aurora-silicon/hardware-validation'
- 'It would be cool to hit 100% support. At least for M1 and M5 for now'

Tracks every applicable hardware feature on M1 (47 features, starting with J313) and M5 (58 features, starting with M5 MacBook Air) against our pinned Rouge image and kernel revision, runs automated checks via rouge-hil.py with reproducible receipts, renders a live Markdown support scorecard (hardware/apple/hil/SUPPORT.md), and maps every non-passing cell to its owning task so we systematically burn down every gap to 100% and catch regressions on every rebase.

## Done when

- [ ] Declarative feature/board matrix schema and automated check hooks added to hardware/apple/hil/ covering all 47 M1 features and 58 M5 features (with unit tests in test_rouge_hil.py)
- [ ] Rendered hardware/apple/hil/SUPPORT.md scorecard generated from real M1 bare-metal sweep receipts on our landed image, with every gap mapped to an active task
- [ ] M1 reaches 100% support across all applicable hardware features on bare-metal Rouge, and M5 reaches 100% once M5 bring-up (T597, T599, T600, T603, T605) is tested on hardware

## Log

- 2026-12-23T04:51Z started
- 2026-12-23T04:51Z Owner approved starting T615 (2026-12-22: 'Go for it.'). Delegating declarative M1/M5 feature matrix, expanded rouge-hil.py automated probes, and SUPPORT.md scorecard generator in build/worktrees/hil-matrix.
