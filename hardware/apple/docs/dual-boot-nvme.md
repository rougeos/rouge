# Apple Silicon Dual-Boot NVMe Install Guide (T1874)

This guide covers installing Rouge onto the internal NVMe drive of an Apple
Silicon Mac alongside an existing macOS installation, keeping macOS,
`iBootSystemContainer`, and `RecoveryOSContainer` intact. A standalone
Rouge-only install without macOS is tracked separately in `T474`.

Rouge's given-partition installer (`rouge-install --into-esp ... --into-root ...`,
`T1876`, documented in `os/docs/install.md` Section 6) never writes the GPT
partition table, never touches partitions outside the ones you pass by
`PARTUUID`, and preserves pre-existing Apple boot files (`m1n1/`, `vendorfw/`)
on the EFI System Partition (ESP).

## 1. Prerequisites and Safety Rules

Before touching the internal NVMe drive:

1. **Back up macOS first.** Shrinking an APFS container is an online
   filesystem operation, and FAT32 has no journal. Have a full backup before
   resizing macOS or running the installer.
2. **Verify a clean virtual-disk rehearsal first** on an arm64 4096-byte
   logical-sector NVMe disk before running against real hardware.
3. **Keep a raw copy of the Rouge ESP** (`dd` of the 1 GiB FAT32 partition to
   external media) before the first install and before manual boot-chain edits.
4. **Never rely on cached `/dev/nvme*` names across reboots.** Always re-check
   `lsblk -o NAME,SIZE,LOG-SEC,PHY-SEC,PARTTYPE,PARTUUID` after every restart.
5. **Ensure there is only one EFI System Partition and one arm64 Linux root
   partition on the internal disk** (`os/docs/install.md` Section 6 refuses
   disks with a second ESP, another arm64 root, an XBOOTLDR partition, or a
   standard Linux swap partition).

## 2. Internal NVMe Partition Layout (4096-Byte Logical Sectors)

Apple Silicon internal NVMe drives expose 4096-byte logical and physical
sectors. Rouge formats its btrfs root, erofs, and fs-verity with 4 KiB blocks
(`D176`) so a single on-disk layout works with both 4 KiB and 16 KiB kernels.

Existing Apple partitions stay untouched:

| Partition | GPT Type GUID | Status |
| --- | --- | --- |
| `iBootSystemContainer` | `69646961-6700-11AA-AA11-00306543ECAC` | Untouched |
| macOS APFS `Container` | `7C3457EF-0000-11AA-AA11-00306543ECAC` | Shrunk cleanly in macOS to make free space |
| Apple APFS boot stub(s) | `7C3457EF-0000-11AA-AA11-00306543ECAC` | Untouched (or one dedicated ~2.5 GiB stub configured for Rouge Stage 1) |
| `RecoveryOSContainer` | `52637672-7900-11AA-AA11-00306543ECAC` | Untouched |

Three new partitions are created in the free space freed from macOS:

| Role | Size | GPT Type GUID | Notes |
| --- | --- | --- | --- |
| Rouge ESP (`--into-esp`) | `1 GiB` | `C12A7328-F81F-11D2-BA4B-00A0C93EC93B` | FAT32, >= 512 MiB free (1 GiB holds 3 UKIs + 2 T261 Stage-2 bundles with headroom) |
| Rouge Root (`--into-root`) | `>= 32 GiB` (`23 GiB` min) | `B921B045-1DF0-41C3-AF44-4C6F280D3FAE` | Empty (no filesystem signature); `rouge-install` formats btrfs (`@os`, `@machine`, `@homes`) |
| Rouge Swap Placeholder (`--into-swap`, optional, `D426`) | RAM-sized (`8–32 GiB`; omit on `< 128 GiB` disks) | `BC2FDF53-86F8-4C70-8013-660B36E36A98` | Left empty and unused until encrypted swap lands; never use standard Linux swap GUID |

## 3. macOS Preparation Steps

Run these steps while booted into macOS on the target Mac.

### 3.1 One-time factory ALS calibration capture (`T601` / `T474`)

On M1-class laptops, the ambient light sensor (`apple-aop-als`) requires its
per-machine factory calibration file (`apple/aop-als-cal.bin`) to report lux
and drive automatic display/keyboard brightness (`rouge-power`, `T601`).
Because macOS keeps this factory calibration in Apple's Factory Data Repository
(FDR) rather than in the Device Tree, `iBootSystemContainer`, or NVMe SysCfg,
the boot-time APFS extractor (`rouge-apple-fwextract`) cannot read it directly.

Capture the machine's factory calibration blob once while still in macOS and
store the resulting `aop-als-cal.bin` on removable media (or transfer it over
SSH after first boot into Rouge):

- Confirm the ambient light sensor node in macOS IOKit (for example
  `ioreg -r -c AppleSPU -l | grep -iE "ALS|Calibration"`, covering both CT720
  on M1-class laptops and VD6286 on newer models).
