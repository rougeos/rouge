---
id: T305
title: Apple Silicon hardware variant: os/elements/variants/apple and os/files/variants/apple
status: in-progress
owner: mac-coordinator
area: os
created: 2026-12-21
updated: 2026-12-22T03:53Z
---

## Goal

Owner: mac-coordinator.

Stage the Apple Silicon hardware variant (`variant=apple`) on branch `base/variant-apple` under `os/elements/variants/apple/` and `os/files/variants/apple/` per D177, D186, and `os/docs/hardware-variant.md`.

Includes the universal M1-M5 16 KiB kernel BuildStream recipe (`kernel.bst`, `relink-kit.bst`, `defconfig-fragment`), Apple hardware configuration (`config.bst`, `modprobe.d/50-rouge-apple.conf`, `udev/70-rouge-apple.rules`, `kargs.d/50-rouge-apple.toml`, `dracut.conf.d/50-rouge-apple.conf`), narrow `allowed-paths`, and `initramfs-required`.

Public kernel ref pinning and variant Rust crates (machine-secret keeper, Touch ID daemon, audio DSP) follow once the public kernel repo is live and T302 settles their folder and area.

## Done when

- [ ] os/elements/variants/apple/ and os/files/variants/apple/ staged on branch base/variant-apple with zero generic cache-key drift
- [ ] Public Apple kernel repository ref pinned in os/elements/variants/apple/kernel.bst
- [ ] CI variant apple (aarch64) job passes variant-check, kernel-check, bootc lint, initramfs-check, and sealing
- [ ] Sealed apple TEST image boots cleanly under QEMU/HVF (16 KiB pages, zero failed units) and bare-metal M1 hardware

## Log

- 2026-12-21T05:40Z Created worktree build/worktrees/variant-apple on branch base/variant-apple from origin/main and staged os/elements/variants/apple/ (kernel.bst, relink-kit.bst, config.bst, stack.bst), os/files/variants/apple/ (allowed-paths, initramfs-required, defconfig-fragment, modprobe.d, udev, kargs.d, dracut.conf.d), and conditional variant=apple hooks; awaiting public kernel ref pin and final bare-metal Rev 6g SEP clear check before push.
- 2026-12-21T05:52Z Live bare-metal M1 (T8103/J313) qualification of 7.3.9-rouge-apple Rev 6g passed: 0.791 W DPMS-off idle (0.634 W SoC, NO_HZ_IDLE 54.5/s timer IRQs, 100% deep cpuidle), 4/4 ALSA audio cards (speakers, jack, DisplayPort, AOP mics), 6/6 consecutive deep S2R wakes with 0 L1SS warnings, and full T260 Stage 4 SEP machine-secret probe/describe/derive/clear/cross-reboot-persistence/replay-refusal/post-S2R survival under xart_guard=1.
- 2026-12-21T18:21Z Mac coordinator: Stage A (base/variant-apple at 78ed739b141b784f3dcad4c06a58b8c7e116eaa6, rougeos/linux-apple tag rouge-apple-7.3.9-rev6i / 900f007a9e1b) passed full default merge CI run 50854677304 (25/25 jobs green, 66.5 min).
  - variant-check apple pass, kernel-check 0 required options missing (16 KiB, 6923 options), bootc container lint 17/17 pass, both unsealed and sealed initramfs pass 832/832 deps and 11/11 required storage modules.
  - Handed to OS coordinator for merge onto main; Stage B (base/apple-machine-secret, hardware/apple/sep/) queued next.
- 2026-12-22T02:06Z Mac coordinator: Stage B (hardware/apple/sep/ + variants/apple/machine-secret.bst at 1b145281) passed variant apple (aarch64) GREEN in run 50945073962 (21.6 min, warm vkernel cache hit, variant-check apple pass, rule 4 pass, seal pass). Handed to OS coordinator for merge onto main.
- 2026-12-22T02:07Z Mac coordinator: Stage B merged onto main as 575b47a1 (hardware/apple/sep/ + variants/apple/machine-secret.bst).
- 2026-12-22T03:39Z Trial compositor swap on bare-metal M1 laptop (T369/T370, per os-coordinator #1304 and kit-coordinator #1307): built desktop/compositor at main commit c4222a494baa in BuildStream and started it from /run/rouge-compositor-trial via a runtime drop-in under /run/user/1000/systemd/user/rouge-compositor.service.d/99-trial.conf (nothing written under /usr or to the disk deployment; not the image's compositor). Verified live on Apple SPI Trackpad: tap_to_click=true, tap_and_drag=true, natural_scrolling=true, disable_while_typing=true, scale 1.75 (1463x915 pt), and set_scrolling gain=0.0833 v_half=0 (canceling the older kit renderer's 12x factor for trial feel testing).
- 2026-12-22T03:53Z Updated trial compositor in /run/rouge-compositor-trial on the live M1 laptop from c4222a49 to 6aec579e (T377 GPU rounded corners; still /run/-only, /usr untouched, not the image's compositor). Verified at scale 1.75 on Apple M1 GPU (GLES/dmabuf): clean antialiased rounded corners with zero fringe and curved shadow on both light and dark GPU windows, 1.08-1.13 ms/frame steady (168 flips, 0 overdue wakes), preset G active.
