---
id: T216
title: A dev image: reachable over SSH from the first start, with a user already signed in
status: in-progress
owner: dev image agent
area: os
created: 2026-12-18
updated: 2026-12-18T23:09Z
---

## Goal

A brick of the plan (specs/os-plan.md), part of the delivery mechanism. The owner, 2026-12-18: 'We'll also need dev variants of our images, with maybe built-in ssh access from baked-in public keys so that we can connect agents right away + a preconfigured user and other things like that.' Today the nearest thing is the TEST image: it logs root in on the consoles, but its SSH server is off by preset and, since /etc and /root are in memory, a key has to be typed in through the lab's KVM or a VM's console after every restart; there is no user until someone creates an account and signs it in by hand. Wanted: an image for development that an agent or a person can reach over SSH the moment it has started, with a user already there and signed in, on a VM and on the lab desktop, without weakening anything a product image does.

## Done when

- [ ] A dev image (the TEST image extended, or a variant: decided with reasons) starts with its SSH server on and accepts a key given when the disk or VM is made, with no step after start; how the key gets in is written (systemd credentials, a file on the ESP, or baked at build) and no private key is ever in an image or in the repository
- [ ] A preconfigured user exists and is signed in at start, so that work as a user needs no manual step; what that costs in the user's folder encryption is said plainly
- [ ] It cannot be mistaken for or offered to a product machine: its name, its signing (TEST keys only), its update tag, and a check in CI that the product image has none of it
- [ ] The lab desktop and the Mac VM tool use it: the KVM typing step is gone
- [ ] Checked by the coordinator on the lab desktop and merged

## Log

- 2026-12-18T22:48Z started
- 2026-12-18T22:48Z started
- 2026-12-18T23:00Z Read systemd v261.5 (freedesktop-sdk 26.08.6) source for how a key can reach a booted machine. Stock paths: SMBIOS type 11 and QEMU fw_cfg strings land in the trusted credentials (any machine, VM or not; skipped only in containers and confidential VMs); the kernel command line is signed into our UKI (closed); files under the ESP's loader/credentials are measured into PCR 12 and land in /run/credentials/@encrypted, which services and generators only use after decrypting: a plaintext file there is refused (and a plaintext file under a name a stock unit imports, such as ssh.authorized_keys.root, makes that unit's credential setup fail, so systemd-tmpfiles-setup would fail), a null-key one is refused with a TPM and Secure Boot on, a TPM-sealed one with no PCR policy is accepted.
- 2026-12-18T23:00Z Product findings from the source and the product image's file list (run 50328970116, aarch64), to be shown in a VM test: (1) systemd-ssh-generator is in the product image with sshd, so every product machine runs a socket-activated sshd on /run/ssh-unix-local/socket, and in a VM with vsock on vsock port 22; it also takes credentials ssh.listen (extra listen addresses, TCP included) and ssh.ephemeral-authorized_keys-all (keys for every user). (2) ESP credentials sealed to the machine's TPM with an empty PCR policy are accepted by every image: anything that once ran with TPM access on the machine (root once, or another OS booted there) can leave tmpfiles.extra, systemd.extra-unit.*, agetty.autologin and the like on the ESP and have them applied at every boot, past the reset that /etc and /var in memory give. (3) avahi advertises _ssh._tcp on the product.
- 2026-12-18T23:08Z Pushed 951752c7 to base/dev-image (TEST image extended into the dev image; generator masked in every image; tests D1, D2, PD; update test F without typing; lab/ssh.sh and lab/update.sh). Decision written in os/docs/dev-image.md: TEST extended, no variant (no existing test needs sshd off; the account is made only on a machine given a key, so the account and start-up tests are unchanged).
- 2026-12-18T23:09Z Product finding, for the coordinator (not fixed here beyond the SSH generator): every image, the product included, applies credentials found on the ESP (loader/credentials/*.cred) when they decrypt with this machine's TPM, and systemd-creds seals with an empty PCR policy by default. So anything that once ran with TPM access on the machine (root once, or another OS the firmware starts) can leave tmpfiles.extra (any file, so any unit), systemd.extra-unit.* (debug-generator), fstab.extra, agetty.autologin, sysctl.*, udev.rules.* and the like, applied at every boot, past the reset that /etc and /var in memory give. Measured into PCR 12, which nothing seals to today. A plain or null-key file is refused under Secure Boot with a TPM. Test D2 records it on the dev image (same systemd and stub as the product). Proposed fix, as its own task: (1) now, in our elements, an allowlist: drop-ins resetting ImportCredential= on the stock units that import credentials (tmpfiles-setup*, sysusers, firstboot, the gettys, sysctl, journald, networkd, resolved, network-generator, udev and userdb load-credentials, vconsole-setup, fsck, quotacheck, imds) and masking the generators that read them (debug, fstab, getty, import, ssh), keeping only names the product decides to honour (none today; pcrlock's own, later); (2) upstream, a way to refuse ESP credentials not bound to a signed PCR policy; (3) spec 21's sealing to include PCR 12, so a planted credential at least closes the machine area.
