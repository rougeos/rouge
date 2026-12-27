# 21. Boot integrity: what guarantees the OS is exactly what was shipped

**Status: Partly decided; the rest proposed, awaiting owner decision.** Decided so far, in [open-questions.md](open-questions.md):

- **D102, the requirement.** Everything the machine runs from its disk, outside the users' folders and the shared config, must be exactly what was shipped, verified cryptographically at boot and when read, and a system that fails verification must not run.
- **D103, the scope of the guarantee.** Guaranteed, as long as our signing key stays secret:
  - any offline change to the boot loader, the kernel or the OS files is detected, and the changed system does not run;
  - a different system booted on the machine does not get the keys held by the TPM.

  Accepted as outside what a software design can guarantee:
  - someone with physical access reconfiguring the firmware;
  - a compromise of the running system in memory;
  - theft of our signing key.

  Booting an older, validly signed but vulnerable system **must** be closed by rollback protection.

- **D106, Secure Boot (2026-12-11).** Secure Boot is strongly encouraged but not mandatory, against this document's recommendation. The OS installs and runs with it off, and says clearly when it is off. On such a machine the guarantee of D102 does not hold (section 7.2).
- **D107, debug builds (2026-12-11).** Debug builds are signed with a separate key that product machines never trust (section 2.11).

- **D120, TPM binding (2026-12-11).** Each user's folder key is bound to the TPM as well as the password, with a recovery key; recovery keys are to be held through cloud services the project will introduce (section 3.4).
- **D121, signing keys (2026-12-11).** The first signing key is a private key held as a GitHub secret; machines trust two keys so that keys can be rotated; signing moves to a cloud-held key over time (section 12, question 6). **D125:** the second key's private half is generated and kept offline by the owner, never placed in GitHub.

This document is the design behind those decisions. **The rest of Q104 is now designed in section 6 (2026-12-11), as a proposal awaiting the owner:** which keys exist, how they are created, the protected signing job, rotation on installed machines, what a user's folder key is bound to with Secure Boot on or off, recovery keys until a cloud service exists, rollback protection in the first signed release, and whether a developer mode remains. **What the owner will be asked to do is listed in section 6.0.** Of section 6, only TEST forms are built: the lab image is signed in a job on `main` with a key held as a GitHub secret (D133, `.github/workflows/lab.yml`, `os/tools/seal-image`). The rest is not built, and no real key exists.

The owner questions it raises are section 12, questions 12 to 21. Smaller open choices are also listed in section 12. Related: Q33 (enrollment), Q114 (the guarantee on Apple Silicon Macs, which are among the first hardware, D117).

Research date: 2026-12-10. The design was written as desk research. Since then, part of the chain has been built and tested on x86_64, in GitHub Actions, with throwaway test keys only ([08](08-base-build.md), week two). The start of section 2 lists what is built and tested; the rest of this document is still the proposal. Claims about outside projects carry links. Anything I could not confirm from a primary source is marked **(unverified)**. Where only a search summary or an abstract was read, it says so.

---

## Summary (one page)

### The guarantee, in words the owner can repeat

> When a Rouge machine starts with Secure Boot on, the firmware checks our signature on the boot loader and on the kernel image before running either. That signed kernel image contains the kernel, the early boot programs, the kernel's options and a fingerprint of the whole OS. From then on, every time any OS file is read from disk, the kernel checks it against that fingerprint. Anything that does not match is never used: the firmware refuses an altered boot file, an altered OS file cannot be read, and a system whose files do not match does not start. System settings and state are rebuilt in memory from the verified image at every start. Nothing else on the disk is run except what is in the users' folders and the shared config. The secrets that open the shared config, and, if the owner agrees, each user's folder, are released by the machine's security chip (TPM) only to that unmodified system.

The guarantee rests on three things, and on nothing else:

1. **The machine's firmware is honest and Secure Boot is on**, trusting our key.
2. **Our signing keys stay secret.**
3. **Cryptography holds**: SHA-256/SHA-512 hashing, and RSA or ECDSA signatures.

Secure Boot is not mandatory (D106): a user may run with it off, and on that machine condition 1 fails and the guarantee does not hold. The OS says so clearly.

Within those three conditions, the guarantee is **proven by cryptography**: changing one byte of the boot path or of any OS file, without our key, is detected every time. Outside them, nothing in software can promise it (section 4).

**What it does not mean.** It does not mean the *running* system cannot be attacked. A bug exploited while the machine runs can take over memory until the next restart. It also does not cover what users install into their own folders: Flatpak apps and containers run from there. "The OS is exactly what we shipped" is guaranteed. "The machine runs only what we shipped" is not.

**Secure Boot alone is not enough.** The owner asked whether this is "pretty much what Secure Boot ensures". It is not. Secure Boot checks only the boot loader and the kernel image, once, at power-on. Our guarantee needs four more links:

- the kernel's options and early boot programs signed together with the kernel (a *unified kernel image*);
- a fingerprint of the entire OS inside that signed image;
- the kernel checking every file against that fingerprint *on every read*;
- settings and state that are not kept on disk.

The TPM adds a fifth: secrets that only the unmodified system can obtain.

### Attack, what stops it, residual risk

| Attack | What stops it | Residual risk |
| --- | --- | --- |
| Someone changes OS files on the disk while the machine is off | Every file is checked on read against the fingerprint in the signed kernel image; a mismatch is a read error, and the system does not start if the OS image itself is altered | None for content. Bugs in the code that parses unverified disk structures (btrfs, FAT, LUKS headers) remain an attack surface (section 1.4) |
| Someone changes the kernel, boot loader or kernel options on disk | The firmware refuses an image whose signature does not match; the options are inside the signed image, and anything typed at the boot menu is ignored | None while the firmware is honest |
| Someone adds a kernel module, system extension, credential or option file | Modules must carry our signature; extensions, credentials and add-ons are switched off or must be signed (section 2.7) | None, once the switches are tested |
| Someone boots another OS from USB | It can read the unencrypted OS (which is public anyway) and change it, which is then detected. It cannot get TPM secrets, so it cannot open the shared config or, with TPM binding, any user's folder | It can show a fake sign-in screen to capture a password (section 4.5) |
| Someone with a few minutes alone with the machine (the "evil maid") | All of the above. Changing Secure Boot settings changes what the TPM measures, so the TPM refuses its secrets and the user is warned | Firmware attacks (section 4.1); hardware attacks on the TPM (section 4.2); a fake sign-in screen |
| Malware gains root while the machine runs | Kernel lockdown; signed modules only; read-only, verified OS files; nothing on disk persists outside users' folders and shared config | Full control of the running system until restart; it can plant data in users' folders and shared config (section 4.3) |
| Our signing key is stolen | The online key used only by a separate, approved signing step; offline keys on hardware tokens; rotation and revocation through a transition release (section 6) | Machines trust whatever the thief signs until revocation reaches them (sections 4.4 and 6.5) |
| An older, validly signed but vulnerable version is put back on the disk | A security version number in each release, recorded in the TPM; the boot refuses anything lower (section 5) | A machine whose TPM was cleared will boot an old version, but with no secrets |
| A tampered update is downloaded | Registry digests, our signature on the image, then the firmware's and kernel's own checks at the next boot (section 8) | None: a tampered update cannot be booted |

### What exists already, and what is ours to build

| Provided upstream (to verify on our stack) | Ours to build |
| --- | --- |
| Signed unified kernel images (UKIs) with the composefs fingerprint on the command line: bootc's "sealed images" (`bootc container ukify`) | Moving our build from separate kernel and initramfs files to a sealed UKI |
| Per-file verification: composefs, overlayfs `verity=require`, fs-verity on btrfs | A separate signing step in CI, with keys in hardware |
| systemd-boot, systemd-stub, ukify, systemd-measure, signed TPM policies, systemd-cryptenroll | Key enrollment in our installer |
| Kernel lockdown and module signature enforcement | Signing Nvidia's modules in the signing step |
| Transient `/etc`, in memory, through bootc's root setup | The security version check against the TPM (rollback protection) |
| systemd factory reset, boot counting, TPM measurements, `systemd-report` quotes | Binding users' folders to the TPM (homed cannot do it today) |
| | Updating systemd-boot on the ESP (bootc does not) |
| | Boot counting for bootc's composefs backend |
| | The user-visible failure screens and the sign-in picture |
| | The tamper test suite |

### Order of work for the build pipeline

1. A sealed UKI signed with a **test key**, booting under OVMF with Secure Boot on and our test key enrolled, x86_64 first.
2. Kernel lockdown, module signature enforcement, and the boot command-line hardening in section 2.9.
3. The tamper test suite (section 9) running on every image, first on x86_64 with KVM.
4. Transient `/etc` and `/var`, with the inventory test that nothing else persists.
5. The key ceremony and the separate signing job (section 6): the online key as a GitHub environment secret (D121), offline keys on two tokens (D125); module signing, Nvidia included. A cloud-held key later.
6. The TPM: a signed PCR policy, the machine area of [04](04-state-model.md) section 3.6, then the security version counter.
7. aarch64: the same suite, on the owner's Mac (D104). QEMU under HVF now boots our image with a software TPM when the TPM's physical-presence interface is off ([08](08-base-build.md) section 6.2).
8. Installer enrollment on real hardware, then user folders bound to the TPM.
9. Attestation: published expected measurements per release.

**Where this stands** ([08](08-base-build.md), week two): steps 1, 3 and 4 are built and tested on x86_64 in GitHub Actions, with throwaway test keys. Of step 2, lockdown and module signature enforcement are built. Of section 2.9's other options, spec 08 lists only `systemd.volatile=state` on the signed command line; `rd.shell=0`, `rd.emergency=reboot`, `systemd.import_credentials=no` and `systemd.image_policy=` are not among the options it lists. Steps 5 to 9 are not started.

### Questions only the owner can answer (detail in section 12)

1. Bind each user's folder to the TPM as well as the password? **Decided (D120): yes**, with a recovery key per user. Cost: moving a disk to another machine, or a TPM failure, needs the recovery key.
2. Is Secure Boot mandatory? **Decided (D106): no, but strongly encouraged.** The recommendation had been yes, with a labelled developer mode.
3. Where the signing keys live. **Decided (D121):** start with a private key held as a GitHub secret, with two keys trusted so keys can be rotated, and move to a cloud-held key over time. The recommendation had been a cloud HSM from the start.
4. What a debug build may be. **Decided (D107):** signed with a separate debug key that product machines never trust.

New questions from the design of section 6 (section 12, questions 12 to 21): the offline keys as two tokens or one copied key; one online key for every purpose; what a folder is bound to with Secure Boot off; the folder key during sleep; the recovery key at setup; developer mode; a separate GitHub identity for agents; and smaller ones.

Smaller choices, also in section 12:

- machines without TPM 2.0;
- which Microsoft keys stay trusted;
- the sign-in picture;
- the lockdown mode;
- a transparency log.

Rollback protection is required (D103); section 5 is the proposed mechanism.

---

## Terms used

- **Firmware (UEFI):** the program in the machine's flash chip that starts before any OS.
- **Secure Boot:** a firmware feature that runs a boot program only if it is signed by a key in its trust database. The key databases:
  - **PK** (platform key) controls the others.
  - **KEK** (key-exchange keys) may update db and dbx.
  - **db** holds the keys that may sign boot programs.
  - **dbx** holds revoked signatures and hashes.
- **Setup mode:** a firmware state with no PK, in which any program may write the key databases.
- **shim:** a small boot program signed by Microsoft that lets Linux distributions boot under Microsoft's keys.
- **MOK** (Machine Owner Key): a key the user adds to shim's own list.
- **systemd-boot:** the boot menu we use. **systemd-stub:** the small program at the front of a UKI that unpacks and measures it.
- **UKI** (unified kernel image): one signed EFI file holding the kernel, the initrd, CPU microcode and the kernel command line.
- **initrd:** the early boot programs that prepare and mount the real root filesystem.
- **composefs:** the way bootc stores the OS. File contents live in a content-addressed store; a small EROFS image holds names, permissions and each file's fs-verity digest. The SHA-512 digest of that EROFS image is the **composefs digest**: the fingerprint of the whole OS.
- **fs-verity:** a kernel feature that checks every block of a file against a hash tree when it is read.
- **Sealed image:** bootc's name for an image whose signed UKI carries the composefs digest on its command line.
- **TPM:** the security chip. It records **measurements** (hashes of what booted) in **PCRs**, and releases a key only if the PCRs satisfy a **policy**. A **signed PCR policy** accepts any PCR values that our key has signed, so updates need no re-enrollment.
- **NV index:** a small piece of TPM storage that survives power-off.
- **Lockdown:** a kernel mode that stops even root from changing the running kernel.
- **Security version (SVN):** a number in each release that rises when an older release must never boot again.
- **Machine area:** the small TPM-opened encrypted store for shared config ([04](04-state-model.md) section 3.6).

---

## 1. The guarantee, stated precisely

**Decided (D103).** The scope below is accepted by the owner. In short, as long as our signing key stays secret:

- any offline change to the boot loader, the kernel or the OS files is detected, and that system does not run;
- a different system booted on the machine does not get the TPM-held keys;
- an older, validly signed but vulnerable system does not run either; rollback protection is required (section 5).

What remains outside the guarantee is accepted as such and set out in section 4. The design details in this section, and the means listed, are still proposals.

### 1.1 What is verified, by what, and when

