# 25 — The hardware lab: our image on a physical machine

**Status: in progress, 2026-12-14 (week five).** Draft; filled in as the milestones are run.

This is the record of the first time our image ran on real hardware rather than in QEMU (tracker Q124). It was written by a delegated agent on the `base/week5` branch. Nothing here changes a decision: choices made on the owner's behalf are in section 9, questions in section 10, and proposed edits to other specs in section 11.

## 1. The machine and how it is reached

The machine, the KVM and the smart plug are described in [lab/README.md](../lab/README.md): an Alienware Aurora ACT1250 (Core Ultra 9 285, 32 GB, GeForce RTX 5080, a 1 TB KIOXIA BG6 NVMe disk, Realtek 2.5 GbE, Intel Wi-Fi 7, Dell firmware 1.12.0 with Secure Boot and a firmware TPM 2.0). It is driven only through the KVM (screen, keyboard, virtual USB media) and the plug (power), plus SSH once our image runs.

## 2. The lab disk

### 2.1 Where it comes from

`lab.yml`, called by `base.yml` after every build pushed to `base/week5` (or by hand, `lab-disk=true`), takes the run's TEST image, seals it with the lab's long-lived test keys (D133), seals it a second time to check that sealing with a fixed key is deterministic, installs it with `os/tools/make-disk-subvol` into a 12 GB raw disk in the D101 layout, and publishes the disk compressed with zstd (artifact `lab-disk-x86_64`, kept 7 days) with the db certificate as PEM, DER and an EFI signature list. It is the only job that names the `lab-signing` environment; the integrity and repro jobs keep their per-run throwaway keys. The private keys are written from the environment's secrets into the job's temporary directory, checked against the committed certificates (by the hash of the public key), and deleted after sealing.

The first lab disk (integrity run of base run 49407424231) was made before D133, inside the integrity job, sealed with that run's throwaway test key.

### 2.2 What changed in the image for the lab

The TEST image now also logs root in on the virtual consoles (`getty@.service.d/50-rouge-test-autologin.conf`, element `test/autologin.bst`), not only on the serial console. The machine has no serial console we can reach; without this the screen shows a login prompt for a root account that has no password. The product image is unchanged.
