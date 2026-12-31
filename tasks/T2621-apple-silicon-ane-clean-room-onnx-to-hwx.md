---
id: T2621
title: Apple Silicon ANE clean-room ONNX-to-HWX compiler and small-model test suite (Cohere Transcribe)
status: in-progress
owner: mac-coordinator
area: mac
created: 2026-12-29
updated: 2026-12-31T03:47Z
parent: T605
---

## Goal

Owner direction (2026-12-29): run a background clean-room effort (using multiple isolated agents as needed) to build an open ONNX-to-HWX compiler for Apple Silicon Neural Engine (ANE), using Cohere's open speech-transcription ONNX model (D146, Q145) as the target workload alongside a robust progressive test suite of smaller ONNX models.

Keep strict clean-room separation between specification/analysis (Team A) and implementation/test-suite (Team B). Keep all downloaded models, clean-room specs, and local prototypes strictly under untracked build/ (and private wire-specs per D193/D195) — never commit hardware-interface observations or third-party model blobs to the public repo. Secondary to the primary M1 matrix push (T615).

## Done when

- [x] Team A (clean-room spec): survey public open-source ANE Linux compiler/driver efforts (capabilities and licenses), inspect our kernel's ANE UAPI, fetch and profile the Cohere Transcribe ONNX model under build/, and write a self-contained clean-room functional spec
- [x] Team B (clean-room implementer, spec-only): build a clean-room Rust ONNX-to-HWX compiler and progressive small-model ONNX test suite (single ops -> fused blocks -> tiny CNN/MLP -> tiny Conformer -> Cohere Transcribe encoder lowering) with CPU golden reference checks under build/
- [ ] Deliver an audited integration plan for os-coordinator review (confined non-root OS service + bare-metal M1 verification against CPU golden outputs)

## Log

- 2026-12-29T13:52Z Phase 1 started: launching Team A (clean-room specification and model analysis) to survey public open-source ANE compiler/driver projects, check local kernel UAPI availability, profile the public Cohere Transcribe ONNX model, and author the clean-room functional specification under untracked build/t2621/spec/.
- 2026-12-29T13:52Z Owner direction (2026-12-29): add repeatable performance comparison tooling so we can measure compile time, inference latency, real-time factor, memory, and power against macOS (goal: match or beat macOS). Sent updated requirement to the background clean-room subagent (all local measurements kept untracked under build/t2621/bench/).
- 2026-12-29T13:52Z Scope updated: folded repeatable performance benchmarking and macOS parity comparison harness (JSONL schema, compile/load/latency/RTFx/RSS/power/parity metrics, and cross-backend comparator under build/t2621/bench/) into Phase 1 spec and Phase 3 implementation.
- 2026-12-29T14:00Z Phase 1 & Phase 2 complete: Team A authored 5 clean-room specification documents under untracked build/t2621/spec/ and profiled public Apache-2.0 Cohere Transcribe ONNX graphs (98.9%–99.7% encoder compute-node eligibility after static chunk specialization). Clean-room gate passed. Launching Phase 3: isolated Team B to implement the clean-room Rust compiler, progressive small-model test suite, and benchmark/parity harness under build/t2621/.
- 2026-12-29T14:29Z Phase 3 complete (all artifacts strictly under untracked build/t2621/, ~35 MB total, zero tracked repo edits):
  - Team A clean-room spec complete (5 docs under build/t2621/spec/): open-source ANE survey & licenses, local kernel accel UAPI inventory, Cohere Transcribe 03-2026 & 2.0 ONNX profiles (Apache-2.0), target compilation spec, progressive test ladder spec, and repeatable benchmark/parity harness spec.
  - Team B clean-room pure-Rust compiler workspace complete (build/t2621/compiler/, zero external crate deps, MIT OR Apache-2.0): onnx-frontend, ane-ir, ane-h13, ane-verify, and ane-bench CLI + 3 public-API benchmark adapters under build/t2621/bench/adapters/.
  - Verification: cargo test --release --workspace passes 17/17 tests with zero warnings (all 14 Level 0 single ops + all 4 Level 1 fused blocks pass golden parity with cosine_sim >= 0.999989 and zero non-finites; 5/5 negative structural validation tests pass).
  - Level 2 real Cohere Transcribe ONNX compilation & partitioning: Transcribe 2.0 encoder reaches 98.81% ANE compute-node coverage (conservative) / 99.61% (decomposed) with 0 structural validation errors; Transcribe 03-2026 FP16 encoder reaches 99.93%; Transcribe 2.0 merged decoder routes 100% cleanly to GPU/CPU fallback.
  - Benchmark & parity harness verified end-to-end (20/20 parity pass across Levels 0–2 locally); ready for os-coordinator confinement/service review and bare-metal M1 + macOS parity benchmarking once the M1 matrix release window opens.
