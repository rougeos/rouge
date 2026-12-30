# Apple Silicon U-Boot Commit Audit (`0a7f04607de6435dd3ccbd2a66d660b2daab7660`)

Audit trace for pinning `aurora-silicon/u-boot` unpatched in
`os/elements/variants/apple/u-boot.bst` (`apple_m1_defconfig`, task T1874).

## Scope & Verdict

- **Upstream mainline base:** `v2026.07` (`ece349ade2973e220f524ce59e59711cc919263f`)
- **Pinned commit:** `0a7f04607de6435dd3ccbd2a66d660b2daab7660` (`2026-12-24`, `"arm: apple: turn the caches on before relocation (#165)"`)
- **Delta audited:** 219 commits total (164 non-merge commits + 55 merge commits), 187 files changed
- **Verdict:** **SAFE TO PIN AS-IS** — 0 RED findings, 5 WATCH operational notes.

## Security, Licensing & FDT Handoff Checks

- **Networking:** `CONFIG_NO_NET=y` in `configs/apple_m1_defconfig` (network stack compiled out).
- **Binary files:** One binary file in delta (`board/apple/mac/uefi-seed.var`, 16,384 bytes): inspected byte-for-byte; empty U-Boot `efi_var_file` header (0 variables), zero padding, and `AURORA-UEFI-SEED` trailer. No embedded keys or certificates.
- **Build scripts & tools:** `scripts/dtc/*`, `lib/efi_loader/Makefile`, and `tools/*` contain no network calls or covert hooks.
- **Assembly:** `arch/arm/mach-apple/lowlevel_init.S` and `arch/arm/lib/relocate_64.S` perform straightforward early/post-relocation I-cache invalidation and enablement.
- **FDT `/chosen/*` preservation:** Confirmed `bootefi` preserves `/chosen/rouge,stage2-seq` and `/chosen/rouge,stage2-skipped` untouched into `EFI_DTB_TABLE_GUID` for `systemd-boot` and Linux.
- **Licensing:** Overall `GPL-2.0+` (with selected drivers `MIT AND GPL-2.0-only`). Built unpatched as an external BuildStream source with external GPL code kept separate from this repository (D477); `COPYING` and `Licenses/*` are installed into `/usr/share/licenses/rouge-esp-bundle-apple/u-boot/`.

## Operational Watch Notes

1. **Preseeded empty Secure Boot store (`apple_m1_defconfig`):** Ships with 0 variables (Setup Mode: `SecureBoot=0`, `SetupMode=1`) so `systemd-boot` boots normally until keys are seeded.
2. **ESP pinning (`aurora_boot_verified`):** Loads `EFI/BOOT/BOOTAA64.EFI` exclusively from the internal NVMe ESP matching `/chosen/aurora,efi-system-partition` or `/chosen/asahi,efi-system-partition` (never scans foreign ESPs or USB automatically).
3. **`ubootefi.var` hardening:** Rejects Secure Boot auth vars and validates variable-file entries; disables `ubootefi.var` completely under enforced policy.
4. **`CONFIG_CTXR_EXEC_WINDOW`:** Dormant unless `/chosen/aurora,ctxr-exec-window` is present.
5. **FDT preservation on replacement-DTB path:** Only applies if a replacement DTB opts in via `/chosen/asahi,j713-fdt-source`; standard `systemd-boot` consumes the UEFI-installed FDT directly with all `/chosen/*` properties intact.

## Commit-by-Commit Audit Summary (`ece349ade297..0a7f04607de6`)

All 164 non-merge commits (plus 55 merges) reviewed: 159 `keep`, 5 `watch` (operational notes above), 0 `red`.

- **Asahi upstream foundation (2022–2024, 10 commits, `d06002cd4f1e`..`b33034a515a0`):** Apple MTP keyboard, ESP pinning, fs_loader for ASMedia xHCI firmware, `ENV_IS_IN_FAT`, DTC float literals, EFI ESP preference — all `keep`.
- **Board, NVMe, USB, IOMMU, display, serial, and power bring-up (2026-05–2026-12, 149 commits):** Memory maps, DockChannel console, ANS/NVMe queue & shutdown hardening, DART IOMMU bounds & 4-level fallback, RTKit bounds, xHCI/USB keyboard multiplexing, SPI/MTP keyboard bounds hardening, SPMI/Type-C bring-up, early I-cache enablement — all `keep`.
- **Watch-noted commits (5):**
  - `337f6f844161` (`arm: apple: integrate the fleet boot support and EFI console fixes`): `watch` (Notes 1–5)
  - `2b7cca5bb0c8` (`efi_loader: keep arm64 kernels started directly by GRUB inside the CTXR window`): `watch` (Note 4)
  - `ec5af5418a57` (`arm: apple: never boot another installation's ESP`): `watch` (Note 2)
  - `e03891d1dcb8` (`arm: apple: boot only this installation's ESP under Secure Boot too`): `watch` (Note 2)
  - `f18199fd75af` (`efi_loader: refuse unsigned ubootefi.var under enforced boot policy`): `watch` (Note 3)