| What | Verified by | When | On failure |
| --- | --- | --- | --- |
| The boot loader (systemd-boot) | The firmware, against db | Every power-on, before it runs | The firmware refuses to run it; it tries the next boot entry or shows its own error |
| The UKI: kernel, initrd, microcode, command line, the composefs digest | The firmware, through systemd-boot, against db | Every boot, before it runs | Same: the entry does not start; the user can choose the previous version |
| The OS image's structure: every file name, permission, owner, link and each file's expected digest | The initrd, which checks the EROFS image's fs-verity digest against the composefs digest on the signed command line | Every boot, when the root is mounted | The root is not mounted and the system does not start (section 3.5 describes the screen) |
| The contents of every OS file: programs, libraries, kernel modules, firmware blobs, configuration defaults | The kernel: overlayfs compares each file's fs-verity digest with the one recorded in the EROFS image when the file is opened, and fs-verity checks every block as it is read | Every open and every read, for as long as the system runs; nothing is trusted because it was checked earlier on disk | The read fails with an I/O error (EIO), or the process is killed (SIGBUS) for memory-mapped files. Altered data is never handed to any program ([kernel overlayfs](https://docs.kernel.org/filesystems/overlayfs.html), [kernel fs-verity](https://docs.kernel.org/filesystems/fsverity.html), [bootc security chain](https://bootc.dev/blog/2026-may-04-sealed-images-security-chain/)) |
| Kernel modules loaded at run time | The kernel, against the module key built into it | Every load | The load is refused ([module signing](https://docs.kernel.org/admin-guide/module-signing.html)) |
| `/etc` and `/var` | Not verified. They are rebuilt in memory at each boot from the verified image (section 2.6) | Every boot | Not applicable: nothing is read from disk |
| An OS update | Registry digests and our image signature before staging, then all of the above at the next boot | Download, then boot | The update is not staged; or, if it somehow is, it does not boot and the previous version stays |

### 1.2 Which parts are proven by cryptography, and which rest on something else

- **Proven by cryptography, given the three conditions above:**
  - the boot loader and UKI are the bytes we signed;
  - the command line is the one we signed;
  - the OS tree has the structure we built;
  - every OS file read has the content we built.

  Breaking any of these needs our private key or a break of SHA-256, SHA-512 or the signature algorithm.
- **Rests on hardware behaving as specified:**
  - that the firmware actually checks signatures, and has no exploitable bug;
  - that Secure Boot cannot be switched off without the change being measured;
  - that the TPM records measurements faithfully and keeps its keys.
- **Rests on keys staying secret:** our Secure Boot signing key, PCR policy key and module key.
- **Not covered:** the running system's memory; the content of users' folders and of the shared config; the firmware itself and its settings; anything a user installs.

### 1.3 "What was shipped" and reproducible builds

What the machine verifies is "what we signed". Reproducible builds (D10) let anyone check that what we signed is exactly what the public sources produce. The signing step signs only an artifact that two independent builds agree on (section 6.11), and every signature can be stripped off to compare against an independent rebuild. When bit-for-bit builds are reached, the guarantee extends from "what we signed" to "what anyone can rebuild from the published source". Until then it is "what we signed".

### 1.4 The exact edge of the guarantee: unverified input that remains

Even with every OS file verified, the system reads a few things from disk that no signature covers. An attacker with the disk can change them. They cannot turn them into OS code. They can only exploit a bug in the code that parses them.

| Unverified input | Who parses it | What an attacker can do with it |
| --- | --- | --- |
| The btrfs filesystem's own metadata, on the partition that holds the OS store, the users' folders and the machine area | The kernel's btrfs driver, before any file is verified | Craft metadata that triggers a btrfs bug. Swapping file contents is caught by fs-verity, but the parser runs first. A dm-verity partition, as GNOME OS uses, avoids this, at the cost of fixed-size partitions (rejected by D101) |
| The ESP: its FAT filesystem, `loader.conf`, the random seed, boot counter file names | The firmware and systemd-boot | Change the menu timeout or the default entry, or choose between two of our signed versions. The firmware's own image parsers have had bugs exploitable from the ESP ([LogoFAIL](https://kb.cert.org/vuls/id/811862)) |
| EFI variables (boot order, systemd-boot settings) | The firmware and systemd-boot | Change the boot order, or boot something else that the firmware trusts (section 7.2) |
| LUKS2 headers of the users' folders and the machine area | cryptsetup | Corrupt them or substitute them; [04](04-state-model.md) section 3.6 handles the machine area's case |
| bootc's own state files beside the deployments | bootc and its initrd unit | bootc 1.17.5 fixed exactly such a hole: an on-disk `meta.json` could switch off verity enforcement ([bootc releases](https://github.com/bootc-dev/bootc/releases)). Rule for us: the initrd decides verification **only** from the signed command line, and a tamper test checks it |
| Data in the shared config and users' folders | NetworkManager, BlueZ, our desktop, apps | By design this is user data, not OS. An offline attacker cannot write meaningful data into either, because both are encrypted with keys they lack; they can only corrupt it or put back an old copy |

This is the precise meaning of "hard guarantee" here. **Content** is guaranteed. **Parsers of unverified containers** are ordinary code with an attack surface, kept small and fixed by updates like any other vulnerability.

### 1.5 Threat model

| Attacker | Capability assumed | Goal | Outcome under this design |
| --- | --- | --- | --- |
| **Offline disk modification** | Removes the disk, or the machine is off; reads and writes any byte | Make the OS run their code | Fails. Changes to the boot loader or UKI fail the firmware's check. Changes to OS files fail the per-read check. Settings and state are not on disk. Parser bugs are the residual risk (1.4) |
| **Boots another OS on the machine** | USB boot of anything the firmware trusts, or Secure Boot off | Read secrets; change the OS | Reads nothing secret: TPM policies refuse. Changes are detected at our next boot. Can display a fake sign-in screen (4.5) |
| **Evil maid** | Minutes of physical access, possibly twice; may enter firmware setup if it has no password; may attach hardware | Plant something that runs later inside our OS, or capture a password | Planting in the OS fails as above. Changing Secure Boot keys or state changes PCR 7, so TPM secrets are refused and the user sees a warning. Residual risk: firmware implants, TPM interposers, a fake sign-in screen (section 4) |
| **Root at run time** | Code running as root in the booted, genuine system | Persist across reboot; change the kernel | Cannot change verified files or the kernel: lockdown, signed modules, read-only fs-verity files. Cannot write a bootable UKI without our key. Can do anything to the running session until reboot. Can plant data in users' folders and shared config, and code in a user's own apps (4.3) |
| **Has stolen our signing key** | Can sign boot programs, UKIs, PCR policies and modules | Make machines boot their code | Succeeds until revocation (4.4, 6.5). This is why the online key is used only by a separate, approved signing step, and why the keys to recover with are kept offline, on hardware tokens (6.1) |
| **Downgrade** | Puts an older, validly signed release, with a known hole, on the disk or serves it as an update | Run the vulnerable version, then exploit it | The security version check refuses it; an older release cannot get TPM secrets either (section 5) |

---

## 2. The chain, link by link

The state of our build, first measured in week two ([08](08-base-build.md) sections 6 to 10). **Every result here is from x86_64, in GitHub Actions, under QEMU with KVM, OVMF with Secure Boot on, and a software TPM. The only keys enrolled are throwaway test keys, made in each CI job and deleted at its end** ([08](08-base-build.md) section 7.3). No real key exists yet.

- bootc 1.17.6 with its composefs backend, and systemd-boot.
- **The D101 layout**: an EFI system partition plus one btrfs partition, the OS in its own subvolume (`@os`), no BIOS-boot partition. The signed command line cannot name a disk, so the root is found by its partition type and the command line adds `rootflags=subvol=@os`. The sealed image therefore boots only from that layout ([08](08-base-build.md) section 6.3).
- **A sealed UKI**: kernel, initramfs and command line in one file, signed with the test db key. systemd-boot is signed with the same key. Sealing runs in CI after the build, outside BuildStream ([08](08-base-build.md) section 7.1). The initramfs holds only what finds the disk, so one UKI is about 45 MB on x86_64 ([24](24-performance.md) section 12.12).
- **The OS fingerprint on the signed command line** (2.5): `composefs.digest=v1-sha512-12:<hex>`, with the older `composefs=<hex>` as a fallback. The sealing step refuses a command line whose digest carries the `?` that would make fs-verity optional.
- **Our own kernel**: every module signed, unsigned modules refused (`MODULE_SIG_FORCE`), and `lockdown=integrity` and `module.sig_enforce=1` on the signed command line (2.4).
- **`/etc` and `/var` in memory** (2.6).
- **Section 9's tamper tests, automated** and passing (9.1).

Built since, in part:

- **The TPM layer** (section 3): the machine's ID and the machine area's key come from the TPM. Binding them to the measured start-up state is not built (Q138).
- **Rollback protection** (section 5): the updater refuses an older version by its number (D194). The same check at start-up is not built (T246).
- **The signing job** (section 6): for the lab's TEST images only (D133).

Not built: real keys, enrollment on real machines (section 7), the failure screens (3.5), and all of this on aarch64. aarch64 images are built but not booted in sealed form (D104).

So on x86_64, with test keys, the chain from the firmware to every OS file read is active: the signed boot loader, the signed UKI, the fingerprint on its command line, per-file verification, lockdown and signed modules. What is missing is everything that depends on the TPM or on held keys. One problem is open: the kernel logs fs-verity errors on correct data (2.5, Q109).

### 2.1 Firmware Secure Boot and whose keys are trusted

- **Mechanism.** The firmware runs only EFI programs signed by a key in db and not revoked in dbx. Changes to Secure Boot state and to the keys used are measured into PCR 7.
- **Whose keys.** A stock PC trusts Microsoft's keys:
  - the Windows CA;
  - the third-party UEFI CA, which signs every distribution's shim and many device option ROMs;
  - since 2023, a separate Option ROM CA.

  The 2011 certificates expired in June 2026. New shims are signed with the 2023 CA only, so a machine that has only the 2011 certificate does not boot them ([Microsoft](https://support.microsoft.com/help/5062710), [Microsoft tech community](https://techcommunity.microsoft.com/t5/hardware-dev-center/signing-with-the-new-2023-microsoft-uefi-certificates-what/ba-p/4455787), [LWN, July 2026](https://lwn.net/Articles/1079808/)).
- **Ours (D18).** Our own key must be in db, or in shim's MOK list. Enrollment is section 7.
- **What trusting Microsoft's third-party CA means.** Any Microsoft-signed shim from any distribution boots on the machine, along with any old vulnerable one not yet in dbx. Our OS's own verification does not depend on this: our UKI checks our OS. But it gives an evil maid a signed path to run other code before ours. The TPM catches that path, because PCR 7 records which authority approved each boot program (section 3).

### 2.2 The boot loader

- **systemd-boot**, signed with our db key. It verifies UKIs through the firmware's own image loading.
- **Settings.** It reads `loader.conf` and EFI variables. These are unsigned, and choose only the default entry, the timeout and similar. The menu editor defaults to **on** ([loader.conf](https://www.freedesktop.org/software/systemd/man/latest/loader.conf.html)). We set `editor no` anyway, even though a UKI ignores edited options (2.9).
- **Type #1 entries**, which are separate kernel and initrd files, as in week one's build, must not exist in the product. Their initrd and command line are not covered by the signature.
- **Gap: nothing updates systemd-boot on the ESP.** bootc runs its bootloader updater only at install, and sealed images exclude it ([bootc-bootloaders](https://www.mankier.com/7/bootc-bootloaders)). We need a small, signed update step for systemd-boot: `bootctl update` with our signed binary, run by our update service. Ours to build.

### 2.3 Unified kernel images

- **Mechanism.** One EFI file holds the kernel, initrd, microcode and command line, plus `.pcrsig` and `.pcrpkey` sections for the TPM policy (3.2) and an `.sbat` section. It is signed as one unit, so none of its parts can be swapped.
- **bootc support.** bootc builds sealed UKIs in three stages: lint, split the kernel from the root filesystem, then `bootc container ukify`. That last stage computes the composefs digest and bakes it and `/usr/lib/bootc/kargs.d` into the signed command line. bootc 1.17.6 writes the digest in two forms: `composefs.digest=v1-sha512-12:<hex>`, the form it reads first, and the older `composefs=<hex>` as a fallback ([08](08-base-build.md) section 7.1). Prerequisites:
  - systemd-boot;
  - no bootupd;
  - fs-verity on the root filesystem.

  ([bootc-sealed-images](https://www.mankier.com/7/bootc-sealed-images), [bootc-composefs](https://bootc.dev/bootc/bootc-composefs.7.html).)
- **Signing in a separate step** works: build the UKI unsigned, sign it elsewhere, inject it. Streamlining this is tracked upstream as #1498 (seen in a search summary only).
- **Built and tested** (x86_64, GitHub Actions, test keys; [08](08-base-build.md) section 7.1). Our sealing step signs systemd-boot, builds the UKI with `bootc container ukify`, and checks that the digest bootc computes when it imports the sealed image equals the one in the UKI. bootc 1.17.6's path needed `--no-sign-kernel`: the UKI as a whole is signed, not the kernel inside it. Tamper tests T4 to T7 pass (9.1).
- **Status.**
  - bootc declared the composefs backend stable in 1.17.0, on 2026-10-06 ([releases](https://github.com/bootc-dev/bootc/releases)).
  - Red Hat calls sealing a Technology Preview in RHEL 10 ([Red Hat docs](https://docs.redhat.com/en/documentation/red_hat_enterprise_linux/10/html/using_image_mode_for_rhel_to_build_deploy_and_manage_operating_systems/cryptographic-sealing-of-bootc-images-technology-preview), search summary only).
  - Fedora published sealed test images for x86_64 and aarch64 in April 2026, with test keys and "not for production" ([announcement](https://tim.siosm.fr/blog/2026/04/28/sealed-atomic-desktops-test-images/), [repository](https://github.com/travier/fedora-atomic-desktops-sealed)).
  - Dakota uses the composefs backend without a UKI today, so it is not sealed ([dakota#2017](https://github.com/projectbluefin/dakota/issues/2017)).
  - **No one ships sealed images to users yet. We would be among the first.**
- **The SBAT entry.** fdsdk's systemd sets its own SBAT distribution name ([systemd-base.bst](https://gitlab.com/freedesktop-sdk/freedesktop-sdk/-/raw/freedesktop-sdk-26.08.6/elements/components/_private/systemd-base.bst)). We add our own vendor line through `ukify --sbat` ([ukify](https://man7.org/linux/man-pages/man1/ukify.1.html)) rather than patching that element. SBAT matters only if a shim is ever in our chain (section 5).
- **On aarch64,** a machine whose firmware does not supply a correct devicetree needs one inside the UKI. One read from the ESP would be unverified. systemd-stub accepts a devicetree from a type #1 entry only with Secure Boot off ([NEWS](https://github.com/systemd/systemd/blob/main/NEWS), v263-rc).

### 2.4 Kernel lockdown and signed modules, Nvidia included

- **Lockdown.** Lockdown in `integrity` mode stops root from changing the running kernel. It blocks:
  - writing kernel memory through `/dev/mem`, `/dev/kmem` and `/dev/port`;
  - unsigned kexec;
  - unencrypted hibernation;
  - raw I/O ports and MSR writes;
  - ACPI table overrides;
  - kprobes and BPF writes to kernel memory.

  ([kernel_lockdown(7)](https://man7.org/linux/man-pages/man7/kernel_lockdown.7.html).)

  `confidentiality` mode also stops reading kernel memory. **Proposed: `integrity`**, which is enough for D102 and breaks less tooling. The owner may prefer `confidentiality`, the macOS-like default; it costs little on a machine with no host terminal. One known cost, from reading the kernel source and not from a test ([24](24-performance.md) section 5.3): schedulers loaded at run time through sched-ext read kernel memory when they exit, which `confidentiality` blocks, so they would stop working; under `integrity` they should load.
- **Modules.** `CONFIG_MODULE_SIG_FORCE`: only modules signed by a key built into the kernel load ([module signing](https://docs.kernel.org/admin-guide/module-signing.html)).
- **Why sign modules at all, when the module tree is already verified?** Because root at run time could otherwise load a module from memory or from a writable directory. That would not be a verified file. Signatures close that path independently of the filesystem.
- **Nvidia.** The open kernel modules are built from Nvidia's release against our kernel in CI, as Dakota does ([07](07-from-source-base.md) section 4.1), and signed with our module key **in the signing step**. They then sit in the verified tree like every other module. The GSP firmware they load comes from `/usr/lib/firmware`, which is verified too.
- **Consequence for D13.** Nvidia users need no enrollment beyond the one every user makes for our Secure Boot key. The module key is compiled into our kernel, so no MOK is needed for modules.
- **Today** (x86_64, GitHub Actions, test keys; [08](08-base-build.md) sections 8 and 9). Our kernel is in the image: freedesktop-sdk's kernel source and configuration, plus `MODULE_SIG_FORCE`, with every module (2,175) signed, and lockdown in `integrity` mode. Tamper test T8 passes: a module with its signature stripped and one signed with another key are both refused, and lockdown refuses writes to `/dev/mem`. The module key is a test arrangement: it is generated inside one build step and destroyed, so the kernel cannot be reproduced bit for bit, and no module built later, Nvidia's included, can be signed for it. Section 6.1 explains why that does not fit the product.
- **freedesktop-sdk's kernel cannot be used under Secure Boot** ([08](08-base-build.md) section 8.3). Its modules are unsigned, so under Secure Boot the kernel enters lockdown and refuses every module, and the system does not boot. It also trusts freedesktop-sdk's public test certificate, whose private key is published, so anyone could sign a module it accepts. The guarantee needs our own kernel.

### 2.5 The OS tree, verified on every read

- **Mechanism, as built by bootc.**
  - The root is an overlay of the EROFS metadata image on the content store, mounted with `verity=require`.
  - Each file's expected fs-verity digest is in the EROFS image, and the EROFS image's own digest is on the signed command line.
  - A strict digest argument requires fs-verity on every object. A `?` before the digest, or `--allow-missing-verity`, would make it optional and **must never be used**.
  - A running machine can be checked: `findmnt -t overlay /` shows `verity=require`.
- **The kernel option that carries the fingerprint** ([08](08-base-build.md) section 7.1). The signed command line carries `composefs.digest=v1-sha512-12:<hex>`, the digest of the EROFS image in format version 1, which bootc 1.17 writes and reads first. It also carries `composefs=<hex>`, the older form (format version 2 of the same tree), kept by bootc as a fallback. Whether to keep the fallback is an open question in [08](08-base-build.md) section 16. The kernel itself does not use either option. **What enforces it is bootc's root setup in the initramfs** (`bootc-root-setup.service`): it mounts only the composefs image whose fs-verity digest is the one given, requires fs-verity on that image and on every file object, and refuses to mount the root otherwise. The digest is trusted because the command line is inside the signed UKI, and under Secure Boot systemd's stub ignores any command line the boot loader passes.

  ([bootc-composefs](https://bootc.dev/bootc/bootc-composefs.7.html), [deploying sealed images](https://bootc.dev/blog/2026-may-07-sealed-images-deploying/).)
- **On btrfs.**
  - btrfs has supported fs-verity since kernel 5.15.
  - bootc added btrfs to its CI in 1.17.5 ([releases](https://github.com/bootc-dev/bootc/releases)).
  - Our sealed image runs on btrfs with the composefs backend and `verity=require` (x86_64, GitHub Actions, test keys; [08](08-base-build.md) section 9). Tamper tests T1 to T3 pass: a changed byte in an OS file read at boot stops the boot, a changed byte in another file gives an I/O error when read, and a changed byte in the EROFS image stops the root from mounting.
  - **Resolved on 2026-12-12 (Q109): this was a btrfs bug in Linux 7.2 to 7.3.7, fixed in 7.3.8; on our 7.3.8 image the untouched disk boots with zero such messages, and the baseline test fails on any ([08](08-base-build.md) section 9.1). The description below is kept as the record of what was seen on 7.3.7.** fs-verity errors on correct data ([08](08-base-build.md) section 9.1). On the untouched disk, every object reads back correctly, on the host and in the booted system. Yet the kernel logs `fs-verity … FILE CORRUPTED!` for some blocks: 45 such messages in one boot and 139 in another, lower bounds because the kernel rate-limits them. Most rejected blocks read as all zeros, and the next read returns the right data. No wrong byte reaches a program, so the guarantee holds, but something below fs-verity misbehaves. Host caching is ruled out, and it happens with both our kernel and freedesktop-sdk's (both 7.3.7). The cause is not known. Until it is, a real failure would look the same in the logs. A forum report shows similar errors on btrfs with an ostree system ([Fedora discussion](https://discussion.fedoraproject.org/t/fs-verity-file-corrupted-errors-on-ostree-file-despite-btrfs-scrub-showing-no-errors/165159)); whether it has the same cause is **unverified**.
- **Required version.** bootc 1.17.5 fixed a bypass of verity enforcement through an on-disk file, and hardened the emergency-shell fallback. Our pinned 1.17.6 includes the fix. The CVE number is from a third-party listing only ([stack.watch](https://stack.watch/vuln/CVE-2026-137035/), **unverified**). Rule: never pin a bootc older than 1.17.5.

### 2.6 `/etc`, `/var`, and anything else writable outside users' folders

- **bootc's defaults.** `/etc` and `/var` are mutable and persistent, and **outside the seal** ([bootc security chain](https://bootc.dev/blog/2026-may-04-sealed-images-security-chain/)). A persistent `/etc` would break the guarantee: a changed unit file or `ld.so.preload` there runs at every boot.
- **Ours.** Set in `/usr/lib/composefs/setup-root-conf.toml` ([bootc-setup-root-conf](https://www.mankier.com/5/bootc-setup-root-conf)):
  - **`/etc`:** `[etc] mount = "transient"`, an in-memory copy of the image's verified `/etc`, discarded at shutdown. `none`, a read-only `/etc` served straight from the image, would be stricter, but leaves nowhere for the few files systemd writes at run time. Proposed: `transient`, with the build test listing every file written there.
  - **`/var`:** in memory as well, with the machine area's directories bind-mounted into it ([04](04-state-model.md) section 3.4). Built with `systemd.volatile=state` on the signed command line, which bootc's root setup recognizes ([08](08-base-build.md) section 7.2).
- **What then persists on disk outside users' folders.**
  - The ESP (2.8).
  - bootc's content store and deployment records. The store is verified; the records are covered by section 1.4's rule.
  - The machine area, which is encrypted and opened only by the TPM or a user.
  - Users' encrypted folders.

  A CI test boots the image, writes as root everywhere it can, reboots, and checks that nothing else survived. That test is the "explicit, enumerated list" (D30), made enforceable.
- **Today** (x86_64, GitHub Actions, test keys; [08](08-base-build.md) section 7.2). `/etc` is transient and `/var` is a fresh tmpfs at every boot. The test above exists as E1: it writes as root into `/etc`, `/var` and every other writable mount that is not a tmpfs, checks that `/usr` cannot be written, reboots, and finds every write gone. It passes. The only writable disk mount left in the running system is the ESP at `/boot`. bootc's own update state is on the root partition, not under `/var`, and updates and fall-back work. What this breaks or leaves to build, such as the machine ID changing at every boot, logs lost at reboot and `/home` pointing into memory, is in [04](04-state-model.md) and Q110.

### 2.7 System extensions, credentials and add-ons that could inject content

systemd has several ways to add content at boot. Each is a hole unless switched off or required to be signed.

| Mechanism | What it would inject | systemd's own protection | Our setting |
| --- | --- | --- | --- |
| UKI add-ons (`*.addon.efi` beside the UKI or in `/loader/addons/`) | Extra command-line options, devicetrees, initrds | Loaded with the firmware's own image loader: under Secure Boot only an add-on that the machine's db (or a shim's MOK list) accepts is taken; measured into PCR 12. Its command line comes after ours, so a signed one can undo a switch of ours. v263-rc adds an opt-in mode that trusts unsigned add-ons on first use, which must stay off ([systemd-stub](https://www.freedesktop.org/software/systemd/man/latest/systemd-stub.html), [NEWS](https://github.com/systemd/systemd/blob/main/NEWS)) | We sign no add-ons. Tested (PA, 2026-12-19, [D178](../decisions/D178-nothing-from-outside-the-signed-image.md)): unsigned and self-signed add-ons in both places change nothing; add-ons signed with the product's db key are taken and do turn the credential import back on (the test's control, and the limit: the switches below hold as far as db holds only signers we trust, section 2.1 and T246). bootc's add-on support is experimental ([bootc-composefs](https://bootc.dev/bootc/bootc-composefs.7.html)); not used. Fedora's sealed images note that a signed add-on cannot be revoked ([repository](https://github.com/travier/fedora-atomic-desktops-sealed)) |
| Credentials in the ESP (`loader/credentials/*.cred`, `<uki>.efi.extra.d/*.cred`) | Settings and secrets passed to services: files to create, units, a console | Measured into PCR 12. PID 1 copies them unread; the unit that imports one decrypts it. One sealed to the machine's TPM with no PCR policy decrypts on that machine at every start (found by T216's test D2), so root, once, can leave one | Built (T218, D178): `systemd.import_credentials=no` on the signed command line of every image (`40-rouge-credentials.toml`); the TEST/dev image adds a later `=yes`, which its development door needs. A product image imports no system credential, in the initrd or on the root. Test PC: one start per way in, each with a control on the TEST image, and PID 1's own line that it skips the import, once in the initrd and once on the root. The image job and the sealing step fail unless the switch's occurrences are exactly `[no]` (product) or `[no, yes]` (TEST), read as PID 1 reads the line (`os/tools/kargs.py`). `systemd.credentials_boot_policy=` is not set: with no import it has nothing to act on |
| Credentials from SMBIOS or QEMU firmware config | Same | Imported by PID 1 by default | The same switch (test PC). Limit, tested as PC's control: systemd-stub appends the SMBIOS string `io.systemd.stub.kernel-cmdline-extra=` to the command line, under Secure Boot too (outside confidential VMs), so the host of a virtual machine can turn the import back on. A host already controls its guest; on hardware SMBIOS is the firmware's |
| System and configuration extensions (sysext, confext), including ones the stub passes into the initrd | Files overlaid on `/usr` or `/etc` | By systemd's source, the stub packs any `*.sysext.raw` or `*.confext.raw` from `loader/extensions/` or beside the UKI, signed or not, into the initrd (PCR 13); our tests did not observe it doing so. The initrd's default policy needs a signed image; on the root, unsigned images are accepted unless a policy says otherwise ([systemd-sysext](https://www.freedesktop.org/software/systemd/man/latest/systemd-sysext.html), [image policy](https://www.freedesktop.org/software/systemd/man/latest/systemd.image-policy.html)). systemd 261.5's sysext and confext do not read `systemd.image_policy=` from the command line | Not used, and refused in three places (T218, D178): the initrd carries no systemd-sysext (the dracut module is omitted and the image job checks); every sysext and confext unit systemd ships is masked (eight; the image job fails on one that is not); and `ImagePolicy=~` in `sysext.conf.d` and `confext.conf.d` makes the tools take no image at all, signed or not, if anything still calls them. No unit of ours may use `ExtensionImages=` or `ExtensionDirectories=` (lint). Test PE: four unsigned images on the ESP of the product and of the TEST image merge nowhere; on the TEST image each is listed by its tool, refused by the policy, and shown to work when let in by hand |
| Kernel command line given by the boot loader or the editor | Anything: `init=`, `systemd.debug_shell`, `rd.break` | With Secure Boot on and a UKI with a `.cmdline` section, systemd-stub ignores it (same man page) | Relied on, and tested |
| dracut's own hooks (`rd.break`, `rd.shell`) | A shell in the initrd | None beyond the command line | Sealed command line: `rd.shell=0 rd.emergency=reboot`. A published attack got a root shell from an initrd during TPM unlock ([Pulse Security](https://pulsesecurity.co.nz/advisories/tpm-luks-bypass)) |

### 2.8 The ESP and the boot loader's settings

- **What is on the ESP:**
  - systemd-boot, signed;
  - our UKIs, signed;
  - `loader.conf`;
  - boot counters, in file names;
  - a random seed;
  - firmware update capsules in transit;
  - the Secure Boot key files used at enrollment.
- **What an attacker can do with the unsigned parts:**
  - choose which of our signed versions boots (the security version check limits that, section 5);
  - change the timeout;
  - corrupt the random seed. systemd-boot mixes the seed with other entropy rather than trusting it alone (**from memory, unverified**).
- **What an attacker cannot do:** produce a bootable program.
- **Decided ([D416](../decisions/D416-a-version-that-does-not-start-is-left.md)): the boot counters are hints.** What the ESP may decide is which of our signed versions the loader tries. The counters are not evidence of anything: what a version did is recorded on the machine's own storage, and a version is set aside only when that record says the machine staged it ([08](08-base-build.md) section 10).
- **Today** ([08](08-base-build.md) section 6.3). The install path builds the D101 layout with `bootc install to-filesystem`: no BIOS-boot partition, UEFI boot only. The 1 GB ESP holds systemd-boot, signed, and the UKI. One UKI is about 45 MB on x86_64 ([24](24-performance.md) section 12.12), so the ESP has ample room for the three it must hold: the running version, its fallback and an update being written. Week one's `bootc install to-disk` layout no longer boots once the image is sealed. The installer should produce the D101 layout.

### 2.9 Kernel command-line editing

- **Under Secure Boot.** A UKI's command line is fixed by its signature, and anything passed from the menu is ignored (2.7).
- **Without Secure Boot.** Anything goes, the command line passed in is measured into PCR 12, and the TPM refuses.
- **Proposed sealed command line, beyond bootc's digest option (2.5).** Built: `lockdown=integrity`, `module.sig_enforce=1`, `systemd.volatile=state`, `rd.shell=0 rd.emergency=reboot` and `systemd.import_credentials=no` (`os/files/bootc/*.toml`). Tamper test T7a confirms that options given by the boot loader are ignored under Secure Boot.
  - `lockdown=integrity`;
  - `module.sig_enforce=1`, redundant with the build option;
  - `rd.shell=0 rd.emergency=reboot`;
  - `systemd.import_credentials=no` (built, T218);
  - (not `systemd.image_policy=`: systemd 261.5's sysext and confext do not read it; the policy is a drop-in in the image, 2.7);
  - `systemd.volatile=` as chosen in 2.6.
- **Every option the kernel and systemd accept is a decision.** A lint of the whole command line against an allowlist is not built; the build checks `systemd.import_credentials=` (`os/tools/kargs.py`).

### 2.10 Firmware updates

- **How they arrive.** Through fwupd and LVFS, as UEFI capsules. The machine's firmware verifies each capsule against the vendor's own key; that is outside our control and our guarantee. fwupd's metadata is signed.
- **What we sign.** fwupd's EFI helper must be signed with our db key, or capsule-on-disk must be used. It is one more signed program to keep minimal and track.
- **Effect on the TPM.** Firmware updates change PCRs 0 to 2, which our policy does not bind (3.2), so they need no re-enrollment. An update that rewrites db or dbx changes PCR 7 and is handled by the updatable policy (3.2).
- **dbx updates.** Microsoft's revocation updates go through fwupd. With our own PK on the machine (7.1), Microsoft's KEK must stay enrolled for them to apply.

### 2.11 Recovery and debug paths

Every path that gives a shell or runs other code must either be impossible in the product or change what the TPM measures.

- **Emergency and rescue modes.** They use `sulogin`, which refuses with a locked root account, unless `SYSTEMD_SULOGIN_FORCE` is set ([ENVIRONMENT.md](https://github.com/systemd/systemd/blob/main/docs/ENVIRONMENT.md)). The product locks root and never sets that variable. `systemd.debug_shell` would start an unauthenticated root shell ([debug generator](https://www.freedesktop.org/software/systemd/man/latest/systemd-debug-generator.html)); the sealed command line makes it unreachable. Tested on x86_64 with test keys ([08](08-base-build.md) section 9): in T7a a boot entry asking for `systemd.debug_shell=1` gets no debug shell, and in T3 the failed root mount ends in emergency mode, which is locked.
- **Going back to the previous version.** The boot menu offers both installed versions. Both are signed, and both must meet the security version (section 5).
- **Factory reset.** systemd has `systemd-factory-reset` and `systemd-tpm2-clear` (v258), with the firmware asking to confirm a TPM clear ([FACTORY_RESET](https://systemd.io/FACTORY_RESET)). bootc's own reset is not implemented ([bootc-composefs](https://bootc.dev/bootc/bootc-composefs.7.html)). Ours: delete the users' and machine subvolumes, request a TPM clear, reboot ([04](04-state-model.md) section 10).
- **Reinstalling.** Our installer on USB is a signed UKI like any other.
- **Debugging during development (Q10; key decided by D107).** A debug image is signed with a **separate debug key** that is never enrolled on product machines. A developer who wants it on real hardware enrolls the debug key. Their db then differs, PCR 7 changes, and TPM-bound data stops opening. This is the same bargain as ChromeOS developer mode, which wipes user data ([ChromeOS](https://www.chromium.org/chromium-os/chromiumos-design-docs/verified-boot)). The debug image may have a shell, persistent logs and `confidentiality` off. A product machine never boots it.

---

## 3. Measured boot and the TPM

### 3.1 What is measured

| PCR | What goes in | By whom |
| --- | --- | --- |
| 0–2 | Firmware code, its settings, option ROMs | Firmware |
| 4 | Every EFI program started (systemd-boot, the UKI) | Firmware |
| 7 | Secure Boot on or off; PK, KEK, db, dbx; which db entry approved each program | Firmware |
| 11 | Every section of the UKI, then the boot phases: `enter-initrd`, `leave-initrd`, `sysinit`, `ready`, `shutdown`, `final` | systemd-stub, systemd-pcrphase |
| 12 | Any command line, add-on or credential the stub accepted | systemd-stub |
| 13 | System extensions passed to the initrd | systemd-stub |
| 15 | Machine ID, mounted filesystems, volume keys (with `tpm2-measure-pcr=yes`) | systemd |

Sources: [TPM2 PCR measurements](https://systemd.io/TPM2_PCR_MEASUREMENTS/) and [crypttab](https://www.freedesktop.org/software/systemd/man/latest/crypttab.html). PCRs 4 and 7 follow the TCG standard rather than systemd's page. Since v259 systemd also has NV-based registers ("NvPCRs") for hardware, cryptsetup and verity events; since v262 their first write is allowed only from the initrd, under a signed PCR 11 policy (NEWS).

**Decided on 2026-12-25 by the OS coordinator (task T1548): no NvPCRs.** Nothing of ours reads them, and with them a power cut counts as a failed try on the TPM, which it must not. Their definitions are masked ([sealing.md](../os/docs/sealing.md) section 2.4).

**The composefs digest is on the UKI's command line, so it is inside PCR 11.** A TPM policy on PCR 11 is therefore a policy on the exact OS tree, not only on the kernel.

### 3.2 Releasing secrets only to an unmodified system

- **Signed PCR 11 policy.**
  - At build time, `systemd-measure`/`ukify` compute the PCR 11 values that each phase of this UKI will produce, sign them with our **PCR policy key**, and store the signature in `.pcrsig` and the public key in `.pcrpkey`.
  - A TPM object enrolled with `--tpm2-public-key` is usable whenever PCR 11 equals *any* value our key has signed.
  - Updates therefore need no re-enrollment ([systemd-measure](https://www.freedesktop.org/software/systemd/man/latest/systemd-measure.html), [systemd-cryptenroll](https://www.freedesktop.org/software/systemd/man/latest/systemd-cryptenroll.html), [Brave New Trusted Boot World](https://0pointer.net/blog/brave-new-trusted-boot-world.html)).
- **PCR 11 alone is not enough.** With Secure Boot off, or with a vulnerable but Microsoft-signed loader first in the chain, an attacker can load our genuine UKI and patch it in memory. PCR 11 still matches, because it measures what the stub saw. **PCR 7 must also be bound**, to "Secure Boot on, with these keys, and our key approved the boot program". systemd v258 dropped PCR 7 from the default and recommends `systemd-pcrlock` for it, an updatable policy kept in a TPM NV index ([NEWS](https://github.com/systemd/systemd/blob/main/NEWS)). pcrlock is still marked **experimental** ([systemd-pcrlock](https://www.freedesktop.org/software/systemd/man/latest/systemd-pcrlock.html)).
  - Proposed: signed PCR 11 plus PCR 7 through pcrlock's updatable NV policy. Before we apply a dbx or db change ourselves, the running system updates that policy.
  - An unexpected PCR 7 change (keys reset in firmware setup, Secure Boot off) makes the TPM refuse. That is the point.
  - Measured (tamper test T10, x86_64, GitHub Actions, test keys; [08](08-base-build.md) section 9): the same disk booted with Secure Boot off gave a different PCR 7 and the same PCR 11 as the boot with Secure Boot on. This is what the reasoning above predicts.
- **Phase binding.**
  - Secrets needed only in early boot are bound to the `enter-initrd` phase, so they cannot be obtained once the system is up.
  - Secrets needed at sign-in are bound to a later phase.
  - A root attacker at run time on the genuine system can use the TPM; that is accepted (section 4.3).
- **The published "filesystem confusion" attacks.** These attacks substitute the root filesystem after a TPM unlock, and they broke default setups ([oddlama, January 2025](https://oddlama.org/blog/bypassing-disk-encryption-with-tpm2-unlock/); CVE-2026-32606 in mkosi's and IncusOS's defaults, [SentinelOne](https://www.sentinelone.com/vulnerability-database/cve-2026-32606/); [systemd-devel](https://lists.freedesktop.org/archives/systemd-devel/2025-March/051259.html)). With a sealed image the root *is* the digest on the command line, so it cannot be substituted. For the machine area, [04](04-state-model.md) section 3.6 already computes the key in the TPM rather than unsealing a stored one, for the same reason.
- **TPM bus.** Every TPM call uses an encrypted session ([kernel TPM security](https://docs.kernel.org/security/tpm/tpm-security.html)), so a passive sniffer on a discrete TPM's bus sees nothing useful. Active attacks are another matter (4.2).

### 3.3 What the TPM adds beyond Secure Boot

1. **Secure Boot is a gate; the TPM is a witness.** Secure Boot stops unsigned code. It does not tell anyone afterwards what ran, and it is silent if it was switched off. The TPM records it, so secrets, and the user, can tell.
2. **It catches firmware-level changes Secure Boot cannot**: keys reset in firmware setup, Secure Boot switched off, a different trusted loader run first.
3. **It makes data depend on integrity.** With PCR 7 and signed PCR 11 bound, "the system was modified" becomes "the data will not open", which is the strongest form of "a system that fails verification does not run".
4. **It allows rollback protection** (section 5), and **attestation** (section 9.2).

### 3.4 Should a user's folder be bound to the TPM as well as the password?

**Today's design (D28)** opens each folder with the password alone, through systemd-homed. **The question (Q25):** require the password *and* this machine's TPM, under our signed policy.

**What binding adds:**

| Threat | Password only | Password and TPM |
| --- | --- | --- |
| Disk stolen; password guessed offline | Possible: each guess costs one key derivation, and the attacker can use any number of GPUs | Impossible offline: each guess needs this machine's TPM under our signed boot, so guesses go through our sign-in screen's rate limit (or the TPM's lockout, depending on mechanism) |
| Password captured (shoulder-surfing, a fake screen), disk copied later | Folder opens anywhere | Folder opens only on this machine, under our genuine OS |
| Evil maid runs our genuine system patched in memory through a vulnerable signed loader, or with Secure Boot off; the user types the password | Folder opens; the patched system reads it | TPM refuses (PCR 7 differs): the folder does not open and the user is warned |
| A modified system is booted somehow (firmware bug) and the user signs in | Folder opens | TPM refuses |

The third row is the decisive one. **Without binding, the integrity guarantee protects the OS but not the user's data from a system that only looks genuine.** Apple ties FileVault keys to the hardware UID and measured software ([Apple](https://support.apple.com/guide/security/sec93292bfa6/web)). Android binds keystore keys to boot state and OS version ([Android](https://source.android.com/docs/security/features/keystore/version-binding)). Both do this for the same reason.

**What it costs:**

| Situation | Consequence | Mitigation |
| --- | --- | --- |
| Moving the disk to another machine | The folder does not open with the password | Each user's **recovery key**, made at account creation; or an export/backup (20) |
| TPM fails, motherboard replaced, TPM cleared, firmware reset to defaults with keys cleared | Same | Recovery key, after which the folder is re-bound to the new TPM |
| Secure Boot switched off, debug key enrolled | Same, by design | Recovery key, or re-enable |
| dbx or db update we did not foresee | Same, until the policy is updated | Signed PCR 11 needs nothing; PCR 7 through an updatable policy that the running system adjusts before known changes |
| homed has no TPM support | Cannot be done with homed as it is: homed supports password, PKCS#11, FIDO2 and a recovery key; the feature request is open since 2023 ([homectl](https://www.freedesktop.org/software/systemd/man/latest/homectl.html), [systemd#30339](https://github.com/systemd/systemd/issues/30339)) | See below |
| Backups | Unaffected: [20](20-backup.md) keys backups by password and recovery key, not by the TPM | — |

**How to build it without forking homed** (to prove, on top of the account service of D114):

- Our sign-in screen does not pass the typed password to homed directly. It passes `K = HMAC(TPM-resident key, password)`. That is the same TPM-resident key, usable only under our signed policy, that already derives the machine area's key ([04](04-state-model.md) section 8.4).
- homed stores K's keyslot as if K were the password. A recovery-key keyslot stays beside it.
- **Effect:** offline guessing needs the TPM under our boot. Password changes go through our service, which computes the new K.
- **Limit:** the TPM does not know whether a guess is right, so its dictionary-attack lockout does not apply; rate limiting is our sign-in screen's.
- **Alternatives:**
  - TPM+PIN objects, whose wrong guesses count toward the TPM's own lockout ([systemd-cryptenroll](https://www.freedesktop.org/software/systemd/man/latest/systemd-cryptenroll.html), `--tpm2-with-pin`), inside our own account service;
  - adding TPM support to homed upstream.

**Decided (D120, 2026-12-11): bind**, with a recovery key per user. The orchestrator first recommended binding; the owner asked what Apple does and leaned to an option for enterprise customers; the orchestrator, given that macOS, Windows and ChromeOS keep recovery keys through an online account and this project has none, agreed to an option off by default; the owner then chose binding: "Ok, in that case I would do it. We will introduce cloud services anyway." Asked to confirm the reading "bind by default, as Apple does, with recovery keys held by our future cloud services", the owner answered: "Yes. Correct read." Open: no cloud service exists yet, so until then the user keeps the recovery key; homed cannot do the binding today (above); Macs have no TPM (Q114). What it is tied to when Secure Boot is off (D106), what it means for sleep (D119) and how recovery keys are kept are now proposed in sections 6.6 and 6.7. The original recommendation follows.

**Recommendation (as written before D120): bind**, with a recovery key per user that setup insists on saving. It is the only design in which a modified system cannot open a user's folder even with the right password, which is the data-side reading of D102. It also turns a weak password into one that cannot be attacked offline. It also makes "restart and resume" (Q49) natural: that is the same TPM under the same policy.

### 3.5 What the user sees when the chain is broken

| Break | Who notices | What the user sees |
| --- | --- | --- |
| Boot loader or UKI altered or unsigned | Firmware | The firmware's own message (wording varies by vendor; we cannot control it), then the next boot entry. If the previous version boots, our system shows: "The newest system version on this disk failed its security check and was not started." |
| OS image structure altered (digest mismatch at mount) | Our initrd | A full-screen message from the initrd: "This device's system files do not match what was shipped. It will not start." Options: start the previous version, or restart into the installer. No shell. After repeated failures, boot counting starts the previous version automatically. bootc's composefs backend has no boot counting today ([bootc-boot-failure-detection](https://www.mankier.com/7/bootc-boot-failure-detection)); ours to wire from systemd's [boot assessment](https://systemd.io/AUTOMATIC_BOOT_ASSESSMENT) |
| One OS file altered after boot (EIO) | The kernel | The program reading it fails. A small monitor that watches the kernel log for verity errors raises a notification: "A system file failed its security check. Restart to repair; if it repeats, reinstall." The kernel messages seen in the tamper tests are `overlayfs: … has the wrong fs-verity digest` and `… has no fs-verity digest` ([08](08-base-build.md) section 9). The kernel also logs `fs-verity … FILE CORRUPTED!` on correct data today (Q109), so a monitor matching that message would raise false alarms until Q109 is resolved |
| Older security version | Our initrd | "This system version is older than one this device has already run, and has known security problems. Starting the newest version." |
| TPM refuses (Secure Boot off, keys changed, other loader, TPM cleared) | Our sign-in screen | The sign-in picture is missing (4.5). A banner: "This device's security check failed. Your folder can be opened only with your recovery key. If you did not change firmware settings, someone may have tampered with this device." Networks and Bluetooth devices are missing until the machine area opens through a user ([04](04-state-model.md) section 3.6) |
| Secure Boot off (allowed, D106) | Our system, and the TPM | A permanent banner: "Secure Boot is off. This device's system is not verified." The banner alone is not proof, because a modified system can omit it. The TPM's refusal is the proof |

---

## 4. What no software design can guarantee

This is not an open question. The owner accepted these limits in D103: physical access used to reconfigure or compromise the firmware, compromise of the running system in memory, and theft of our signing key. Sections 4.2 and 4.5 belong to the same category: hardware attacks on the TPM, and a fake sign-in screen. The section states plainly what is not covered. For each item: how likely it is, what limits the damage, and how the user would find out.

### 4.1 Compromised or reconfigured firmware

- **The problem.** The firmware performs the first checks. If it lies, everything after it can be fooled. Real cases:
  - **PKfail:** hundreds of models shipped a leaked test platform key, so anyone could rewrite their key databases ([Binarly](https://binarly.io/blog/pkfail-untrusted-platform-keys-undermine-secure-boot-on-uefi-ecosystem), [CERT](https://kb.cert.org/vuls/id/455367)).
  - **LogoFAIL:** image-parser bugs ran code from the ESP before Secure Boot, even past Intel Boot Guard ([CERT](https://kb.cert.org/vuls/id/811862)).
  - **BlackLotus:** an old but validly signed boot manager used to bypass Secure Boot ([Microsoft KB5025885](https://support.microsoft.com/help/5025885)).
- **A firmware setup password** stops someone at the keyboard from switching Secure Boot off or changing keys. It does not stop reflashing the chip, firmware bugs, a leaked platform key or disk removal (**general knowledge, unverified** by a single primary source).
- **TPM-bound keys** turn a *reconfigured* firmware, with keys reset or Secure Boot off, into a visible refusal. They do not help against firmware that is *compromised* and lies to the TPM about what it measured.
- **Likelihood.** Low for most users: it needs a firmware exploit for that model. Higher for targeted attacks.
- **Limits.**
  - Our installer replaces the platform key (7.1), which also removes PKfail's leaked key.
  - fwupd keeps firmware updated.
  - We recommend a firmware password in setup.
- **How the user finds out.** Mostly they do not, if the firmware is fully compromised. Remote attestation (9.2) can catch some cases. Reconfiguration is caught by the TPM.

### 4.2 Hardware attacks on the TPM

- **The attacks.**
  - **Discrete TPMs** talk over an exposed bus. Passive sniffing is defeated by encrypted sessions ([kernel](https://docs.kernel.org/security/tpm/tpm-security.html)).
  - **Active attacks** go further. In October 2026, Germany's BSI published attacks that, per the abstract, break BitLocker and "all current Linux implementations, including those that utilize parameter encryption". They recommend a pre-boot PIN ([IACR ePrint 2026/2579](https://eprint.iacr.org/2026/2579); abstract and press coverage only).
  - A separate 2026 paper argues that discrete TPMs are inherently unsuited to measured boot ([arXiv 2608.14736](https://arxiv.org/pdf/2608.14736); search listing only).
  - **Firmware TPMs** on AMD Zen 2/3 were fully extracted by about $200 of voltage-glitching hardware ([faulTPM](https://arxiv.org/abs/2304.14717)).
- **Likelihood.** Low. These need the device in hand, minutes to hours, and equipment.
- **Limits.** This is why a user's folder needs the **password as well as** the TPM. A TPM attack alone yields the TPM's secret, not the folder: the attacker still needs the password. This also makes the case for password-plus-TPM over the TPM-only unlock GNOME OS defaults to ([GNOME OS hardening](https://os.gnome.org/docs/hardening.html)).
- **What it costs us.** What a TPM attack does expose: the machine area (Wi-Fi passwords, Bluetooth keys) and the ability to fake TPM answers, so rollback protection and the sign-in picture would fail. Integrity of the OS on disk does not depend on the TPM at all.
- **How the user finds out.** Usually they do not.

### 4.3 Run-time compromise of the kernel or system

- **The problem.** A kernel or root exploit gives control of memory while the system runs. Integrity on disk does not prevent it.
- **Likelihood.** The most likely item on this list over a machine's life.
- **Limits.**
  - Lockdown and signed modules stop the easy ways to stay in the kernel.
  - Nothing persists in the OS: no writable `/etc`, no unsigned boot files.
  - A restart returns to the verified state.
  - No host terminal (pillar 6) and a small set of host services reduce the openings.
- **What persistence remains.** The attacker can still persist through *data*:
  - shared config;
  - users' `config` (and `apps` and `user`);
  - code in a user's own Flatpak installation and container images, which live in their folder (D34).

  Flatpak checks signatures when it installs, not on each launch (**from memory, unverified**). Closing that would mean verifying apps on read too, which is Q58's fs-verity idea. It is out of D102's scope, and the owner should know this boundary.
- **How the user finds out.** Mostly they do not, unless the attacker is noisy. A restart removes in-memory-only compromise.

### 4.4 Our own signing key is stolen

- **The problem.** The thief can sign a UKI that every enrolled machine accepts.
- **Likelihood.** Low with hardware-held keys and a separate, approved signing step. Higher with a key held as a CI secret, which D121 chose as the start: it is exposed to any compromise of the workflow, a dependency or the runner. Section 6.4 sets out how far a protected GitHub environment narrows that, and what it does not cover compared with a cloud HSM.
- **Limits.**
  - Keys separated by purpose.
  - Revocation through our KEK (dbx entries, or a new db key) and through the security version (section 5).
  - Transparency: every signature we make is logged in public, so a signature not in the log is evidence of theft. Ubuntu and Fedora do not do this for Secure Boot; it is our own proposal.
- **How the user finds out.** Only through our announcement, or attestation against published measurements.

### 4.5 A fake sign-in screen capturing the password

- **The problem.** Anyone who can run code on the machine can draw a screen that looks like ours:
  - another OS booted from USB, which the firmware trusts if Microsoft's keys remain;
  - an app at run time imitating the lock screen.
- **Likelihood.** Moderate for targeted attacks; trivial to build.
- **Limits.**
  1. **A sign-in picture, sealed to the TPM** (anti-evil-maid).
     - At setup, each user picks a picture or phrase. It is stored encrypted with a key released only to our signed system (PCR 7 and signed PCR 11, phase before sign-in), and shown on the sign-in screen.
     - A fake OS cannot show it.
     - Users must be taught: "no picture, no password". Studies of web "site key" pictures found most users ignore their absence (**from memory, unverified**), so this is a signal, not a proof.
     - Similar tools exist ([tpm2-totp](https://github.com/tpm2-software/tpm2-totp), **unverified** current state).
  2. **A key chord only the compositor handles**, like Windows' Ctrl+Alt+Del. It always brings up the real lock or sign-in screen, so an app cannot fake it ([Microsoft](https://learn.microsoft.com/en-us/previous-versions/windows/it-pro/windows-server-2008-r2-and-2008/jj852250(v=ws.10))). No Linux desktop has one (**unverified**); ours can, because the compositor is ours.
  3. **TPM-bound folders (3.4).** A captured password alone does not open the folder off this machine.
- **What remains.** An attacker who captures the password *and* later has the machine again can sign in on the genuine system.
- **How the user finds out.** The missing picture.

---

## 5. Rollback protection

**Required (D103).** The mechanism below is the proposal; whether to have rollback protection is not open.

**The problem.** Every old release we ever signed stays validly signed. An attacker puts back an old one with a known hole, then exploits the hole. Microsoft's BitLocker was broken this way (bitpixie, CVE-2023-21563: an old signed boot manager, [Neodyme](https://neodyme.io/blog/bitlocker_screwed_without_a_screwdriver/)). Microsoft's response was revocation plus a firmware-stored version number ([KB5025885](https://support.microsoft.com/help/5025885)).

**What exists, and why it is not enough for us:**

| Mechanism | What it does | Fit |
| --- | --- | --- |
| **SBAT** | A generation number per component inside each EFI binary; shim refuses binaries below the level in its `SbatLevel` variable ([SBAT.md](https://github.com/rhboot/shim/blob/main/SBAT.md)) | Enforced by **shim**, not by the firmware. Without a shim in our chain nothing checks it. We still add a `.sbat` line, for a future shim path |
| **dbx** | Revoke by hash or certificate | Needs a KEK to sign updates; storage is small (BootHole alone used about 10 kB of a typical 32 kB, same source); not per-release |
| **Rotating the db or PCR policy key** | Old releases signed with the old key stop booting, or stop getting secrets | Heavy: enrollment again on every machine for db; workable for the PCR key, but systemd has no built-in anti-rollback for signed policies. The counter in the 2022 design was never implemented ([Brave New Trusted Boot World](https://0pointer.net/blog/brave-new-trusted-boot-world.html); none found in NEWS through v263-rc2) |
| **bootc** | None. Rolling back and switching to older images are deliberate, allowed operations ([bootc-composefs](https://bootc.dev/bootc/bootc-composefs.7.html)) | — |
| **ChromeOS and Android** | A version number in TPM NV or tamper-evident storage; the boot refuses anything lower; advanced only after the new version boots successfully ([ChromeOS TPM usage](https://www.chromium.org/developers/design-documents/tpm-usage/), [Android boot flow](https://source.android.com/docs/security/features/verifiedboot/boot-flow)) | The model to copy |

**Proposed mechanism: a security version in the TPM.**

1. **Each release carries a security version (SVN)** in its signed UKI. It rises only when a fix must never be undone: a bug in the boot chain, the kernel or another verified component that an attacker could use. Ordinary releases keep the same SVN, so rolling back one version still works in ordinary cases.
2. **The machine records the highest SVN it has successfully run** in a TPM NV index of the "bits" type. Bits can be set and never cleared, which makes a one-way counter: up to 64 versions per index, and a second index can follow. Writing is allowed only under our signed PCR 11 policy, so another OS cannot raise it and brick the machine.
3. **Our initrd checks first, before mounting anything.** If its own SVN is lower than the recorded one, it refuses to start (screen in 3.5). An older release has the same check with its own lower number, so it refuses itself. **This works only if every release we ever sign has the check**, so it must ship in the first signed release. Earlier test images use the test key.
4. **The record advances only after the new version has booted and been marked good** (boot counting), as Android does. A bad update can still fall back.
5. **A cleared TPM** loses the record. An old release could then boot, but with no secrets: the machine area and TPM-bound folders do not open. The residual risk is an old system showing a fake sign-in screen, the same as any other OS.
6. **Backstops:**
   - for a release whose hole is serious enough, our KEK can put its hash in dbx;
   - if our db key itself is compromised, the key is rotated (section 6.5).

**Cost.** One small initrd unit, one TPM NV index created at first boot, and an SVN field in our release process. Ours to build.

**Revisited with the key design (section 6.8):** the index is written under the TPM key list rather than one key; each release's signed policy also checks the recorded version, so an old release cannot get secrets even where its own check is skipped; and the version does not stop a stolen key, which only dbx does.

---

## 6. Keys, signing, rotation and recovery

**Status: proposed design for Q104, awaiting the owner.** What is decided: D106 (Secure Boot encouraged, not mandatory), D107 (a separate debug key), D120 (user folders bound to the TPM as well as the password, with a recovery key), D121 (the first key is a GitHub secret; machines trust two keys; a cloud-held key later) and D125 (the second key stays offline with the owner, never in GitHub). Everything else in this section is a proposal. Nothing in it is built or tested, and no real key exists. Research date: 2026-12-11. Where a step depends on firmware or TPM behaviour we have not tried on our own machines, it says **untested**. The owner questions it raises are in section 12, questions 12 to 21.

### 6.0 What the owner will be asked to do

| # | Action | When | Time |
| --- | --- | --- | --- |
| 1 | Buy two hardware security tokens of the same model (6.3) | Before the key ceremony | 15 minutes to order, then delivery |
| 2 | Protect the GitHub account: a hardware security key as second factor; check that you are the only admin of the repository | Before the ceremony | 15 minutes |
| 3 | Give agents their own GitHub identity, with no admin rights and not listed as a reviewer (6.4, question 18) | Before the first signed release | 30 minutes |
| 4 | Run the key ceremony script on your Mac, in a terminal where no agent is running. It makes the online key and sends it straight into GitHub, makes the offline keys inside the two tokens, sets up the protected signing environment, and writes the public certificates to a folder (6.3) | Once, before the first signed release | About one hour |
| 5 | Write the token PINs and the key fingerprints on paper. Put token 2 and its paper in a second place, away from token 1 | Right after the ceremony | One trip |
| 6 | Hand the folder of public certificates to the orchestrator to commit | Right after the ceremony | 5 minutes |
| 7 | Approve each signing job, after reading its one-page summary (6.4) | Every release, about weekly | 2 minutes each |
| 8 | Check both tokens: the script signs a test message with each key and checks it | Once a year | 15 minutes |
| 9 | If the online key leaks: the emergency procedure, with one token (6.5) | Only then | Half a day |
| 10 | Move the online key to a cloud key service (D121's later step, 6.5 d) | When you choose | 1 to 2 hours, plus a cloud account |

### 6.1 The keys

**Principle: one key per place it is kept, not one per purpose.** Two keys kept in the same secret and used by the same job leak together, so splitting them protects nothing and adds rotation steps. A key is split off where it is kept differently, or where the machines that trust it can replace it at a different cost.

| Key | Signs | Where its public half lives on a machine | Two-key slot (D121) | Kept where | Lifetime |
| --- | --- | --- | --- | --- | --- |
| **Online release key (A)** | systemd-boot, every UKI, fwupd's EFI helper, the installer; the PCR 11 policy signatures (`.pcrsig`); every kernel module, Nvidia's included; the OS image signature checked before an update is staged (section 8) | Firmware db; `.pcrpkey` in each UKI and the TPM key list (6.5); the module certificate built into our kernel; the update service's signature policy in the image | Yes: the first slot | GitHub environment secret (D121), reachable only by the signing job (6.4). No copy is kept anywhere: if it is lost, it is rotated (6.5) | Until it leaks or is replaced by the cloud-held key. Certificate valid 10 years |
| **Offline keys (B1, B2)** | Nothing in normal times. In an emergency, the transition release (6.5 b) | Firmware db; TPM key list; the update service's signature policy | Yes: the second slot, held as two keys, one per token (question 12) | Generated inside token 1 and token 2, never exportable (D125) | Long-lived. Replaced only if a token fails or is lost. Certificate valid 20 years; most firmware does not check expiry (**from memory, unverified**) |
| **Key-exchange keys (K1, K2)** | db and dbx updates: adding a new release key, revoking a leaked one | Firmware KEK list, beside Microsoft's | Two, one per token, so that losing a token does not lose the power to change db | Same tokens as B1 and B2, in separate slots | As B |
| **Platform key (PK)** | Changes to the KEK list | Firmware PK | No | Per machine, made by our installer, private half discarded (7.1) | The machine's life |
| **Debug key (D)** (D107) | Debug UKIs, their boot loader, modules and PCR policy | Only on a machine whose owner enrolls it (6.9). Never in a product db, kernel or TPM key list | No | GitHub secret in a separate environment, `debug-signing`, without approval | Rotated freely |
| **Test keys** | CI tests | Throwaway VMs | No | Made and destroyed in each CI job, as today ([08](08-base-build.md) section 7.3) | One job |

**Why A does four jobs.** The Secure Boot signature, the PCR policy signature, module signatures and the image signature are all made for every release, by the same job, from the same secret. A leak exposes all four whether they are one key or four. Of the four, only the db key is expensive to replace on machines (a firmware write, 6.5). The other three are replaced by shipping a release: a new `.pcrpkey` and key list, a new certificate in the next kernel, a new image policy. So merging costs nothing now, and when signing moves to a cloud key service each can be split into its own cloud key with its own permissions, at the cost of one release. If the image signature format we pick cannot use an RSA key (not checked), the image key is a second secret in the same environment, kept the same way.

**What merging gives up.** Rotating the PCR policy key or the module key alone, without a db change; nothing needs that before the cloud move. Also the habit of one key per protocol. Each use signs a hash in a different structure (Authenticode, a TPM policy digest, a module signature), so a signature made for one cannot pass as another without a hash collision; that is our reasoning, not a cited result.

**Why not a throwaway module key per build**, as Arch does ([Arch wiki](https://wiki.archlinux.org/title/Signed_kernel_modules)): the Nvidia modules are built in a separate element after the kernel, so they could not be signed for it; and a new key each build puts a different certificate in the kernel every time, which defeats bit-for-bit kernels (D10). Week two's kernel uses exactly such a key, as a test arrangement only, and shows both costs ([08](08-base-build.md) section 8.1).

**Certificate lifetimes.** Ten years for A, as bootc's examples use ([bootc key management](https://bootc.dev/blog/2026-may-05-sealed-images-key-management/)).

**Algorithm.** RSA-2048 for every key the firmware sees. The UEFI specification requires firmware to accept RSA-2048, and larger keys are not reliably accepted (**from memory, unverified**); Microsoft's own UEFI certificates are RSA-2048 (**from memory, unverified**). The tokens generate RSA-2048 on the device (6.3). The tamper suite tries the exact certificates on each first machine's firmware before the ceremony, with throwaway keys of the same shape.

**What "two keys" means on a machine.** db holds A, B1 and B2, plus the Microsoft certificates the installer keeps (7.1). The TPM key list holds A, B1 and B2. The KEK list holds K1, K2 and Microsoft's KEK. That is three release keys, not two, because the offline half is two keys on two tokens (question 12 sets out the two-key alternative).

**What changes from the earlier proposal.** The earlier table had one key per purpose, all in a cloud HSM, and a single KEK on a token. D121 starts with a GitHub secret, so the per-purpose split now waits for the cloud move.

### 6.2 Where the keys live: the options weighed before D121

| Option | How | Risk |
| --- | --- | --- |
| A secret in CI (the start, D121; Universal Blue's way: a `ksign` environment only `main` can use, [akmods](https://github.com/ublue-os/akmods)) | The private key is a file on the runner during signing | Anyone who changes the workflow, a dependency or a cached artifact on that path can copy the key, and a copied key is forever |
| **A cloud HSM reached through GitHub's OIDC** (recommended before D121; the later step under D121) | The key never leaves the HSM. A signing job, in a protected GitHub environment that needs the owner's approval for releases, exchanges a short-lived OIDC token for permission to sign ([GitHub OIDC](https://docs.github.com/en/actions/how-tos/secure-your-work/security-harden-deployments/oidc-in-aws)). Tools that sign through PKCS#11 or OpenSSL providers: `systemd-sbsign` (v257+) for EFI files ([man page](https://man7.org/linux/man-pages/man1/systemd-sbsign.1.html)), the kernel's `sign-file` for modules ([module signing](https://docs.kernel.org/admin-guide/module-signing.html)). Google Cloud KMS has an official PKCS#11 library ([Google](https://docs.cloud.google.com/kms/docs/reference/pkcs11-library)); AWS KMS has a community one ([aws-kms-pkcs11](https://github.com/JackOfMostTrades/aws-kms-pkcs11)) | A compromised, approved signing job can sign one bad thing, but cannot take the key. Every use is logged by the cloud provider. Costs a few dollars a month (**estimate**) |
| A hardware token held by the owner | The owner signs each release on their own machine | Strongest custody; makes the owner a step in every kernel bump, which happens roughly weekly ([07](07-from-source-base.md) section 6) |
| Our own shim, reviewed (Q33) | Needs a verifiable legal entity, RSA-4096, SBAT, lockdown, and typically 2–3 months of review ([shim-review](https://github.com/rhboot/shim-review)) | Not a key-custody option as such; listed because it would change which keys users trust. Later, if at all |

Fedora uses a dedicated signing service (sigul, moving to siguldry, [Fedora](https://docs.fedoraproject.org/bn/security/cryptography/signatures/)). Ubuntu signs Nvidia modules through Launchpad's signing service ([Launchpad](https://bugs.launchpad.net/bugs/1918134)).

### 6.3 Creating the keys: the ceremony

**Rules.** No private key ever appears on a screen, in a file on an ordinary disk, in a shell history, in a log, in the clipboard, or in any agent's context. The owner runs the ceremony personally, in a plain terminal, with no agent session running on the machine. Build agents write the script and test it end to end with throwaway keys and spare tokens; they never run it for real.

**Where it runs: the owner's Mac.** The offline keys are generated inside the tokens, so the Mac only ever sees their public halves and the PINs. The online key must end up on GitHub's servers anyway; it exists for a few seconds in the memory of one process on the Mac and is never written to disk. An offline computer is needed only for the alternative in question 12.

**What the Mac needs.** The GitHub CLI (`gh`), logged in as the owner; OpenSSL (macOS ships LibreSSL; the script checks that it can make the keys and certificates, or uses a pinned OpenSSL); and Yubico's `ykman`. Installing `ykman` on the Mac needs the owner's approval (AGENTS.md). If the owner prefers not to install it, the token steps run from a Linux live USB stick on any PC instead.

**The tokens.** Two YubiKey 5 series keys with firmware 5.7 or later, or an equivalent PIV token. Firmware before 5.7 has the EUCLEAK side channel on ECDSA, which needs the token in hand and expensive equipment ([Yubico YSA-2024-03](https://www.yubico.com/support/security-advisories/ysa-2024-03/)); our keys are RSA, but a 5.7 token costs nothing more. A YubiKey's PIV application can generate a key on the device and issue an attestation certificate proving that the key was generated there; an imported key cannot be attested ([Yubico](https://docs.yubico.com/yesdk/users-manual/application-piv/attestation.html)). Other makes were not checked.

**The script** (to be written by the build agents, for example as `tools/keys/ceremony`):

1. **Checks.** `gh` is logged in as the owner, who is an admin of the repository; no `GH_TOKEN` or similar variable from another tool is set; both tokens are factory-fresh. The script runs non-interactively, so nothing enters a shell history, with `umask 077`, and with tracing off.
2. **The protected environment.** Creates or updates the `release-signing` environment through GitHub's API: the owner as required reviewer, deployments only from `main`, administrators not allowed to bypass (6.4). Prints the settings back for the owner to check on the web page.
3. **The online key A.** In one process: generate an RSA-2048 key in memory; make its self-signed certificate (subject "Rouge release key A1", 10 years; the exact key usage and extended key usage are those the tamper suite showed both the firmware and the kernel accept); send the private key on standard input to `gh secret set RELEASE_KEY --env release-signing`. GitHub's API accepts a secret only after the client has encrypted it with the repository's public key, using libsodium ([GitHub](https://docs.github.com/en/rest/guides/encrypting-secrets-for-the-rest-api)), so it leaves the Mac encrypted. Only the certificate is written out. The process exits. No copy of A is kept: if it is ever lost, it is rotated (6.5).
4. **Each token, in turn.** Reset its PIV application. The owner chooses a PIN and an unblocking code (PUK), typed only at the token tool's own prompt and written on paper by hand. The management key is set at random and stored on the token behind the PIN. Generate on the device, RSA-2048: K1 (or K2) in the signature slot, B1 (or B2) in a spare slot, each with "PIN always" and "touch always", so that every signature needs a finger on the token and nothing can sign silently while it is plugged in. Make each key's self-signed certificate on the token. Export the attestation certificates.
5. **Public output.** A folder with the five certificates (A, B1, B2, K1, K2), the attestations, a fingerprint file (SHA-256 of each certificate and of each public key) and a short manifest. Nothing in it is secret. The orchestrator commits it, for example under `os/keys/`.
6. **Paper.** The script prints one line per key: its name and the first 16 hex digits of its fingerprint. The owner copies these beside the PINs. Anyone can later compare them with the committed certificates.

**Checking afterwards that the right key is in place, without revealing it.**

- **A, in GitHub.** A small workflow in the `release-signing` environment (so it needs the owner's approval) loads the secret, derives its public key, compares its fingerprint with the committed certificate, signs a fixed message and verifies it with the committed certificate. It prints only "match" or "mismatch" and the fingerprint. The signing job runs the same check as its first step every time.
- **The tokens.** The script reads the certificate in each slot, checks each attestation against Yubico's published root, signs a random message with each key (a touch each) and verifies it with the committed certificate. The yearly check (6.0, action 8) runs the same steps.

**Where the offline keys live: the options compared** (D125).

| Option | Exposure when made and used | If lost | Cost and effort |
| --- | --- | --- | --- |
| **Two tokens, each generating its own keys (recommended)** | The private keys never exist outside the tokens. Attested. A stolen token is useless without its PIN, which the token blocks after a few wrong tries (**from memory, unverified** for the exact count) | Losing one token loses its keys; the other token's keys still work (6.5 c) | Two tokens, roughly 50 to 100 dollars each (**from memory**). Machines trust three release keys instead of two |
| One offline key, made on an offline computer and copied onto two tokens, plus an encrypted backup | The key exists once in software, on a computer booted offline from a live USB stick. Not attestable | Recoverable from the backup | Needs an offline computer and a longer ceremony. Keeps exactly two trusted keys, as D121 words it |
| An encrypted file on two USB drives in two places | Every use decrypts the key onto a computer | Recoverable while one drive still reads; flash media left unpowered for years can lose data (**unverified**) | Cheap. The passphrase must be kept too |
| Paper (printed key, or QR codes) | Restoring it puts the key on a computer | Survives decades if kept dry | Only sensible as the last backup of a file-based key |

The recommendation is the first. For one person the larger risk is losing the key, not having it stolen. Two tokens in two buildings cover loss without the key ever existing in software.

### 6.4 The signing job

**Shape of the release workflow.** Every job runs on a GitHub-hosted runner, a fresh virtual machine. Self-hosted runners are not used: GitHub says they "should almost never be used for public repositories" ([GitHub, secure use](https://docs.github.com/en/actions/reference/security/secure-use)).

1. **`build-a` and `build-b`.** Two independent unsigned builds. No secrets. Nothing does this today: since 2026-12-24 `repro.yml` compares piece by piece and a day later (6.11, open).
2. **`agree`.** Compares them and outputs the agreed digests (6.11).
3. **`plan`.** Writes a one-page summary: the commit, the agreed digests, the security version, and the diff of the signing workflow, the signing scripts and the tools image since the last signed release, with any change in those shown first. No secrets. This is what the owner reads before approving.
4. **`sign`**, with `environment: release-signing`:
   - checks out the same commit with `actions/checkout` pinned by full commit SHA, without keeping credentials;
   - downloads the unsigned artifacts and refuses them unless their digests equal the agreed ones;
   - runs every tool from our own tools image, pulled by digest, not from the runner's packages;
   - makes the key available only to the signing step: written to a file in the job's temporary directory, readable by the job's user only, deleted at the end;
   - first checks that the key matches the committed certificate (6.3);
   - signs the modules, computes the composefs digest, builds and signs the UKI and systemd-boot, signs the PCR 11 predictions, and signs the image;
   - uploads the signed artifacts. Its token can only read the repository: no package write, no OIDC token.
5. **`publish`.** No secret. Pushes the signed image, publishes the certificates, digests and expected measurements.
6. **`integrity`.** The tamper suite on the signed image, with the production certificates (public halves) enrolled. A failure blocks publishing.

**What exists of the `sign` step today** ([08](08-base-build.md) sections 7.1 and 7.1.1; test keys only, made and deleted inside each run): `os/tools/seal-image` puts the module certificate into the kernel, signs every module, makes the initramfs again from the signed modules, computes the composefs digest and builds and signs the UKI and systemd-boot. Two builds from scratch, sealed with one set of test keys, gave the same digest, UKI, kernel, initramfs and boot loader (repro run 48952511336, x86_64). Two things week three taught, which the release job keeps: sealing refuses to continue if the digest it signed differs from the digest of the image as bootc imports it (signing modules in parallel moved directory times now and then, until the step put them back), and it stops on any error line from dracut, so a broken initramfs is never signed. Not built: the environment, the approval, real keys, the `plan` summary, the PCR predictions and image signing.

**Rules for the `sign` job.** No third-party actions: only GitHub's own checkout and artifact actions, pinned by full SHA; GitHub can enforce SHA pinning for a repository ([GitHub changelog, 2025-08-15](https://github.blog/changelog/2025-08-15-github-actions-policy-now-supports-blocking-and-sha-pinning-actions/)). No caches: GitHub warns that privileged workflows "share the same cache of the main branch" ([secure use](https://docs.github.com/en/actions/reference/security/secure-use)). Started only by a push to `main` or a manual run on `main`. No workflow in the repository uses `pull_request_target` or `workflow_run` to run code from a pull request.

**The environment's settings**, as GitHub documents them ([deployments and environments](https://docs.github.com/en/actions/reference/workflows-and-actions/deployments-and-environments)):

- **Required reviewer: the owner.** Available on public repositories on every plan. A job "cannot access environment secrets until one of the required reviewers approves it."
- **Deployment branches: `main` only.** Patterns are matched against the run's ref. "Forks with branches that match the protected branch name cannot deploy to the environment." No `refs/pull/*/merge` rule, which would let pull-request runs deploy.
- **Administrators may not bypass.** By default they can; the environment is set to disallow it.
- **Prevent self-review: on**, if agents have their own identity (question 18). Then a run started by an agent's push can be approved only by the owner, and an agent can never approve its own run. The owner never starts a signing run personally.
- **The key is an environment secret**, never a repository or organization secret. GitHub states that "any user with write access to your repository has read access to all secrets configured in your repository" (secure use), since they can write a workflow that prints them. The reviewer and branch rules are what close that for an environment secret.

**What each attacker can and cannot do.**

| Attacker | Can | Cannot |
| --- | --- | --- |
| A pull request from a fork | Run our build workflows with a read-only token. "Secrets are not passed to the runner when a workflow is triggered from a forked repository" ([GitHub](https://docs.github.com/en/actions/how-tos/write-workflows/choose-what-workflows-do/use-secrets)) | Reach the environment: its ref is not `main`. Poison the signing job through a cache: it uses none |
| Someone with write access (a collaborator, or a leaked agent token) | Push branches; open pull requests; push to `main` unless a rule stops it; start runs | Read the key without an approved run on `main`; change the environment's rules (administrators only); approve (not a reviewer) |
| The same, with a malicious change to the signing path on `main` | Get the key, **if the owner approves that run without noticing the change** | Nothing else needed. This is the main residual risk. Limits: a ruleset on `main`; code owners on the signing files; the `plan` summary shows changes to the signing path first; the owner approves only when there are none, or after reading them |
| An agent using the owner's own GitHub token | Approve the signing run itself: a required reviewer's classic token with `repo` scope can call GitHub's "review pending deployments" API ([GitHub](https://docs.github.com/en/rest/actions/workflow-runs#review-pending-deployments-for-a-workflow-run)) | This is why agents need their own identity (question 18) |
| Whoever takes over the owner's GitHub account | Everything: approve, change the environment, read the key through a run | Limit: a hardware second factor (6.0, action 2) |
| A compromised tool inside the `sign` job (our tools image, GitHub's checkout or artifact action, the runner image) | Copy the key | Pinning by digest and SHA narrows this; it does not remove it |
| GitHub itself, if breached | Decrypt stored secrets | Outside our control |

**What this does not protect against, compared with a cloud HSM.**

- **A copied key works forever,** offline, leaving no trace. With an HSM, an attacker can sign only while they hold access, and the cloud provider logs every signature.
- **No record of use** beyond GitHub's run logs, which an attacker with the key does not need.
- **Revocation is slow and incomplete.** With an HSM, access is cut at once. With a copied key, the only remedy is the firmware path in 6.5, which misses machines that do not update.
- **Neither** stops an approved malicious job from signing one bad release. Those signatures stay valid until revoked, in both cases.

### 6.5 Rotation and revocation on installed machines

**Facts the procedures rely on.**

- **Changing db or dbx** is an authenticated write signed by a KEK. Microsoft's dbx updates work this way and reach millions of machines (2.10). An *append* write does not need a newer timestamp than the variable's last one: in EDK II, the reference firmware, the timestamp check is skipped for appends ([EDK II AuthService.c](https://qemu.googlesource.com/edk2/+/refs/heads/UDK2018/SecurityPkg/Library/AuthVariableLib/AuthService.c), read through a search summary). So a payload we sign once can be applied to any machine at any later time. Some firmware has mishandled older timestamps on appends ([edk2-devel](https://mail-archive.com/edk2-devel@lists.01.org/msg45886.html), search summary). **Untested on our machines.**
- **Two signatures on one boot file are not relied on.** Firmware differs: EDK II accepts an image if any one signature is trusted, while U-Boot in 2020 required all of them ([edk2 wiki](https://github.com/lersek/edk2/wiki/SecurityPkg), [U-Boot thread](https://lore.kernel.org/all/3a30c76f-6813-fe85-379b-0b19ae99850f@gmx.de/), search summaries). Each boot file carries one signature.
- **Revoking A in dbx** stops every program signed by A, including the systemd-boot and the fallback UKI already on the ESP. So each machine must have a boot loader and a UKI signed by another trusted key in place, and set as default, before the revocation is applied.
- **PCR 7 measures db and dbx.** Any change to them changes PCR 7. The TPM side must accept the new value before the change is made, as systemd-pcrlock does with its predictions ([systemd-pcrlock](https://www.freedesktop.org/software/systemd/man/latest/systemd-pcrlock.html)).
- **The TPM key list.** Every TPM object our policy protects (the TPM-resident key of [04](04-state-model.md) section 8.4, from which the machine ID, the machine area's key and each user's folder key are derived; the security version index of section 5) uses a `PolicyAuthorizeNV` policy. That policy points at one NV index, the **key list**, which holds the current rule: any one of the trusted PCR policy keys (A, B1, B2) together with the allowed PCR 7 values. Only a system that satisfies the current rule may rewrite it. A rotation therefore rewrites the list and leaves the TPM-resident key, and every value derived from it, unchanged. This is pcrlock's mechanism, which needs a TPM implementing version 1.38 or later of the TPM 2.0 specification ([systemd-pcrlock](https://www.freedesktop.org/software/systemd/man/latest/systemd-pcrlock.html)). systemd-cryptenroll's signed-policy option takes a single public key ([systemd-cryptenroll](https://www.freedesktop.org/software/systemd/man/latest/systemd-cryptenroll.html)), so this is our own code. **Untested**, including whether the TPMs in the Framework 13 and the Alienware desktop support it.
- **The update service** trusts image signatures from A, B1 and B2. Without B in that list, a machine could not accept the transition release after A is revoked.
- **A transition release** is how a machine moves to a new db key: each release states which db keys it needs, and the update service installs the oldest release the machine still lacks before any later one. Transition releases stay downloadable indefinitely. The mechanism for "the oldest release the machine still lacks" is proposed, for any such change, in [08](08-base-build.md) section 10 (task T1489).

**a. Routine rotation (A to a new key C, planned).**

1. The owner, with one token, signs a db append adding C's certificate (K1).
2. Release R1, still signed by A, carries C's certificate, that payload and the new key list (A, C, B1, B2). On each machine, the running system first rewrites the key list, allowing the PCR 7 value that db will have once C is added, then applies the db append. Nothing asks the user anything.
3. Releases after R1 are signed by C.
4. Months later, release R2, signed by C, carries a dbx entry for A, signed by the owner, and a key list without A. The machine applies it only once its boot loader and both UKIs on the ESP are signed by C.

A machine switched off for a year boots its old release, which A still signs. Its update service installs R1 first, then R2, then the current release.

**b. The GitHub-held key A leaks.**

The owner, in about half a day, with one token:

1. Deletes the GitHub secret, and makes a new online key C: in GitHub again once the cause is understood and fixed, or straight in a cloud key service.
2. Signs with K1: a db append adding C, and a dbx append revoking A's certificate.
3. Signs with B1 the **transition release T**: its systemd-boot and UKI, its PCR 11 policy and its image signature. T's security version is above every version A ever signed. Its kernel trusts C's module certificate and its modules are signed with C, so B1 makes only a handful of signatures, each with a touch.
4. Publishes T, carrying the signed db and dbx payloads and a key list of C, B1 and B2.

Each machine, in this order:

1. Downloads T and checks its image signature against B1.
2. Installs T's systemd-boot and UKI on the ESP and makes T the default.
3. Rewrites the TPM key list to C, B1 and B2, allowing the PCR 7 value db and dbx will have after the change. The running system can do this because it satisfies the current list.
4. Applies the db append (C), then the dbx append (A).
5. Restarts into T, removes every A-signed file from the ESP, then updates to the current C-signed release.

If it is interrupted before step 2, nothing has changed. After step 2, T is already in place, so the machine always has something it can start. If the firmware refuses the variable writes, T still starts (B1 is in db) but A is not revoked on that machine; the user is told. **Untested.**

What A's thief can still do, and what does not stop:

- Until a machine has run T, it trusts A completely. A thief who controls its network or our registry can serve it an update signed with A, and it will start. A public log of every signature we make (question 11 of section 12) would make that visible; it would not prevent it.
- The security version does not stop the thief, who can sign any version number. It stops our own older releases. Only the dbx entry stops the thief's.
- Nothing sealed to the TPM stops opening: the key list moves the trust to C, B1 and B2 while the derived keys stay the same. On a TPM that cannot hold the key list, T would instead create new TPM objects: the machine ID changes, the machine area gets a new key slot, and each user's folder key is moved to the new derivation at their next sign-in, while T can still open the old one.
- A machine switched off for a year comes back trusting A, catches up through T, and is exposed to the first point until it does.

**c. An offline key is lost.**

- **One token lost or broken.** The other token still works. The owner buys a new token, generates B3 and K3, and with K2 ships a db append adding B3 and a key list with B3. A lost token whose PIN was not kept with it is useless to a finder. If the PIN may have been found with it, B1 is revoked with a dbx append signed by K2. **K1 can never be removed from installed machines:** the KEK list can only be changed with the PK, whose private half each machine discards at install (7.1). That residual risk is accepted, or the PK choice is revisited (question 20).
- **Both tokens lost.** No more db or dbx changes can reach installed machines, and there is no emergency key. Machines go on trusting A. New offline keys can then reach a machine only through its firmware setup, by hand, on every machine. Until that is done, a leak of A cannot be revoked. This is why the tokens sit in two buildings and are checked every year.

**d. The move to a cloud-held key.** It is the routine rotation of (a), with C created in the cloud key service and used through GitHub's OIDC (6.2). At the same time, the PCR policy, module and image signatures can each move to their own cloud key; each change ships in a release with no firmware write.

**What depends on firmware or TPM behaviour we have not tested:**

- authenticated append writes to db and dbx, signed by our KEK, on each first machine;
- how each firmware handles their timestamps;
- whether any firmware checks certificate expiry;
- whether our PCR 7 predictions match what each firmware measures;
- firmware updates that reset Secure Boot variables;
- `PolicyAuthorizeNV` in each machine's TPM;
- room in dbx for one more certificate entry.

### 6.6 What a user's folder key is bound to

**The mechanism of 3.4, restated.** The sign-in screen gives homed `K = HMAC(TPM-resident key, password)` instead of the password. The TPM computes the HMAC only while the key list's rule (6.5) is satisfied. This section is about what that rule demands of PCR 7 and PCR 4 on a given machine.

**The states a machine can be in:**

- **Verified:** Secure Boot on, with our keys.
- **Not verified:** Secure Boot off. The firmware starts any boot program.
- **Changing:**
  - the user switches Secure Boot off in the firmware;
  - the user switches it on with our enrollment tool. Turning it on in the firmware menu with the factory keys does not start our boot loader at all, so in practice it is turned on only through our tool;
  - the firmware loses its settings, on a reset or a badly behaved firmware update. It usually returns to the factory keys with Secure Boot on (**untested** per vendor). Our boot loader then does not start until the user switches Secure Boot off or re-enrolls from the installer stick.

**The options.**

1. **Strict.** The TPM binding exists only on verified machines. On a machine without Secure Boot, folders open with the password alone (and the recovery key).
2. **Bind to the state found at setup (recommended).**
   - Verified: PCR 7 (Secure Boot on, our PK, KEK, db and dbx, our certificate approved the boot programs) plus the signed PCR 11.
   - Not verified: PCR 7 as measured (Secure Boot off) **plus PCR 4**, which records the exact boot loader and UKI the firmware started, **plus** the signed PCR 11. Before each update, the running system checks the new boot loader's and UKI's signatures against A, B1 and B2, predicts the PCR 4 they will produce, and adds that to the key list, as pcrlock's `lock-uki` does ([systemd-pcrlock](https://www.freedesktop.org/software/systemd/man/latest/systemd-pcrlock.html)). This is measured boot in place of verified boot: anything else can start, but only our boot chain gets the folder key.
3. **PCR 11 only, everywhere.** No dependence on Secure Boot state at all.

**What happens to the user's data in each case.** In no option is data lost while the user has the recovery key or a backup. The options differ in when the recovery key is needed and in what an attacker gets.

| Situation | 1. Strict | 2. State at setup (recommended) | 3. PCR 11 only |
| --- | --- | --- | --- |
| Verified machine: disk stolen | Guessing the password offline is impossible | Same | Same |
| Verified machine: someone runs our genuine system patched in memory, through another signed loader, and the user types the password | Folder stays shut | Same | **Folder opens** (3.4, third row) |
| Not-verified machine: disk stolen | **Password can be guessed offline** | Guessing needs this machine's TPM | Same as 2 |
| Not-verified machine: someone changes the boot loader or UKI, and the user types the password | **Folder opens** | Folder stays shut: PCR 4 differs. The sign-in picture is missing | **Folder opens** if the attacker's loader starts our UKI and patches it |
| User switches Secure Boot off on a verified machine | Recovery key, then the folder becomes password-only | Recovery key, then the folder is re-bound in not-verified mode, with the banner | No prompt |
| User switches Secure Boot on with our tool | Folder gets its TPM binding at the next sign-in | No prompt: the tool allows the new PCR 7 first, and the not-verified rule is removed | No prompt |
| Firmware loses its settings | Recovery key once | Recovery key once | No prompt |
| An update that does not go through our update service (another OS writes the ESP) | No effect on verified machines | Recovery key on not-verified machines (PCR 4 not predicted) | No prompt |

**Recommendation: option 2.** On a machine with Secure Boot off, the OS itself is not verified (D106), but nothing other than our boot chain can open a user's folder, and a weak password still cannot be guessed offline. It costs more prompts on not-verified machines, and PCR 4 prediction is fragile: firmware differs in what it records there, and pcrlock, which we would follow, is still marked experimental. **Untested.** If PCR 4 proves unworkable on a first machine, that machine falls back to option 1, and Settings says so.

**What the recovery prompt says.** As in 3.5, and as Ubuntu tells its users: enter the recovery key only if you changed firmware settings yourself, otherwise someone may have tampered with this machine ([Ubuntu](https://ubuntu.com/desktop/docs/en/26.04/explanation/hardware-backed-disk-encryption/)). Typing the recovery key into a system that has been tampered with gives that system the folder. No design prevents that.

**Sleep (D119).** In all three options the TPM is used at boot and at sign-in, never at resume.

- **Default: the folder key stays in memory during sleep**, as [04](04-state-model.md) section 1.4 recommends. Waking never waits on the TPM. The lock screen checks the password with the folder already open. The cost: someone who takes a sleeping laptop and can read its memory (by freezing it or through a device with direct memory access) could get the key. The TPM binding does not change that.
- **Option: lock folders on sleep** (homed's `lock-all`). Waking then needs a full sign-in, which asks the TPM for `K`. That needs the TPM's PCRs to survive sleep. With S3 sleep, Linux saves the TPM's state before sleeping and the firmware restores it on waking ([kernel commit](https://us-west-2b-production.gl-awslz.arm.com/linux-arm/linux-ae/-/commit/74d6b3ceaa17d111220c3f09f50f901bf955d7c8), search summary); firmware bugs on that path have been reported ([kernel bug 219383](https://bugzilla.kernel.org/show_bug.cgi?id=219383)). With s2idle the TPM stays powered (**from memory, unverified**). If the state were lost, the folder would not open after waking without the recovery key, which D119 does not allow. So this stays an option, off by default, offered only on machines where sleep and wake have been tested with it.
- **Hibernation** is refused by the kernel under lockdown today. Patches proposed in 2026 would change that; whether any is merged was not confirmed ([LWN](https://lwn.net/Articles/1103190/), [LKML](https://lkml.iu.edu/2607.1/05091.html), search summaries). If hibernation is added, its image holds every signed-in user's folder key and must itself be encrypted to the TPM; that belongs to Q115.

### 6.7 Recovery keys until a cloud service exists

**What a recovery key is.** One per user. It uses systemd's format: 256 random bits, written as 64 characters in eight groups of eight, in "modhex", letters chosen because they sit at the same place on Western keyboard layouts ([systemd source](https://third-party-mirror.googlesource.com/systemd/+/refs/heads/master/src/shared/recovery-key.h), read through a mirror; [systemd-cryptenroll](https://www.freedesktop.org/software/systemd/man/latest/systemd-cryptenroll.html) adds that it can be scanned as a QR code). homed can create one ([homectl](https://www.freedesktop.org/software/systemd/man/latest/homectl.html)). For comparison: macOS's is 24 letters and digits, BitLocker's is 48 digits (below).

It is never bound to the TPM. It is an ordinary key slot that opens the folder on any machine, and it is also a key slot of the user's backups ([20](20-backup.md) section 3).

**What setup shows and asks.**

1. After the password, a screen shows the key and says what it is for: "This key opens your folder and your backups if this computer cannot: after a repair, on another computer, or if you forget your password. Nobody else, including us, can open them for you."
2. Three ways to keep it: print it; save it to a USB drive as text and a QR code; or write it down.
3. The user types the last group back, to show they have it.
4. It cannot be skipped (question 16).
5. A copy is kept inside the user's own encrypted folder, so that Settings can show it again once the password is entered, as macOS keeps its key in the keychain. Settings can also make a new one; the old one stops working at once, and backups follow at their next run ([20](20-backup.md) section 3.4).

**Where it opens the folder.**

- **On this machine, when the TPM refuses.** The sign-in screen offers it, with the warning in 6.6. Once the folder is open, it is re-bound to the machine's current state, and the user is told what changed.
- **On another machine.** The folder's image is copied across, and our account service takes it over with the recovery key. Whether homed can adopt a folder from another machine is **unverified**. homed's folders are LUKS2 images, and the recovery key is a LUKS key slot (**from memory, unverified**), so any Linux system with cryptsetup could open one.
- **In a backup** ([20](20-backup.md)).

**What it does not do.** It does not open other users' folders. It does not open the machine area directly: the user's own slot file inside the folder does ([04](04-state-model.md) section 3.6). If both the password and the recovery key are lost, the folder and its backups cannot be opened. Setup says so plainly.

**What other systems do** (read 2026-12-11 in their own documentation):

| System | The disk key is bound to | The recovery secret | Where it is kept |
| --- | --- | --- | --- |
| macOS (Apple silicon) | The user's password and the hardware UID; all key handling in the Secure Enclave | "A sequence of 24 random numbers and letters" | The user's keychain, synchronized by iCloud Keychain if the user uses it; optionally escrowed by an organization's device management ([Apple, FileVault](https://support.apple.com/guide/security/volume-encryption-with-filevault-sec4c6dc1b6e/web)) |
| Windows (BitLocker) | The TPM, optionally with a PIN | A 48-digit recovery password | For a personal device with a Microsoft account, storing it in that account is "the default recommended recovery key storage method"; otherwise Entra ID, Active Directory, a file or paper ([Microsoft](https://learn.microsoft.com/en-us/windows/security/operating-system-security/data-protection/bitlocker/recovery-overview)). The page does not say the copy in the account is unreadable by Microsoft |
| ChromeOS | The user's Google account password and the TPM | None described. If the data cannot be decrypted, for example after the TPM is cleared, the system creates a new, empty vault | Local data is described as a subset of the user's cloud data ([Chromium](https://www.chromium.org/chromium-os/chromiumos-design-docs/protecting-cached-user-data/)); reading this as "local data is a cache" is ours |

**What the later cloud escrow needs so that the service cannot read user data.**

1. **The service holds only ciphertext.** The recovery key is encrypted on the machine to a secret only the user has, for example an escrow passcode. The service never holds anything that decrypts it.
2. **Guessing that secret is limited by hardware the operators cannot reprogram.** Apple's iCloud Keychain escrow does this: HSM clusters allow 10 tries and then destroy the record, the rules are enforced in their firmware, and the cards that could change that firmware were destroyed ([Apple](https://support.apple.com/guide/security/escrow-security-for-icloud-keychain-sec3e341e75d/web)). Without such a limit, a short passcode could be guessed by the service itself.
3. **Opt-in per user at setup.** Keeping the key only on paper stays possible, and the escrowed copy can be deleted.
4. **Every retrieval** needs the user's account and a second factor, and is announced on the user's other devices.
5. **A new recovery key replaces the escrowed one**, and the old record is destroyed.
6. **The design and the code are published**, like this spec.

Storing the key where the service can read it, which the Windows documentation does not rule out for Microsoft accounts, does not meet point 1.

### 6.8 Rollback protection in the first signed release

Section 5's mechanism stands: a security version in each signed UKI, the highest version run so far recorded in a TPM "bits" index, our initrd refusing anything lower, and the record advanced only after a good boot. In the light of this section:

1. **The index is written under the key list** (6.5), not under one key, so a rotation does not strand it.
2. **Bind TPM secrets to the version as well.** Each release's signed policy includes a check that the recorded version is not above its own. In TPM terms: `TPM2_PolicyNV`, testing that the bit for the next version is clear. An older release then cannot get the TPM's secrets even if its own initrd check is skipped. That matters with Secure Boot off, where nothing forces our initrd to run. This is our own code; systemd-measure signs only PCR values. **Untested.**
3. **The version does not stop a stolen key.** The thief signs any version number. Only the dbx entry (6.5 b) stops the thief's releases. The version stops our own older releases.
4. **The transition release T** gets a version above every version A has signed.
5. **What must be in the first signed release**, because a release signed without it can never gain it: the initrd check, the bits index, the version term in each release's signed policy, and the key list. The key list could be added later, but only by re-creating every TPM object, which changes the machine ID and every derived key; it should not be left out.
6. **A TPM without `PolicyAuthorizeNV`** (older than version 1.38) falls back to one TPM object per trusted key. **Untested.**

Nothing else in section 5 changes.

### 6.9 Is there still a developer mode?

**Recommendation: no separate developer mode.** Settings and setup show one of four states, each with what it means:

- **Verified:** Secure Boot on, with our keys.
- **Not verified: Secure Boot is off.**
- **Not verified: this machine also accepts debug builds.**
- **Reduced protection: no TPM** (7.3).

A developer who wants debug builds on real hardware enrolls the debug key with our enrollment tool, through the firmware's setup mode. That is the whole of it.

**This changes one consequence recorded with D107.** D107's record says that enrolling the debug key cuts off TPM-bound data, as ChromeOS developer mode wipes it. That is not necessary. A debug build signs its PCR policy with the debug key, which is never in the TPM key list. So a debug build never gets the TPM's secrets on any machine, whatever is in its db. Our tool can therefore allow the new PCR 7 value for product builds before enrolling the debug key, and the user keeps their data. Whether to keep the ChromeOS-style cut-off anyway is question 19.

What a developer mode might still mean is access to the host, such as a shell. That is Q10 and the vision's "no host terminal", outside this spec.

### 6.10 Choices here that bear on Apple Silicon (Q114)

- **The key list, the PCR policies, the version index and the not-verified binding of 6.6 all assume a TPM**, which Macs do not have under Linux today (Q114). Keep them behind one interface in our account service ("release a machine secret only to our signed system; record a version"), so that a Mac back end, the Secure Enclave if it proves usable, can be added without changing folders, backups or recovery keys.
- **Two trusted keys and revocation must also exist in whatever verifies our kernel on a Mac** (the first-stage loader, Q114). If that verifier holds one key with no way to revoke it, rotation will never reach Macs. Ask for a key list from the start of the Mac work.
- **RSA-2048 X.509 release keys** should be usable by any verifier; nothing found against.
- **Recovery keys and the setup flow** do not depend on the platform.
- **Dropping developer mode** costs nothing on Macs, which have their own boot security modes.

### 6.11 Signing and bit-for-bit reproducible builds

Signatures are outside the reproducible payload by definition ([01](01-base-system.md) section 4, item 6). The pipeline keeps them separable:

1. **Build twice, unsigned,** on independent runners. Compare. **Only an agreed digest goes to signing.**
   - *Open, to be settled before the first real signature (T264):* how the release does this. Two whole builds no longer fit a hosted job, so the daily check builds each piece of `main` once more, after `main` has made it ([08](08-base-build.md) section 11). A release could sign only an image whose every piece has a verdict from that check, or build in several jobs itself.
2. **Sign modules.** The signature is appended to each module file, so stripping it gives back the unsigned file. RSA PKCS#1 v1.5 signatures are deterministic for a given key, so signing the same file twice gives the same bytes.
3. **Compute the composefs digest** of the tree with signed modules. Build the UKI. Compute the PCR 11 predictions, sign them (`.pcrsig`), then Authenticode-sign the UKI and systemd-boot.
4. **Assemble the final OCI image** and sign it, as a detached signature beside the image in the registry.
5. **Publish** the unsigned build's digests, the certificates, and a recipe to strip our signatures from the published image.

A third party then rebuilds, strips our signatures from our image, compares bit for bit, and checks each signature with our public certificates.

The signing job is deliberately small: it receives artifacts and digests, not build tooling.

**With a held key (D121), the kernel becomes reproducible.** Its element builds in A's committed certificate instead of a key generated in the build, and module signing moves into the signing job ([08](08-base-build.md) section 8.1). Nvidia's modules, built later, are signed there too.

**Measured in week two** (x86_64, GitHub Actions, test keys; [08](08-base-build.md) section 11):

- **Unsigned images are bit-for-bit identical.** Two pairs of independent cold builds, with freedesktop-sdk's kernel, gave identical product and test images, down to the OCI manifest digest.
- **Our kernel is not**, because its module key is generated in each build. Comparing it with its signatures stripped was not done.
- **Sealed images are not**, and step 3's order does not hold as built. The signed systemd-boot sits inside `/usr` (`systemd-boot<arch>.efi.signed`, where `bootctl` looks for it), so it is part of the tree the composefs digest covers. Signing systemd-boot therefore changes the digest, and with it the UKI's command line. With a new test key in each CI job, four sealings of the same unsigned image gave four different digests. Stripping our signatures and comparing the rest, as described above, then needs one of two changes: the signed boot loader kept outside the digest (on the ESP only), or one held key, so that every sealing signs the same bytes. With one key two sealings should give the same digest; this is inferred, not tested.
- **Consequence for the signing job.** While the signed boot loader is inside `/usr`, the signing job must run the whole sealing step (bootc's `ukify` path), not only sign. That works against "deliberately small". Recommended: keep the signed boot loader on the ESP only, outside the digest.

### 6.12 Not verified in this section

- Every firmware behaviour listed at the end of 6.5, on the Framework 13 and the Alienware desktop.
- `PolicyAuthorizeNV` and the key list on those machines' TPMs; the version check through `TPM2_PolicyNV`.
- PCR 4 prediction on those machines (6.6, option 2).
- TPM state across S3 and s2idle on those machines (6.6, sleep).
- Which key usage and extended key usage the firmware and our kernel both accept for one key.
- Whether firmware accepts keys larger than RSA-2048; whether it checks certificate expiry.
- That `gh secret set` encrypts on the client. GitHub's API requires the client to encrypt; that `gh` does so was not read in its source.
- How many wrong PINs a YubiKey's PIV application allows; token prices.
- Whether the image signature format can use an RSA key.
- Whether homed can adopt a folder from another machine; whether its recovery key is a plain LUKS key slot.
- Whether hibernation under lockdown has been allowed upstream.
- Whether an environment's "prevent self-review" works as described for runs started by a separate agent identity.

---

## 7. Enrollment, Secure Boot policy, no TPM, virtual machines

### 7.1 Getting our key onto a user's machine

**Decided (D428, 2026-12-26):** the first installer asks for this step, leads the person through it, and goes on without it after one more confirmation.

| Route | How | Verdict |
| --- | --- | --- |
| **Firmware setup mode** (GNOME OS's way) (**recommended**) | The user clears the Secure Boot keys in firmware setup (vendor-specific menus). Our installer then writes: a new per-machine PK; KEKs (Microsoft's, so its dbx updates keep working, and ours); db (our certificate plus only the Microsoft certificates this machine needs); the current dbx. Then it turns Secure Boot on. systemd-boot can do the writing itself (`secure-boot-enroll`, keys under `/loader/keys/`), and bootc can place the files at install ([loader.conf](https://www.freedesktop.org/software/systemd/man/latest/loader.conf.html), [bootc key management](https://bootc.dev/blog/2026-may-05-sealed-images-key-management/)) | Strongest result: our key in db, no third party in the chain, PKfail's leaked keys replaced. The hard part is guiding users through vendor menus. systemd warns that leaving Microsoft's certificates out can "soft-brick" machines whose GPU or storage option ROMs need them |
| **MOK through another distribution's Microsoft-signed shim** (Dakota's way, [07](07-from-source-base.md) section 4.1) | `mokutil` queues our key; the user confirms it on the blue MokManager screen at the next boot | Easier on screen. But it depends on Fedora's shim and SBAT decisions, needs Microsoft's third-party CA trusted (2.1), and whether reusing another distribution's shim is acceptable is **unverified** ([shim-review](https://github.com/rhboot/shim-review) asks applicants why they cannot reuse one; it does not forbid it). Fallback only |
| **Our own reviewed shim** | Microsoft signs our shim | No enrollment at all, but it trusts Microsoft's CA, which also boots everyone else's shim. A later project (Q33) |

**Which Microsoft certificates stay in db.** The installer can read the firmware's measurement log to see whether any option ROM was approved by a Microsoft certificate, and keep only what the hardware needs:

- the Option ROM CA 2023 and the third-party CA, where a GPU or storage ROM needs them;
- the Windows CA only if the user wants to dual-boot Windows.

Each certificate kept is a path for other signed code to run before ours. The TPM's PCR 7 binding catches that path (3.2), and the sign-in picture shows it.

**Recommendation:** minimal trust per machine, with dual boot as an explicit choice.

**What trusting Microsoft's keys means for the guarantee:**

- Our OS's verification is unaffected.
- Another OS can boot. It cannot get our secrets, and anything it changes is detected.
- A vulnerable loader signed by Microsoft could run our genuine system patched in memory. The TPM refuses its secrets, so with TPM-bound folders nothing of the user's opens.

So the guarantee holds with Microsoft's keys present **only if** user folders are bound to the TPM. Without that binding, the user could type their password into a patched system.

**Found on hardware (2026-12-14, [25](25-hardware-lab.md) section 5): some firmware accepts a key change only from a person at the machine.** On the lab's Dell desktop (Alienware Aurora ACT1250, firmware 1.12.0), a change to the Secure Boot key lists or mode is accepted only if a code shown on screen is typed at the next start, within a countdown. If it is not, the firmware reverts to its factory settings. So on such machines:

- enrollment through the firmware's key lists cannot be silent, remote or unattended;
- an installer that enrolls keys must tell the user to expect the prompt, and must cope with the revert if the user misses it;
- whether enrollment should go through the firmware's key lists at all on such machines, or through another route such as shim with its own key list, is open (Q130).

### 7.2 Is Secure Boot mandatory?

- **Without Secure Boot, there is no guarantee.** Nothing the OS shows can be trusted, because a modified OS can show anything. What still holds:
  - OS files are still checked on read against the digest in whatever UKI booted, but nothing proves that UKI is ours;
  - TPM-bound secrets refuse, because PCR 7 differs.
- **Decided (D106, 2026-12-11): Secure Boot is strongly encouraged, not mandatory.** The owner: "No, but strongly encouraged." The OS installs and runs with Secure Boot off, and says clearly when it is off, at setup and in Settings. The wording and the places it appears are not designed. With Secure Boot off, the guarantee of D102 does not hold on that machine.
- **What was recommended, and not adopted:**
  - The installer requires Secure Boot with our key, and verifies it by reading PCR 7's log.
  - A separate, explicit **developer mode** installs without it. It is labelled everywhere as "not verified", never binds user folders to the TPM, and never shows the sign-in picture.
  - If a product install later finds Secure Boot off, the TPM refusal and the banner in 3.5 apply.
- **The risk the recommendation named now comes with the decision:** on a machine whose firmware loses its settings, Secure Boot can go off without the user acting, and the guarantee lapses. The notice is the only mitigation decided. It is not proof, since a modified system can omit it (3.5); only a TPM secret sealed to PCR 7 refusing to open is.
- **Still open:** whether a separate developer mode survives at all, now that installing without Secure Boot needs none; debug images are covered by D107 (2.11). Section 6.9 recommends none (question 17).
- **Measured with Secure Boot off** (tamper test T10, x86_64, GitHub Actions, test keys; [08](08-base-build.md) section 9). The same installed disk, booted with stock firmware variables and no keys, boots and runs normally. Nothing stops a modified UKI or boot loader. PCR 7 differs from the Secure Boot boot; PCR 11 is the same. Only a secret sealed to PCR 7 in the TPM would notice, and none exists yet.
- **What this means for Q104.** Today the guarantee rests entirely on Secure Boot staying on: with it off, a modified system would run, and nothing on the machine would refuse it. Secure Boot is not mandatory (D106). D120 binds user folders to the TPM; that is not built. With it, a system booted with Secure Boot off cannot open them if the binding includes the Secure Boot state (3.4). What the binding is tied to on a machine that runs with Secure Boot off all the time is proposed in section 6.6 (question 14): bind to the state found at setup, with PCR 4 standing in for the signature check when Secure Boot is off. Until a secret is bound to the boot state, tamper test T10 records what it sees and judges nothing (`os/tests/integrity.py`).

### 7.3 Machines without a TPM

**What still holds:** Secure Boot plus composefs, so OS integrity on disk does not need a TPM.

**What is lost:**

- rollback protection;
- TPM-bound folders: password only, so offline guessing is possible again;
- the machine area's offline protection ([04](04-state-model.md) section 3.6.3's option 2: its key sits in a file);
- the sign-in picture;
- detection of firmware reconfiguration;
- attestation.

TPM 2.0 has been required by Windows 11, so most PCs sold in recent years have one (**from memory, unverified** as a share of machines).

**Recommendation:** allow, labelled "reduced protection" in setup and in Settings, with exactly the list above.

### 7.4 Virtual machines

- **What the host controls.** The host provides the firmware, its key store, the virtual TPM (swtpm) and the guest's memory. A guest can detect tampering by anyone *except* the host. Confidential computing changes that, and is out of scope.
- **Our test VMs** use OVMF or AAVMF with our certificates enrolled, using `virt-fw-vars` ([bootc key management](https://bootc.dev/blog/2026-may-05-sealed-images-key-management/)), plus swtpm.
- **systemd-boot's `if-safe` enrollment** enrolls automatically only inside a VM ([loader.conf](https://www.freedesktop.org/software/systemd/man/latest/loader.conf.html)), which suits agent VMs and testing.
- **Cloud aarch64.** AWS allows custom Secure Boot keys on Graviton instances ([AWS](https://docs.aws.amazon.com/AWSEC2/latest/UserGuide/create-ami-with-uefi-secure-boot.html)).
- **The guarantee in a VM** is "verified, relative to an honest host".

### 7.5 aarch64 hardware

- **Arm servers and VMs** have UEFI and Secure Boot.
- **Snapdragon X laptops** boot Linux as a developer preview (Qualcomm's X2 preview, September 2026: [Qualcomm](https://www.qualcomm.com/developer/blog/2026/09/announcing-linux-on-snapdragon-x2-series-early-developer-preview)). Some models cannot switch Secure Boot off and lack Microsoft's third-party CA, so Linux loaders do not boot ([heise](https://heise.de/-9781461)). Whether users can enroll their own keys is **unverified**: treat these laptops as unsupported for the guarantee until shown otherwise.
- **Apple Silicon** has no UEFI Secure Boot and no TPM as PCs do, so this design does not apply to it as written. Since D117 (2026-12-11), two Apple Silicon Macs are among the first hardware targets. How the guarantee, and the TPM binding of D120, apply to them is Q114, where a first reading of Asahi Linux's documentation is recorded; nothing is designed.
- **TPM on the owner's Mac.** QEMU 11.1.4 aborts under HVF when the TPM device's physical-presence interface is on. With it off (`ppi=off`), our image boots with a software TPM 2.0 that the kernel detects ([08](08-base-build.md) section 6.2). aarch64 TPM tests can run there.

---

## 8. Update integrity

A downloaded update is to be checked four times before it can affect the machine. Each check is independent of the others.

1. **Transport and content addressing. Built.** bootc pulls by digest. Each layer's digest is checked against the manifest, and composefs stores objects by their own hash.
2. **Our image signature, before anything is staged. Built for the TEST/dev image, with test keys of its own (T1546, D429); no product image asks for one yet (T246).**
   - The image's `containers-policy.json` asks a signature of what it pulls from `ghcr.io/rougeos/rouge-dev`, by one of two keys (`os/files/image-policy`, `rouge/image-policy.bst`). Every pull obeys that file, bootc's included, so `rouge-update` and a typed command are held to it alike. Other registries and repositories are as before. `--enforce-container-sigpolicy` is not used: bootc 1.17.6 refuses it together with `--target-imgref`, which `rouge-update` passes.
   - Each architecture's image is signed, and the index over them: `rouge-update` pulls an architecture's image by digest.
   - The workflow signs after the index is written and before a tag that a computer follows moves, and reads back with the policy inside the images (`base.yml`, jobs `dev sign` and `dev tag`; `os/tools/dev-publish`). The first key signs; its private half is a secret that only runs of `main` may use. The second is the owner's spare.
   - `rouge-update` says a refused image in one sentence and exits 4.
   - Root can change the policy until the next start: the check is against the registry and the network, not against the computer's administrator.
   - A version that no computer may skip (`os/files/update/steps`) has to be a signed one.
3. **Version.** The update service is to refuse an image whose version or SVN is lower than the running one, so that an old, validly signed image is not taken as an update. Built by version number (D194, `os/files/update/rouge-update`); the SVN is not built.
4. **At the next boot, the chain itself.**
   - The new UKI is signed or the firmware refuses it.
   - Its composefs digest must match the imported tree, or the root does not mount.
   - Every file is checked on read.
   - The SVN check applies (not built).

**If a download is damaged or tampered with:**

- A check that fails stages nothing: the running system is unchanged.
- A tampered layer that somehow got staged fails at boot. The previous version stays bootable (`os/files/update/rouge-update`). The computer returns to it by itself after three failed starts ([D416](../decisions/D416-a-version-that-does-not-start-is-left.md)).

**Until product images ask for check 2, an update channel carries TEST images only,** never a product image (Q132). The TEST/dev image asks for it (T1546).

**Freeze attacks.** Someone who controls the network can withhold updates. Releases can carry an expiry date in their signed metadata, so that a machine that sees no newer release for a long time tells the user. That is a later addition (**proposal**).

---

## 9. Verifying the guarantee

### 9.1 Tamper tests on every image

Each test runs in QEMU with:

- OVMF or AAVMF with Secure Boot on;
- **our production certificates enrolled** (public halves only, so the tests check the real artifact);
- swtpm.

On x86_64 the tests use KVM. On aarch64 they run under HVF with a software TPM on the owner's Mac (D104), since an aarch64 boot under TCG on a hosted arm runner did not finish in 35 minutes ([08](08-base-build.md) section 6.2). Each test starts from a freshly installed disk image.

| # | Tamper | Pass criterion |
| --- | --- | --- |
| T1 | Change one byte in a content-store object of a file read at boot (a systemd unit's binary) | The boot does not complete normally; the verity error is logged; no process ever receives the modified byte. The file read directly afterwards returns EIO |
| T2 | Change one byte in a content-store object of a file not read at boot | Boot completes; `cat` of that file returns EIO; a file with the original content is never served |
| T3 | Change one byte, a permission or an owner in the EROFS image | The root does not mount; the initrd shows the failure screen; no shell; with boot counting, the previous version starts after N tries |
| T4 | Change one byte of the UKI (kernel, initrd, command line, `.pcrsig`) | The firmware refuses it; the previous entry boots |
| T5 | Change one byte of systemd-boot | The firmware refuses it |
| T6 | Replace the UKI with one signed by the test or debug key | Refused |
| T7 | Kernel options: edit through the boot menu (`init=/bin/sh`, `systemd.debug_shell`, `rd.break`, `composefs=?…`); add a type #1 entry with the same kernel; add an unsigned add-on; add credentials to the ESP; set SMBIOS and fw_cfg credentials | `/proc/cmdline` equals the signed command line; no shell on any console; none of the injected credentials, add-ons or extensions is seen by the system |
| T8 | Load an unsigned module; one signed with another key; one from `/tmp` as root | Every load is refused (`EKEYREJECTED`); `/sys/kernel/security/lockdown` shows `[integrity]`; unsigned kexec and `/dev/mem` writes are refused |
| T9 | Write as root to every writable path, then reboot | After reboot, nothing has survived outside the users' folders, the machine area and the listed ESP files |
| T10 | Boot with Secure Boot off | PCR 7 differs; the machine area and TPM-bound folders do not open; the banner shows. Pass also requires that no TPM secret was released, checked by the test harness through the swtpm state |
| T11 | Change the keys in the firmware (enroll another db certificate) | Same as T10 |
| T12 | Put back an older signed image with a lower SVN | The initrd refuses before mounting anything; the TPM refuses secrets |
| T13 | Put back an older signed image with the same SVN | It boots (ordinary rollback still works) |
| T14 | Corrupt a layer in the registry copy and update; serve an image signed by another key; serve an older signed image | bootc refuses to stage each; the running system is unchanged |
| T15 | Plant a bootc state file (such as `meta.json`) claiming verity is off | Verification stays on; `findmnt` shows `verity=require` |
| T16 | Drop to the initrd's emergency path (kill the root mount, press keys during boot) | Reboot, never a shell |
| T17 | Substitute the machine area with one built for the same TPM policy | It does not open ([04](04-state-model.md) section 3.6.3) |

T1–T9 and T14–T16 can run before any TPM work. T10–T13 and T17 need the TPM steps. The suite is a release gate: an image that fails any test is not signed for release.

**Status: automated on x86_64** ([08](08-base-build.md) section 9, run by `integrity.yml` in GitHub Actions). The tests use throwaway test keys, not production certificates, since none exist yet. They run on the sealed test image with our kernel, in the D101 layout, under KVM, with Secure Boot on and a software TPM. Each test starts from a fresh copy of the installed disk. A refusal counts only if the untouched disk (B0) boots in the same run. Spec 08 holds the exact changes, its pass criteria (narrower than the ones above where the failure screens, boot counting or the TPM are not built) and the run links.

- **Pass:** T1 to T6; T7 for options given by the boot loader and for a separate unsigned kernel entry; T8 for a stripped module, a module signed with another key, and writes to `/dev/mem`; T9 (spec 08's E1).
- **Recorded, not judged:** T10, because no secret is bound to the boot state yet (7.2).
- **Built as separate tests:** the add-on, credential, SMBIOS and fw_cfg parts of T7 (PA, PC and PE, 2.7).
- **Not built:** the `/tmp` module and kexec parts of T8; T11 to T17.
- **Also run:** an update and a fall-back to the previous version, and a factory reset that recreates the users' subvolume; both pass ([08](08-base-build.md) section 10).
- **Not covered:** aarch64 (D104), physical attacks, and changes to the disk while the system runs.

### 9.2 How a user or a third party can check a running machine

- **The user, locally:**
  - the sign-in picture (4.5);
  - a Settings page showing Secure Boot state, the enrolled certificates, the SVN, `verity=require` and the composefs digest, which can be compared with our published value.

  A local display proves nothing if the system is compromised. The picture is the only local check that a modified system cannot fake.
- **A second device.**
  - systemd v262's `systemd-report --sign` produces a TPM quote: PCR values signed by the TPM's attestation key, which chains to the TPM maker's endorsement certificate ([NEWS](https://github.com/systemd/systemd/blob/main/NEWS)).
  - A verifier, such as a phone app or our web page, checks the quote against **published expected measurements** for every release. Those measurements are computable by anyone from the reproducible build.
  - systemd provides no verifier; Keylime or our own is needed.
  - Later work. Publishing expected PCR 11 values per release starts with the first signed release.
- **Third parties: reproducible rebuild plus our transparency log** (6.11). Anyone can confirm that a published release is what the source produces and that we signed nothing else.

---

## 10. Prior art

| System | What it verifies, and when | Failure | Rollback | Owner's own code | Take or avoid |
| --- | --- | --- | --- | --- | --- |
| **ChromeOS** | A read-only firmware root verifies the read-write firmware and the kernel; the root filesystem is dm-verity, checked on read against a hash in the kernel ([verified boot](https://www.chromium.org/chromium-os/chromiumos-design-docs/verified-boot)) | Recovery mode; powerwash | Version numbers in TPM NV; recovery images bypass them ([TPM usage](https://www.chromium.org/developers/design-documents/tpm-usage/)) | Developer mode wipes user data and shows "OS verification is OFF" on every boot ([developer mode](https://chromium.org/chromium-os/developer-library/guides/device/developer-mode)) | **Take:** the TPM version counter; a mode change cuts off user data; an unavoidable warning |
| **Android AVB 2.0** | Signed vbmeta; dm-verity per partition ([AVB](https://source.android.com/docs/security/features/verifiedboot/avb)) | Red state: dm-verity errors, then the device powers off | Rollback index in tamper-evident storage, advanced only after the new slot is marked good ([boot flow](https://source.android.com/docs/security/features/verifiedboot/boot-flow)) | Unlocking wipes data; a user key gives "yellow", shown at every boot; keystore keys are bound to boot state and OS version ([version binding](https://source.android.com/docs/security/features/keystore/version-binding)) | **Take:** advance after success; bind data keys to boot state |
| **macOS (Apple silicon)** | Signed System Volume: every file and its metadata hashed into a tree whose signed root is checked at boot; every read verified ([SSV](https://support.apple.com/guide/security/secd698747c9/web)) | Boot stops and asks to reinstall | Full Security boots only the latest signed "security epoch" ([boot modes](https://support.apple.com/guide/security/sec7d92dc49f/web)) | Lowering security needs physical presence and owner authentication, and cuts off some data keys | **Take:** verify on every read; loosening is owner-authenticated and costs data access. Closest to our design |
| **Windows** | Secure Boot; measured boot; BitLocker TPM-only by default ([countermeasures](https://learn.microsoft.com/en-us/windows/security/operating-system-security/data-protection/bitlocker/countermeasures)) | Recovery key prompt | Revocation of the 2011 CA plus a firmware-held version number ([KB5025885](https://support.microsoft.com/help/5025885)) | Secure Boot off; BitLocker then asks for recovery | **Avoid:** binding disk keys to "any vendor-signed loader" (bitpixie, [Neodyme](https://neodyme.io/blog/bitlocker_screwed_without_a_screwdriver/)), and TPM-only unlock without a PIN or password |
| **GNOME OS** | UKI; dm-verity `/usr`; TPM-bound encryption; sysupdate ([MR 2220](https://gitlab.gnome.org/GNOME/gnome-build-meta/-/merge_requests/2220)) | — | — | Users enroll GNOME's keys by hand | **Take:** the systemd building blocks. **Avoid:** its lax default, unattended TPM unlock with no PIN ([hardening](https://os.gnome.org/docs/hardening.html)). Still a "Preview" in October 2026 ([Linuxiac](https://linuxiac.com/gnome-os-moves-closer-to-everyday-desktop-use-with-preview-release/)) |
| **ParticleOS** | Signed systemd-boot and UKI, signed dm-verity `/usr`, IPE checking executables ([ParticleOS](https://github.com/systemd/particleos)) | — | — | Users build and sign with their own keys | Reference for systemd's own view |
| **Ubuntu TPM FDE** | snapd predicts the next TPM state, so kernel and dbx updates are transparent ([25.10 progress](https://discourse.ubuntu.com/t/tpm-fde-progress-for-ubuntu-25-10/65146/)) | Recovery key after firmware or Secure Boot changes; "an unexpected prompt might be an attack" ([26.04 docs](https://ubuntu.com/desktop/docs/en/26.04/explanation/hardware-backed-disk-encryption/)) | — | — | **Take:** predict policy changes before applying them; tell the user that an unexpected prompt is suspicious. GA status in 26.04 is inconsistent across Ubuntu's own pages |
| **Fedora** | No TPM enrollment in the installer ([RFE](https://bugzilla.redhat.com/show_bug.cgi?id=1868681)); sealed test images only | — | — | — | Sealed images are the upstream we follow |
| **systemd's design** ([Fitting Everything Together](https://0pointer.net/blog/fitting-everything-together.html), [Brave New Trusted Boot World](https://0pointer.net/blog/brave-new-trusted-boot-world.html)) | Signed UKIs, verity `/usr`, signed PCR policies, phases in PCR 11, encrypted credentials, factory reset | Boot counting | Proposed, not implemented | A debug mode via a separate profile | Our design is this, with composefs in place of a verity partition, plus rollback protection |

---

## 11. What must be built, and in what order

**Provided, to configure and verify on our versions:**

- bootc 1.17.6: sealed UKIs, composefs, transient `/etc`, signature policy;
- systemd: systemd-boot, stub, ukify, measure, cryptenroll, pcrlock, factory reset, `systemd-report`. The systemd version in fdsdk 26.08.6 is not pinned in the element file and is **unverified**; several features above need v258 to v262;
- the kernel: lockdown and module signatures;
- fwupd;
- swtpm and OVMF/AAVMF for tests.

**Ours to build:**

1. Our build switched to a sealed UKI, with the command line in 2.9 and the `setup-root-conf` in 2.6.
2. The key ceremony script and the signing job (6.3, 6.4): the online key as a GitHub environment secret with an approval gate (D121), the two-build agreement, module and EFI signing, and publishing of digests and expected measurements. Later, the move to a cloud-held key through OIDC (6.5 d). Also rotation support (6.5): the TPM key list, transition releases in the update service, and applying signed db and dbx payloads.
3. The kernel with `MODULE_SIG_FORCE` and our real module certificate; Nvidia modules signed in the signing job.
4. The tamper test suite (9.1) as a release gate.
5. systemd-boot updates on the ESP, and boot counting for the composefs backend.
6. Failure screens in the initrd, and the verity-error monitor.
7. The TPM layer: signed PCR 11 plus PCR 7 policy; the machine area ([04](04-state-model.md) 3.6); the SVN counter; the sign-in picture.
8. User folders bound to the TPM (3.4, D120), on top of the account service of D114.
9. Installer enrollment: setup-mode guidance, PK generation, the minimal Microsoft certificates, PCR 7 checks, and the per-user recovery keys.
10. The compositor-only secure key chord ([02](02-desktop-environment.md)).
11. Attestation: published measurements, then a verifier.

The pipeline order is the one in the summary.

---

## 12. Questions only the owner can answer

Already decided, and not asked again here:

- the scope of the guarantee and its accepted limits (D103);
- rollback protection is required (D103). The security version in section 5 is the proposed mechanism, and it must ship in the first signed release, because releases already signed cannot gain it.

The four main questions were 1, 2, 6 and 10. All four were decided on 2026-12-11 (D120, D106, D121, D107); their design work is Q104. The others are smaller choices, each with a recommendation the orchestrator could adopt.

1. **Bind each user's folder to the TPM as well as the password?** (Q25)
   - (a) Password only, as today.
   - (b) **Password and TPM, with a recovery key per user** (recommended).
   - (c) TPM and a short PIN instead of a password.

   (b) is the only option where a modified or patched system cannot open a folder even with the right password, and where a weak password cannot be guessed offline. Cost: moving the disk, a TPM failure or turning Secure Boot off needs the recovery key.

   **Decided (D120): (b).** Recovery keys are to be held through cloud services the project will introduce; until one exists, the user keeps theirs (3.4).
2. **Is Secure Boot mandatory?**
   - (a) **Required for the product, plus an explicit, labelled developer mode without it** (recommended).
   - (b) Required always.
   - (c) Optional with a warning.

   (c) lets the guarantee lapse without anyone noticing.

   **Decided (D106): no, but strongly encouraged**, a form of (c) with a clear notice when Secure Boot is off (7.2).
3. **Machines without TPM 2.0?**
   - (a) Refuse to install.
   - (b) **Allow, labelled "reduced protection", listing what is lost** (recommended).
4. **Which Microsoft keys stay trusted?**
   - (a) All of them, the stock state.
   - (b) **Only what the machine's hardware needs, chosen by the installer; Windows' key only if the user dual-boots** (recommended).
   - (c) None. This bricks machines with Microsoft-signed option ROMs.
5. **Enrollment route** (Q33):
   - (a) **Firmware setup mode as the primary route, MOK through Fedora's shim as a fallback for firmware where setup mode is impractical** (recommended).
   - (b) MOK only.
   - (c) Our own shim later. Not before v1.
6. **Where the signing keys live:**
   - (a) A CI secret.
   - (b) **A cloud HSM through OIDC, with a signing job that needs your approval for each release** (recommended).
   - (c) A hardware token you hold, signing each release yourself.

   Also: which cloud provider, and whether you accept being the approval step for weekly kernel releases. A second approver could be added later.

   **Decided (D121): (a) to start**, a private key held as a GitHub secret, with machines trusting two keys so keys can be rotated, moving to a cloud-held key over time. Cost: a key held as a repository secret can be exposed by a compromise of the hosting account, of a workflow, or of an action the workflow uses, and with it an attacker could sign an OS our machines accept; the second trusted key is what makes recovery possible. **Decided (D125):** the second key's private half is generated and kept offline by the owner, never placed in GitHub. **Now proposed in section 6:** how keys are created (6.3), the protected signing job (6.4), rotation on installed machines (6.5); the choices it leaves are questions 12, 13, 18 and 20 below. No key exists yet; everything built so far uses throwaway test keys.
7. **(Decided by D103: rollback protection is required; see section 5.)**
8. **A sign-in picture sealed to the TPM, and a reserved key chord for the real sign-in screen?** **Recommended: both.**
9. **Lockdown mode:** `integrity` (recommended) or `confidentiality`.
10. **What may a debug build be?** (Q10) **Decided (D107), as recommended:** signed with a separate debug key that product machines never trust; installing it on real hardware means enrolling that key, which cuts off TPM-bound data, as ChromeOS developer mode does. With Secure Boot off (D106), nothing stops a debug build from starting. Section 6.9 finds the cut-off unnecessary, since a debug build can never get the TPM's secrets; question 19.
11. **Public transparency log for every signature we make?** **Recommended: yes**, so that a stolen key's signatures stand out.

**New questions from the design of section 6 (2026-12-11).** Each has a recommendation. Questions 12, 14, 15, 16 and 18 are the owner's; the others are smaller and the orchestrator could adopt the recommendation.

12. **The offline keys (D125): two tokens, or one key copied?**
    - (a) **Two hardware tokens, each generating its own keys inside it, never exportable** (recommended). Machines trust three release keys (A, B1, B2) instead of two.
    - (b) One offline key made on an offline computer and copied onto two tokens, with an encrypted backup. Exactly two trusted keys, as D121 is worded, but the key exists once in software.

    (a) means no copy of the key ever exists outside a token, and losing one token is survivable (6.3, 6.5 c).
13. **One online key for every purpose until the cloud move?** **Recommended: yes.** Key A signs boot files, PCR policies, modules and images. Splitting keys kept in the same secret protects nothing; the cheap ones split off at the cloud move (6.1).
14. **What a user's folder is bound to when Secure Boot is off** (D106 with D120):
    - (a) Strict: no TPM binding without Secure Boot; password only.
    - (b) **Bind to the state found at setup: with Secure Boot off, PCR 4 stands in for the signature check, so only our boot chain opens the folder** (recommended).
    - (c) PCR 11 only, everywhere.

    (b) keeps folders shut to a modified boot chain even with Secure Boot off, and keeps weak passwords safe from offline guessing; it costs more recovery-key prompts on such machines and rests on untested PCR 4 prediction (6.6).
15. **The folder key during sleep** (D119): **recommended: stays in memory by default**, so waking never depends on the TPM; "lock folders on sleep" as an option, offered only where tested (6.6).
16. **The recovery key at setup:** **recommended: it cannot be skipped**; the user prints it, saves it to a USB drive or writes it down, and types its last group back; a copy inside the user's own folder lets Settings show it again. Cloud escrow later, opt-in, meeting the six conditions of 6.7.
17. **Developer mode:** **recommended: none.** Four labelled states instead (6.9).
18. **Answered "not now" (D129): agents keep the owner's GitHub identity, no tokens are bought yet, and the first keys are provisional, to be rotated later; until then the approval in 6.4 is not a control against an agent.** The question as asked: **A separate GitHub identity for agents,** with no admin rights and not a reviewer of the signing environment: **recommended: yes.** With the owner's own token, an agent could approve a signing run through GitHub's API (6.4).
19. **Does enrolling the debug key still cut off the user's data?** D107's record says it does, as ChromeOS does. **Recommended: no:** our tool allows the new Secure Boot state for product builds first, and debug builds never get the TPM's secrets anyway (6.9). This would change a consequence recorded with D107.
20. **The per-machine platform key, private half discarded** (7.1): **recommended: keep it.** Accepted consequences: a lost KEK token can never be removed from installed machines (6.5 c), and Microsoft's future KEK updates, which are signed with each maker's platform key ([Microsoft](https://techcommunity.microsoft.com/blog/windows-itpro-blog/updating-microsoft-secure-boot-keys/4055324), search summary), will not apply on our machines; our installer enrolls Microsoft's current KEK itself.
21. **Transition releases kept downloadable indefinitely** (6.5): **recommended: yes**, so that a machine switched off for years can still catch up through every key change.

---

## 13. Not verified

- Everything listed in section 6.12, for the key, signing, rotation and recovery design.
- Whether bootc 1.17.6 sealed UKIs, transient `/etc` and `verity=require` work together on btrfs on aarch64. On x86_64 they do, with test keys ([08](08-base-build.md) sections 7 and 9).
- Resolved: why the kernel logged fs-verity errors on correct data (Q109, 2.5): a btrfs bug fixed in Linux 7.3.8.
- The systemd version in freedesktop-sdk 26.08.6, and so which of the v258–v263 features above are available without an element of our own.
- Resolved (T218, test PC): `systemd.import_credentials=no` on the signed command line stops the import from the ESP (global and beside the UKI), SMBIOS and fw_cfg on systemd 261.5. Not observed: that systemd-stub packs extension images from the ESP into the initrd (read in its source; PCR 13 did not change in our tests).
- Whether `bootc upgrade` enforces `containers-policy.json` without `--enforce-container-sigpolicy`, and bootc's default policy.
- The CVE numbers for bootc's verity bypass and signature-policy default; both come from third-party listings.
- The BSI TPM attacks: abstract and press coverage only. Their exact preconditions, and whether a password mixed into the key (3.4) defeats them, are unknown.
- Whether users can enroll their own keys on Snapdragon X laptops.
- Whether Fedora or Microsoft accept a non-Fedora OS chaining through Fedora's shim via MOK.
- The full set of kernel log messages on verity failures, for the monitor. Those seen in the tamper tests are in 3.5.
- systemd-boot's handling of the random seed.
- Whether Flatpak verifies apps on launch or only on install.
- The `tpm2-totp` project's current state.
- The usability research on security pictures.
- The share of PCs with TPM 2.0.
- Whether `oddlama.org`'s URL is the post's current address. It was named by secondary sources; the original was not fetched.
- Cost of a cloud HSM (estimate only).

---

## 14. Edits other specs would need (for the orchestrator)

- **[open-questions.md](open-questions.md):**
  - Q104: point to this spec's section 12. Its remaining owner questions are TPM binding, mandatory Secure Boot, key custody and debug builds, plus the smaller choices listed there. Rollback protection is required (D103), with the mechanism in section 5.
  - Q25: link section 3.4 and its recommendation.
  - Q33: link section 7.1; setup mode first, Fedora's shim as fallback.
  - Q10: link section 2.11.
  - D13: Nvidia users need no enrollment beyond the universal one, because the module key is built into our kernel.
  - New open items: Microsoft key policy; sign-in picture and secure key chord. Rollback protection is already required by D103.
- **[04-state-model.md](04-state-model.md):**
  - Section 1.2 item 1 and section 1.3: `/etc` and `/var` transient as in 2.6 here.
  - Section 1.3 "Per-user encryption" and section 8.1: the TPM-bound option and its mechanism (3.4 here).
  - Section 8.4: the TPM-resident key's policy is signed PCR 11 **plus PCR 7**, and it also derives each user's folder secret if binding is accepted.
  - Section 3.6.3, "no TPM": cross-reference section 7.3 here.
  - Section 10: factory reset as defined in 2.11 here.
- **[07-from-source-base.md](07-from-source-base.md):**
  - Section 4.6, "Secure Boot signing": replace "a private key in CI secrets" with the signing model of section 6 here.
  - Section 8, week 2 item 2: MOK through Fedora's shim is the fallback, not the plan.
- **08-base-build.md** (then on `base/week1`, now on `main`):
  - Its "what week two needs" gains the order of work in this summary.
  - The BIOS-boot partition should go (2.8).
  - Type #1 entries are replaced by sealed UKIs.
  - Section 11 item 3 (module signing) is answered by section 6 here.
- **[01-base-system.md](01-base-system.md):** none; it is superseded and kept as a record.
- **[02-desktop-environment.md](02-desktop-environment.md):**
  - The sign-in screen (Q65) shows the TPM-sealed sign-in picture and the failure banners of 3.5.
  - The compositor reserves a secure key chord.
- **[06-build-pipeline.md](06-build-pipeline.md):** its keyless cosign signing is superseded for the from-source image by section 6 here (that spec covers the Fedora reference only).
- **[20-backup.md](20-backup.md):** note that TPM binding does not apply to backups; recovery keys are shared with section 3.4.
- **From section 6 (2026-12-11), if the owner accepts it:**
  - [04-state-model.md](04-state-model.md) section 1.4: the folder key stays in memory during sleep by default; "lock folders on sleep" is an option (6.6). Section 8.4: the TPM-resident key is protected by the key list (6.5), not by one public key. Section 15 item 14: answered by 6.7.
  - [08-base-build.md](08-base-build.md) sections 7.1 and 8.1: the kernel builds in the committed certificate of key A; module signing and sealing move to the signing job; the signed boot loader should leave `/usr` (6.11).
  - [20-backup.md](20-backup.md): the recovery key format and setup flow of 6.7; whether homed can enroll a given recovery key is still open there.
  - [open-questions.md](open-questions.md): Q104's "to design" list now points to section 6; the new questions are section 12, questions 12 to 21.
- **[README.md](README.md):** status of 21 becomes "Scope decided (D102, D103); design proposed, awaiting owner decision (Q104)".
- **[00-vision.md](00-vision.md):** none; the integrity line already states the requirement.