- 2026-12-29T21:23Z checked: Team A (clean-room spec): survey public open-source ANE Linux compiler/driver efforts (capabilities and licenses), inspect our kernel's ANE UAPI, fetch and profile the Cohere Transcribe ONNX model under build/, and write a self-contained clean-room functional spec
- 2026-12-29T21:23Z checked: Team B (clean-room implementer, spec-only): build a clean-room Rust ONNX-to-HWX compiler and progressive small-model ONNX test suite (single ops -> fused blocks -> tiny CNN/MLP -> tiny Conformer -> Cohere Transcribe encoder lowering) with CPU golden reference checks under build/
- 2026-12-29T21:23Z Verified Team A clean-room spec (5 docs under build/t2621/spec/) and Team B zero-dependency pure-Rust compiler + progressive small-model ONNX test suite + macOS parity benchmark harness (17/17 cargo test --release PASS, 99.61% Cohere Transcribe 2.0 encoder ANE coverage, 0 warnings, 35 MB total under build/t2621/). Item 3 (os-coordinator security/service review and bare-metal M1 verification) queued behind the primary M1 matrix release window.
- 2026-12-30T00:15Z Aligned with os-coordinator (#18978) on the ANE security and service contract for D146 dictation: dedicated non-root OS service in os/services/ (root:rouge-accel 0660, no uaccess, no Flatpak access, audio via fd, one worker per job), Rouge-signed/AOT-compiled models only, ane.ko blacklisted by default until both outside security reviews and unprivileged/Flatpak refusal tests pass, H14+ kept out until tested, and GPL-3.0-only (D477) + independent D193 audit before any tracked landing.
- 2026-12-30T00:25Z Waiting on build/locks/heavy (slots=1, >10 min behind earlier jobs) to run the 3 ANE KUnit test suites on rouge-apple-7.4.0-rev9.
- 2026-12-30T00:35Z Completed bounded prep deliverables:
  - ANE KUnit on rouge-apple-7.4.0-rev9 (arm64, all 3 configs): 527 ANE tests ran (526 passed, 0 failed, 1 skipped for 16K pages); 546 total incl. Apple core suites (544 passed, 2 skipped, 0 errors). Build dir cleaned.
  - Cross-compiled aarch64 ane-bench release binary to build/t2621/aarch64/ane-bench (1.6M, zero external crates, glibc max symbol 2.34 <= Platform 2.44 via check-helper).
  - Audited Apple kernel Kconfig/modprobe/lockdown for DRM_ACCEL_ANE + INET_DIAG + os-coordinator #18978 conditions (flagged apple-isp.ko <-> ane_t6021.ko symbol dependency on unpatched rev9).
- 2026-12-30T00:36Z Completed ANE kernel KUnit verification (526/527 passed across all 3 ANE KUnit configs on rev9, 0 failed, 1 skipped on 4 KiB KUnit page size) and cross-compiled aarch64 ane-bench (1.6 MB, passes check-helper against Platform glibc 2.44). Found that CONFIG_DRM_ACCEL_ANE=m currently couples apple-isp.ko to ane_t6021.ko; preparing a 1-commit Kconfig split (CONFIG_DRM_ACCEL_ANE_T6021) for local review so M1 ships only blacklisted ane.ko while keeping H14+ omitted and webcam intact per os-coordinator #18978.
- 2026-12-30T00:52Z Completed independent D193/D195/D477 audit and cleanup of build/t2621/compiler/: removed all 4 local machine paths, flipped all 36 manifests/source files to GPL-3.0-only + LICENSE, resolved all D193/D195 comment/citation findings, separated Hardware vs SimAnnotated emit targets, passed 18/18 release cargo tests (0 warnings), and rebuilt aarch64 ane-bench cleanly.
- 2026-12-30T01:43Z Signed and pushed rouge-apple-7.4.0-rev10 (15052e09a8be) to rougeos/linux-apple after os-coordinator (#19024) and independent D195 review passed. Pushed mac/kernel-rev10-ane (06851f4905) pinning kernel + kernel-licenses to rev10, enabling M1 ane.ko (blacklisted from auto-load) + INET_DIAG=m, omitting H14+ ane_t6021.ko, and adding the built-image guard in base.yml; standalone Apple variant-only CI run 52656798276 is running.
- 2026-12-30T03:17Z Apple variant-only CI run 52656798276 on mac/kernel-rev10-ane (06851f4905) passed 100% green (93.6 min: lint sources + variant apple aarch64 incl. kernel-check, variant-check, initramfs-check, built-image ANE blacklist/omission guard, and seal-image). Handed to os-coordinator for D186 merge onto main.
- 2026-12-30T03:18Z os-coordinator (#19086) read and accepted mac/kernel-rev10-ane (06851f4905) into image 31 (joint-31); keeping mac/kernel-rev10-ane caches until joint-31 lands on main.
- 2026-12-30T19:42Z Verified kernel rev10 (1.20261230.10080) live on the M1 laptop:
  - ane.ko stays blacklisted on default boot while apple-isp (/dev/video0) loads independently; manual modprobe ane initializes /dev/accel/accel0 cleanly with DART containment armed and zero extra taint.
  - Aligned local clean-room Rust compiler and ane-bench UAPI/TD emission (21/21 release tests pass, added --model and --stop-on-first-fail for safe single-job hardware bring-up); queued next live M1 Level 0 execution once the laptop is free for a quick reboot.
- 2026-12-31T00:16Z Verified full Level 0 (14/14) and Level 1 (4/4) clean-room pure-Rust ANE compiler suite live on real M1 /dev/accel/accel0 silicon (1.20261230.10080, kernel rev10):
  - All 18/18 models passed FP16 numerical parity against CPU reference (cosine similarity 0.999994 to 1.000000), including multi-TD Conv1x1/3x3/Depthwise, MatMul, GEMM, broadcast Add/Mul, ReLU, LUT SiLU/GELU, LayerNorm, Softmax, Transpose/Reshape, MLP, Residual Conv, 51-TD Multi-Head Self-Attention, and 96-TD Conformer encoder block.
  - Zero IOMMU/DART faults, zero timeouts, zero extra kernel taint; module unloaded cleanly afterwards.
  - Next: Level 2 Cohere Transcribe 2.0 end-to-end execution + macOS parity benchmark, followed by confined os/services/dictation/ and 72-accel-rouge-apple.rules.
- 2026-12-31T03:02Z Verified full 24-layer Cohere Transcribe 2.0 Nano encoder (100% ANE coverage, zero host fallback) and pure-Rust speech transcription end-to-end live on the M1 laptop (/dev/accel/accel0):
  - All 15/15 Level 2 primitive checks and the full 54-subgraph 5s Nano encoder bundle passed FP32 reference parity with zero IOMMU/DART faults, zero timeouts, and zero extra kernel taint (module unloaded cleanly afterwards).
  - End-to-end audio-to-text transcription through the ANE-accelerated encoder and 4-layer pure-Rust decoder produced an exact 0% WER transcript on the test speech clip.
  - Starting two parallel follow-ups: (1) confined os/services/dictation/ service + 72-accel-rouge-apple.rules + DT1-DT9 confinement suite on branch mac/t2621-dictation-service for os-coordinator and outside security review (ane.ko remains blacklisted until both reviews and unprivileged/Flatpak refusal tests pass), and (2) 15s/35s audio window support + head-to-head macOS CoreML Nano benchmark tooling under untracked build/t2621/.
- 2026-12-31T03:47Z Completed two milestones on T2621:
  - Verified 15s (56 ANE subgraphs) and 35.2s (98 ANE subgraphs) Cohere Transcribe 2.0 Nano encoder bundles live on the M1 laptop (/dev/accel/accel0) at 100% ANE coverage, zero host fallback, 0% WER exact transcript on Cohere's official 10s English sample, and zero IOMMU/DART faults or extra kernel taint.
  - Implemented confined os/services/dictation/ service (rouge-dictation UID/GID 863, rouge-accel GID 846, 72-accel-rouge-apple.rules stripping uaccess, DevicePolicy=closed, rouge-peer Flatpak/unit refusal, openat2 RESOLVE_NO_SYMLINKS|RESOLVE_BENEATH, pure-Rust RFC 8032 Ed25519 + zero-TOCTOU SHA-256 verification, 1-shot worker subprocess, standard Linux DRM accel UAPI only with zero hardware register definitions, GPL-3.0-only / MIT-OR-Apache-2.0 varlink) on local branch mac/t2621-dictation-service (ed22bea27b; ane.ko stays blacklisted).
  - Completed Round 1 (45 findings fixed red-before-fix) and Round 2 (0 Critical/High findings; 7 remaining polish items fixed red-before-fix) of both outside security readings (codex Astra 6.3 xhigh and agy Gemini Neon 4 high; scratch folders emptied). Verified 38/38 release tests on both macOS and Linux aarch64 (RUSTFLAGS=-D warnings), ELF64 PIE + Full RELRO + NX + unstripped symtab guards, and all 6 os/repo checks (service-check, interface-words, log-lines, own-elements, include-check, notices). Ready for os-coordinator read before CI and unprivileged/Flatpak refusal guest testing.
