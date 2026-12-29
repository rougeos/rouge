---
id: T2621
title: Apple Silicon ANE clean-room ONNX-to-HWX compiler and small-model test suite (Cohere Transcribe)
status: in-progress
owner: mac-coordinator
area: mac
created: 2026-12-29
updated: 2026-12-29T14:00Z
parent: T605
---

## Goal

Owner direction (2026-12-29): run a background clean-room effort (using multiple isolated agents as needed) to build an open ONNX-to-HWX compiler for Apple Silicon Neural Engine (ANE), using Cohere's open speech-transcription ONNX model (D146, Q145) as the target workload alongside a robust progressive test suite of smaller ONNX models.

Keep strict clean-room separation between specification/analysis (Team A) and implementation/test-suite (Team B). Keep all downloaded models, clean-room specs, and local prototypes strictly under untracked build/ (and private wire-specs per D193/D195) — never commit hardware-interface observations or third-party model blobs to the public repo. Secondary to the primary M1 matrix push (T615).

## Done when

- [ ] Team A (clean-room spec): survey public open-source ANE Linux compiler/driver efforts (capabilities and licenses), inspect our kernel's ANE UAPI, fetch and profile the Cohere Transcribe ONNX model under build/, and write a self-contained clean-room functional spec
- [ ] Team B (clean-room implementer, spec-only): build a clean-room Rust ONNX-to-HWX compiler and progressive small-model ONNX test suite (single ops -> fused blocks -> tiny CNN/MLP -> tiny Conformer -> Cohere Transcribe encoder lowering) with CPU golden reference checks under build/
- [ ] Deliver an audited integration plan for os-coordinator review (confined non-root OS service + bare-metal M1 verification against CPU golden outputs)

## Log

- 2026-12-29T13:52Z Phase 1 started: launching Team A (clean-room specification and model analysis) to survey public open-source ANE compiler/driver projects, check local kernel UAPI availability, profile the public Cohere Transcribe ONNX model, and author the clean-room functional specification under untracked build/t2621/spec/.
- 2026-12-29T13:52Z Owner direction (2026-12-29): add repeatable performance comparison tooling so we can measure compile time, inference latency, real-time factor, memory, and power against macOS (goal: match or beat macOS). Sent updated requirement to the background clean-room subagent (all local measurements kept untracked under build/t2621/bench/).
- 2026-12-29T13:52Z Scope updated: folded repeatable performance benchmarking and macOS parity comparison harness (JSONL schema, compile/load/latency/RTFx/RSS/power/parity metrics, and cross-backend comparator under build/t2621/bench/) into Phase 1 spec and Phase 3 implementation.
- 2026-12-29T14:00Z Phase 1 & Phase 2 complete: Team A authored 5 clean-room specification documents under untracked build/t2621/spec/ and profiled public Apache-2.0 Cohere Transcribe ONNX graphs (98.9%–99.7% encoder compute-node eligibility after static chunk specialization). Clean-room gate passed. Launching Phase 3: isolated Team B to implement the clean-room Rust compiler, progressive small-model test suite, and benchmark/parity harness under build/t2621/.
