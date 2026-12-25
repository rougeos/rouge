---
id: T1544
title: Fix apple_sep first-boot machine-secret provisioning under xart-guard
status: in-progress
owner: mac-coordinator
area: mac
created: 2026-12-25
updated: 2026-12-25T10:00Z
---

## Goal

Fix first-boot machine-area provisioning in apple_sep when rouge-machine-area runs before Touch ID.

On a fresh M1 install where no persisted machine ref-key exists yet, apple_sep provisions a new Linux identity keybag and arms its one-shot first-activation setup window, but only the biometrics path enters that window. When rouge-machine-area calls machine-secret derive first, ensure_machine_refkey() skips the first-activation window and sks_create_refkey() closes the policy window before preparing the identity keybag, causing machine-secret derive to fail with EIO on boot 1 and on recovery boots while the machine ref-key is still absent.

Update drivers/soc/apple/refkey.rs in rougeos/linux-apple so ensure_machine_refkey() enters FirstActivationWindow and sks_create_refkey() runs identity preparation before closing the policy window, with unit test coverage and bare-metal M1 fresh-boot verification.

## Done when

- [ ] Patch drivers/soc/apple/refkey.rs and add unit test coverage in rougeos/linux-apple (checked against the public-repo hardware-notes rule before push)
- [ ] Kernel builds cleanly in variant=apple CI and passes unit checks
- [ ] Fresh-state bare-metal M1 boot with xart-guard=1 provisions the identity keybag and machine ref-key and brings rouge-machine-area.service up with 0 failed units on boot 1