- Save the captured `aop-als-cal.bin` alongside your raw ESP backup.
- After the first Rouge boot (once the SEP-backed machine area is open), place
  it at `/var/lib/rouge/area/services/rouge-apple-fwextract/aop-als-cal.bin`
  (`0600`, covered by the `T474` Phase 2 staging unit and
  `/usr/lib/rouge/area.d/rouge-apple-fwextract.conf`, `<= 4 MiB`). The kernel
  `iio_aop_als` driver automatically retries loading `apple/aop-als-cal.bin` on
  the first read once staged under `/run/rouge-apple-firmware/firmware/apple/`.

### 3.2 Shrink macOS APFS and create the Rouge partitions

1. Inspect the current layout in macOS:

   ```sh
   diskutil list internal
   ```

2. Shrink the main macOS APFS container (`disk0s2` on a standard layout; confirm
   the exact identifier from `diskutil list internal`) to free the desired
   space for Rouge (for example, leaving room for a `1 GiB` ESP, a `64 GiB` or
   larger Rouge root, and a `16 GiB` `D426` swap placeholder, plus an optional
   `2.5 GiB` APFS boot stub if one does not already exist):

   ```sh
   sudo diskutil apfs resizeContainer disk0s2 <NEW_MACOS_SIZE>
   ```

3. Create the three Rouge GPT partitions in the free space using `gpt` (or
   Linux `sfdisk` from the USB boot environment before installing), aligned to
   1 MiB boundaries (`256` sectors of 4096 bytes each) with the exact GPT type
   GUIDs from Section 2:
   - ESP: `C12A7328-F81F-11D2-BA4B-00A0C93EC93B` (`1 GiB`), formatted FAT32
   - Root: `B921B045-1DF0-41C3-AF44-4C6F280D3FAE` (`>= 32 GiB`), left **empty**
   - Swap placeholder (optional, `D426`): `BC2FDF53-86F8-4C70-8013-660B36E36A98`,
     left **empty**

4. Record the canonical lowercase `PARTUUID` of each of the three new
   partitions (for example from Linux `lsblk -o NAME,SIZE,PARTTYPE,PARTUUID`
   after rebooting into the USB boot environment so the kernel has re-read the
   partition table).

## 4. Stage-1 Selector and First Stage-2 Bundle (`T261`)

Rouge's Apple Silicon UEFI boot chain follows the `T261` split:

```
iBoot -> APFS boot stub (aura Stage 1, pinned)
      -> ESP m1n1/boot-<seq>-<sha256_16>.bin (aura Stage 2 + Apple DTBs + U-Boot)
      -> ESP EFI/BOOT/BOOTAA64.EFI -> systemd-boot -> signed Rouge UKI
```

Updates never rewrite Stage 1 in the APFS boot stub. Instead, `rouge-esp-pieces`
stages updated Stage-2 bundles from `/usr/lib/rouge/variants/apple/esp/bundle.bin`
into `m1n1/boot-<seq>-<sha256_16>.bin` alongside `pending-<seq>` trial markers,
and Stage 1 selects the highest valid bundle, skipping a pending bundle when
the PMU reports a failed previous boot and passing `/chosen/rouge,stage2-seq`
(and `/chosen/rouge,stage2-skipped` when non-empty) to Linux.

### 4.1 Configure and install Stage 1 (`rougeos/aura` `rouge-aura-t261-rev1`)

1. Start from the bare Stage-1 binary built from `rougeos/aura` tag
   `rouge-aura-t261-rev1` (`make RELEASE=1 CHAINLOADING=1 BUILTIN_LOGO=aurora`,
   without `LOGO=`; outputs `build/aura.bin`, ending at `STACKBOT`).
2. Fill its embedded Stage-1 config block with the Rouge ESP's lowercase
   `PARTUUID` and the T261 bundle folder `m1n1`:

   ```sh
   python3 tools/fill_stage1_config.py \
     --input build/aura.bin \
     --output aura-stage1-configured.bin \
     --esp-partuuid <ESP_PARTUUID_LOWERCASE> \
     --stage2-path m1n1 \
     --window-ms 0
   ```

   (For development bring-up on a test laptop, `--window-ms 3000` provides a
   brief USB proxy recovery window before auto-booting Stage 2.)
3. Boot into the **Rouge APFS stub's paired 1TR (RecoveryOS)** (hold the power
   button at startup -> Options -> Utilities -> Terminal) and register
   `aura-stage1-configured.bin` as the custom boot object of the dedicated
   Rouge APFS stub volume (never the main macOS volume; keep a copy of the
   previous Stage-1 binary for rollback with the same flags):

   ```sh
   kmutil configure-boot -v /Volumes/<ROUGE_STUB_VOLUME> --raw --entry-point 2048 --lowest-virtual-address 0 -c aura-stage1-configured.bin
   ```

   Leave the main macOS volume untouched so Apple's Startup Options picker
   switches cleanly between macOS and Rouge at any time. Updating ESP Stage-2
   bundles or Rouge OS images afterwards never requires 1TR again.

