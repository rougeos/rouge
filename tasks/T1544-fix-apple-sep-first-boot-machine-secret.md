---
id: T1544
title: Fix apple_sep first-boot machine-secret provisioning under xart-guard
status: done
owner: mac-coordinator
area: mac
created: 2026-12-25
updated: 2026-12-26T06:47Z
---

## Goal

Fix first-boot machine-area provisioning in apple_sep when rouge-machine-area runs before Touch ID.

On a fresh M1 install where no persisted machine ref-key exists yet, apple_sep provisions a new Linux identity keybag and arms its one-shot first-activation setup window, but only the biometrics path enters that window. When rouge-machine-area calls machine-secret derive first, ensure_machine_refkey() skips the first-activation window and sks_create_refkey() closes the policy window before preparing the identity keybag, causing machine-secret derive to fail with EIO on boot 1 and on recovery boots while the machine ref-key is still absent.

Update drivers/soc/apple/refkey.rs in rougeos/linux-apple so ensure_machine_refkey() enters FirstActivationWindow and sks_create_refkey() runs identity preparation before closing the policy window, with unit test coverage and bare-metal M1 fresh-boot verification.

## Done when

- [x] Patch drivers/soc/apple/refkey.rs and add unit test coverage in rougeos/linux-apple (checked against the public-repo hardware-notes rule before push)
- [x] Kernel builds cleanly in variant=apple CI and passes unit checks
- [x] Fresh-state bare-metal M1 boot with xart-guard=1 provisions the identity keybag and machine ref-key and brings rouge-machine-area.service up with 0 failed units on boot 1

## Log

- 2026-12-25T10:07Z Implemented fix on local unpushed branch rouge-apple-7.4-rev4 (commit 6d506da2a152e2) in build/linux-apple-rev2:
  - drivers/soc/apple/refkey.rs: sks_create_refkey() and refkey_clear_machine() now enter FirstActivationWindow and wrap identity preparation in policy_window() before dropping the window and calling close_policy_window() ahead of sks_create_refkey_at().
  - drivers/soc/apple/xart_guard.rs: added refkey_create_window_ordering KUnit test covering fresh boot (machine-secret first and Touch ID first) and recovery boot ordering.
  - Built arm64 KUnit kernel (sep.kunitconfig) in orb -m rouge-base with 0 warnings in drivers/soc/apple/ and ran all 211 KUnit suites in QEMU aarch64: apple_sep_xart_guard 43/43 pass (including refkey_create_window_ordering), 0 total failures across all 211 suites.
  - Independent D195 and security review running before any push or os-coordinator handoff.
- 2026-12-25T10:18Z Completed independent D195 and security review on amended local commit 3afeb0f3d66d00 (rouge-apple-7.4-rev4):
  - Addressed review findings by also wrapping with_identity_bag() in FirstActivationWindow::enter() (dropped before op()) and matching exact function names (sks_create_refkey(), with_identity_bag(), refkey_clear_machine()) in the commit message.
  - Independent reviewer returned Final Verdict: PASS (D195 public-repo hygiene clean, no relaxed xart_guard caps or leaked WINDOW_OPEN paths, initrd keystore_only=1 safe).
  - Rebuilt arm64 KUnit kernel (sep.kunitconfig) in orb -m rouge-base with 0 warnings in drivers/soc/apple/ and ran QEMU aarch64: apple_sep_xart_guard 43/43 pass (including refkey_create_window_ordering), FAIL_COUNT=0 across all 211 KUnit suites.
  - Handing 3afeb0f3d66d00 to os-coordinator for pre-push clearance before tagging rouge-apple-7.4.0-rev4.
- 2026-12-25T10:23Z os-coordinator cleared 3afeb0f3d66d00 (#10244) for push and signed tag:
  - Pushed signed tag rouge-apple-7.4.0-rev4 and branch rouge-apple-7.4-rev4 to rougeos/linux-apple.
  - Pinned os/elements/variants/apple/kernel.bst on branch mac/t1544-sep-rev4 (3aa5ef16b, 24/24 test_variant_check.py pass) and dispatched base.yml variant=apple variant-only=true (CI run 51769871402).
  - Will verify on fresh-state bare-metal M1 boot 1 per #10244: machine-secret derive first (rouge-machine-area.service up, 0 failed units), followed immediately by Touch ID activation in the same boot.
- 2026-12-25T10:23Z checked: Patch drivers/soc/apple/refkey.rs and add unit test coverage in rougeos/linux-apple (checked against the public-repo hardware-notes rule before push)
- 2026-12-25T11:28Z checked: Kernel builds cleanly in variant=apple CI and passes unit checks
- 2026-12-25T11:28Z variant=apple CI run 51769871402 passed 100% green in 1h2m10s and os-coordinator merged T1544 (rouge-apple-7.4.0-rev4) onto main at 774297687 (#10257):
  - Deleted merged branch mac/t1544-sep-rev4, worktree build/worktrees/t1544-sep-rev4, and branch Actions cache.
  - main CI run 51777740742 is queued to build and cache rouge-apple-7.4.0-rev4 on main; once green, will pre-seal the rev4 M1 image for fresh-state boot 1 verification (machine-secret first, then Touch ID activation in the same boot).
- 2026-12-25T14:02Z main variant=apple CI run 51784934005 (5a715184c, rouge-apple-7.4.0-rev4) passed 100% green in 1h18m19s (saving rev4 to main's cache). Pre-sealed rouge-dev-m1-5a715184c.raw (fresh @machine with only aurora-sep-xart-owned.bin) and rotated out obsolete 9ce7eb480 images; ready to boot-verify fresh-state machine-secret -> Touch ID on next M1 reboot into m1n1.
- 2026-12-26T06:47Z Verified on bare-metal M1 fresh boot #1 from main 5a715184c (rouge-apple-7.4.0-rev4):
  - Machine-area provisioning succeeded on boot #1 with zero failed units and active xART guard.
  - Touch ID service activated cleanly in the same boot #1 without requiring a second boot.
- 2026-12-26T06:47Z checked: Fresh-state bare-metal M1 boot with xart-guard=1 provisions the identity keybag and machine ref-key and brings rouge-machine-area.service up with 0 failed units on boot 1
- 2026-12-26T06:47Z done

## Result

Bare-metal M1 boot #1 verified machine-secret provisioning and same-boot Touch ID activation with zero failed units on main 5a715184c (rouge-apple-7.4.0-rev4).
