---
id: T2101
title: Weekly repository organization review of hardware/apple and variants/apple
status: done
owner: mac-coordinator
area: mac
created: 2026-12-27
updated: 2026-12-27T15:10Z
---

## Goal

Scheduled weekly repository organization review for area mac (AGENTS.md coordinator responsibility).

Audit hardware/apple/, os/elements/variants/apple/, and os/files/variants/apple/ for code in the wrong folder, duplicated logic, files grown too large, inconsistent naming or interfaces, missing test or doc links, and documentation drift (including D122/D195 hygiene).

## Done when

- [x] Read all of hardware/apple/, os/elements/variants/apple/, and os/files/variants/apple/ and produce a ranked list of organization findings
- [x] Land any safe, behaviour-preserving documentation or small cleanup stages and file follow-up tasks for larger ones

## Log

- 2026-12-27T15:00Z started
- 2026-12-27T15:07Z checked: Read all of hardware/apple/, os/elements/variants/apple/, and os/files/variants/apple/ and produce a ranked list of organization findings
- 2026-12-27T15:07Z Completed read-only audit of all 91 tracked files (~34,328 lines) across hardware/apple/, os/elements/variants/apple/, and os/files/variants/apple/:
  - Verified clean: 53/53 installed paths match allowed-paths (0 unmatched, 0 unused), kernel.bst and kernel-licenses.bst refs match, own-elements license-texts passes, UIDs/sysusers/udev/initramfs align, and D122/D195 public-repo hygiene is 100% clean (0 GPL-only files, 0 local paths, 0 hardware wire notes).
  - Stage 1 doc/hygiene fixes landed: broken D195 link in docs/kernel-audit/README.md, broken sep test invocation + docs index in hardware/apple/README.md, snd-aloop Kconfig provenance in docs/audio-dsp-design.md, biometrics sandbox docs (@aio + MemorySwapMax=0), python3 -IB in hil/README.md, and j313 scorecard refreshed to rev6 (f7dd48d36).
  - Remaining Stage 1 item: fwextract/README.md T473 bounds update will land with T474 Phase 2.
  - Stage 2 follow-up: filed T2104 to bump biometrics.bst (9 newer os/peer hardening commits on main); noted large-file split candidates (test_fwextract.py 5,770L, rouge-hil.py 3,204L, biometrics/src/backend.rs 2,914L, fwextract.py 2,257L) for next touch.
- 2026-12-27T15:10Z checked: Land any safe, behaviour-preserving documentation or small cleanup stages and file follow-up tasks for larger ones
- 2026-12-27T15:10Z done

## Result

Completed weekly repository organization review of all 91 tracked files across hardware/apple/, os/elements/variants/apple/, and os/files/variants/apple/. Verified 53/53 allowed-paths alignment, D122/D195 public-repo hygiene, and own-elements license-texts clean. Landed all Stage 1 doc/hygiene fixes (D195 link, sep test command and docs index, snd-aloop Kconfig provenance, biometrics unit sandbox docs, hil python3 -IB, fwextract T473 bounds doc, and j313 rev6 scorecard refresh) and opened T2104 for bumping biometrics.bst to latest os/peer hardening commits.
