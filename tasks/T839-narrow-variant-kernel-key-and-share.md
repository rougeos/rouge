---
id: T839
title: Narrow VARIANT_KERNEL_KEY and share variant kernel cache across Apple feature branches (T835 B1)
status: done
owner: coordinator
area: os
created: 2026-12-23
updated: 2026-12-23T16:26Z
---

## Goal

Narrow VARIANT_KERNEL_KEY in os/tools/ci-keys so non-kernel Apple variant edits (e.g., biometrics, audio-dsp, fwextract, config) do not miss the ~150 MiB variant kernel Actions cache, and establish how feature branches inherit main's own-aarch64-vkernel-apple cache.

Measured in Mac performance review T835: cold variant=apple kernel misses cost 89-122 min vs 21.6 min warm (+68-100 min/run) and churn 150 MiB of cache per non-kernel run because VARIANT_KERNEL_KEY currently hashes all of os/elements/variants/apple and os/files/variants/apple, and main never seeds the variant kernel cache for sibling feature branches.

## Done when

- [x] Narrow VARIANT_KERNEL_KEY in os/tools/ci-keys to kernel/relink-kit inputs only (zero generic cache key drift)
- [x] Verify feature branches reuse main's own-aarch64-vkernel-apple cache on non-kernel edits (~22 min warm run instead of 90+ min cold)

## Log

- 2026-12-23T13:53Z started
- 2026-12-23T13:53Z Coordinator: built on branch base/variant-kernel-key, on top of T824's branch; it lands with it, so one run of main covers both.
  - Two causes, not one. The wide name only made each run save the same kernel again, because a run restores the newest entry whose name begins the same.
  - The cold runs come from GitHub's rule that a branch restores only its own entries and main's, and main had none. Today no variant kernel is saved anywhere.
  - What changes: the name covers only what the kernel is built from, and a run of the variant's job alone has its own queue, so it can run on main without pushing out another run. After each merge that changes the kernel I start that run on main once.
  - Checked: no other entry's name moves; three non-kernel files leave the name alone, five kernel inputs move it.
- 2026-12-23T14:22Z Coordinator: landed on main (90595aa35). The first run that keeps the kernel for every branch is 51354791917.
- 2026-12-23T16:21Z checked: Narrow VARIANT_KERNEL_KEY in os/tools/ci-keys to kernel/relink-kit inputs only (zero generic cache key drift)
- 2026-12-23T16:21Z OS coordinator: on main the variant's run now takes 19 minutes (51375944256), with the kernel taken from the saved entry. Without it, a run takes about 95.
  - The second item waits for the first work branch that uses main's entry: the firmware reader's run, 51376326551.
- 2026-12-23T16:26Z checked: Verify feature branches reuse main's own-aarch64-vkernel-apple cache on non-kernel edits (~22 min warm run instead of 90+ min cold)
- 2026-12-23T16:26Z OS coordinator: a work branch now uses main's saved kernel too: the firmware reader's run took 21 minutes (51376326551), with the kernel from main's entry.
- 2026-12-23T16:26Z done