### 4.2 Seed the first Stage-2 bundle onto the Rouge ESP

Because `rouge-esp-pieces` manages updates and rollbacks rather than initial
provisioning (`os/docs/hardware-variant.md`), seed the initial bundle onto
the Rouge ESP before running `rouge-install`:

1. Extract `/usr/lib/rouge/variants/apple/esp/bundle.bin` and `manifest.toml`
   from the target Apple Rouge image (matching the image being installed).
2. Verify `sha256sum bundle.bin` and byte size match `manifest.toml`.
3. Copy `bundle.bin` to the Rouge ESP at:

   ```
   m1n1/boot-1-<first-16-lowercase-hex-of-sha256>.bin
   ```

   Do **not** create `EFI/BOOT/`, `EFI/systemd/`, `EFI/Linux/`, `EFI/rouge/`,
   or `loader/` on the ESP; `rouge-install` creates and owns those paths.
4. Sync, unmount the ESP, and take a raw backup image of the ESP partition
   before running `rouge-install`.

## 5. Run `rouge-install` into the Prepared Partitions

Boot the target Mac into the Rouge Apple USB/network install environment
running a `main` build that includes `T1876`.

1. Re-resolve the internal NVMe disk and verify the 4096-byte sector size and
   all three `PARTUUID`s:

   ```sh
   lsblk -o NAME,SIZE,LOG-SEC,PHY-SEC,PARTTYPE,PARTUUID
   ```

2. Run `rouge-install` pointing at the signed published Apple dev image
   (`T1877`) and the three `PARTUUID`s:

   ```sh
   rouge-install \
     --follow ghcr.io/rougeos/rouge-apple-dev:latest \
     --into-esp <ESP_PARTUUID> \
     --into-root <ROOT_PARTUUID> \
     --into-swap <SWAP_PARTUUID> \
     /dev/nvme0n1
   ```

   (Omit `--into-swap` if no `D426` swap placeholder partition was created.)

3. Carefully read the interactive summary printed by `rouge-install`:
   - Confirm that `iBootSystemContainer`, macOS APFS, the APFS boot stub(s),
     `RecoveryOSContainer`, and `--into-swap` are all listed as **kept as is**.
   - Confirm that the ESP shows **its files stay** (preserving
     `m1n1/boot-1-<sha256_16>.bin`).
   - Confirm the target root partition name (for example `nvme0n1p6`) and size,
     then type the **root partition's name** (never the whole disk name) to
     proceed.

4. Wait for `Installed on /dev/nvme0n1pX`, then run `poweroff`.

## 6. Post-Install Verification Checklist

Power on the Mac, select the Rouge boot stub in Startup Options (or set it as
the default startup disk once verified), and verify:

1. **Self-booting UEFI chain**:
   - Boots cleanly with no USB host attached:
     `iBoot -> aura Stage 1 -> m1n1/boot-1-*.bin -> U-Boot -> systemd-boot -> signed UKI`.
   - `/proc/device-tree/chosen/rouge,stage2-seq` reads as big-endian `u32` `1`.
   - `findmnt / && findmnt /sysroot && findmnt /boot` shows composefs with
     fs-verity on the 4096-byte-sector btrfs root and the 1 GiB FAT32 ESP
     mounted at `/boot`.
   - `systemctl --failed` lists `0 loaded units`.
   - `rouge-machine-area.service` is active (backed by `rouge-machine-secret-apple`
     on the Apple SEP).
   - `cat /proc/swaps` lists only `zram0` (the `D426` disk swap placeholder
     stays untouched and unmounted).
2. **Hardware subsystems**:
   - Wi-Fi (`brcmfmac`), Bluetooth (`hci_bcm4377`), Touch ID (`rouge-apple-biometrics`),
     sound (`rouge-audio-dsp`), GPU/display, and internal keyboard at early boot
     (`boot-kbd-internal`).
   - Sleep/wake: both `s2idle` and true `deep` suspend-to-RAM wake cleanly via
     the on-disk Stage-1 stub (`stub-272`).
   - After placing captured `aop-als-cal.bin` into the machine area (`T474`
     Phase 2), verify `iio-sensor-proxy` and `rouge-power` automatic display and
     keyboard brightness (`T601`).
3. **Live update and rollback (`T261` + `T1877`)**:
   - Run `rouge-update` to a newer signed `ghcr.io/rougeos/rouge-apple-dev:latest`
     release, reboot, verify `boot-complete.target` confirms the new bundle
     (`pending-<seq>` removed, `rouge,stage2-seq` incremented), then test
     `rouge-update back` and reboot to confirm clean rollback.
4. **macOS coexistence**:
   - Hold the power button at startup, pick macOS in Startup Options, and
     confirm macOS boots normally with all user data intact.
