---
id: T216
title: A dev image: reachable over SSH from the first start, with a user already signed in
status: done
owner: dev image agent
area: os
created: 2026-12-18
updated: 2026-12-19T02:24Z
---

## Goal

A brick of the plan (specs/os-plan.md), part of the delivery mechanism.

The owner, 2026-12-18: 'We'll also need dev variants of our images, with maybe built-in ssh access from baked-in public keys so that we can connect agents right away + a preconfigured user and other things like that.'

Today the nearest thing is the TEST image:
- it logs root in on the consoles, but its SSH server is off by preset and, since /etc and /root are in memory, a key has to be typed in through the lab's KVM or a VM's console after every restart;
- there is no user until someone creates an account and signs it in by hand.

Wanted: an image for development that an agent or a person can reach over SSH the moment it has started, with a user already there and signed in, on a VM and on the lab desktop, without weakening anything a product image does.

## Done when

- [x] A dev image (the TEST image extended, or a variant: decided with reasons) starts with its SSH server on and accepts a key given when the disk or VM is made, with no step after start;
  - how the key gets in is written (systemd credentials, a file on the ESP, or baked at build) and no private key is ever in an image or in the repository
- [x] A preconfigured user exists and is signed in at start, so that work as a user needs no manual step; what that costs in the user's folder encryption is said plainly
- [x] It cannot be mistaken for or offered to a product machine: its name, its signing (TEST keys only), its update tag, and a check in CI that the product image has none of it
- [x] The lab desktop and the Mac VM tool use it: the KVM typing step is gone
- [x] Checked by the coordinator on the lab desktop and merged

## Log

- 2026-12-18T22:48Z started
- 2026-12-18T22:48Z started
- 2026-12-18T23:00Z Read systemd v261.5 (freedesktop-sdk 26.08.6) source for how a key can reach a booted machine.
  - Stock paths: SMBIOS type 11 and QEMU fw_cfg strings land in the trusted credentials (any machine, VM or not; skipped only in containers and confidential VMs);
  - the kernel command line is signed into our UKI (closed);
  - files under the ESP's loader/credentials are measured into PCR 12 and land in /run/credentials/@encrypted, which services and generators only use after decrypting:
  - a plaintext file there is refused (and a plaintext file under a name a stock unit imports, such as ssh.authorized_keys.root, makes that unit's credential setup fail, so systemd-tmpfiles-setup would fail),
  - a null-key one is refused with a TPM and Secure Boot on, a TPM-sealed one with no PCR policy is accepted.
- 2026-12-18T23:00Z Product findings from the source and the product image's file list (run 50328970116, aarch64), to be shown in a VM test:
  - (1) systemd-ssh-generator is in the product image with sshd, so every product machine runs a socket-activated sshd on /run/ssh-unix-local/socket, and in a VM with vsock on vsock port 22;
  - it also takes credentials ssh.listen (extra listen addresses, TCP included) and ssh.ephemeral-authorized_keys-all (keys for every user).
  - (2) ESP credentials sealed to the machine's TPM with an empty PCR policy are accepted by every image:
  - anything that once ran with TPM access on the machine (root once, or another OS booted there) can leave tmpfiles.extra, systemd.extra-unit.*, agetty.autologin and the like on the ESP and have them applied at every boot, past the reset that /etc and /var in memory give.
  - (3) avahi advertises _ssh._tcp on the product.
- 2026-12-18T23:08Z Pushed 951752c7 to base/dev-image (TEST image extended into the dev image; generator masked in every image; tests D1, D2, PD; update test F without typing; lab/ssh.sh and lab/update.sh).
  - Decision written in os/docs/dev-image.md: TEST extended, no variant (no existing test needs sshd off; the account is made only on a machine given a key, so the account and start-up tests are unchanged).
- 2026-12-18T23:09Z Product finding, for the coordinator (not fixed here beyond the SSH generator): every image, the product included, applies credentials found on the ESP (loader/credentials/*.cred) when they decrypt with this machine's TPM, and systemd-creds seals with an empty PCR policy by default.
  - So anything that once ran with TPM access on the machine (root once, or another OS the firmware starts) can leave tmpfiles.extra (any file, so any unit),
  - systemd.extra-unit.* (debug-generator), fstab.extra, agetty.autologin, sysctl.*, udev.rules.* and the like, applied at every boot, past the reset that /etc and /var in memory give.
  - Measured into PCR 12, which nothing seals to today. A plain or null-key file is refused under Secure Boot with a TPM.
  - Test D2 records it on the dev image (same systemd and stub as the product).
  - Proposed fix, as its own task:
  - (1) now, in our elements, an allowlist:
  - drop-ins resetting ImportCredential= on the stock units that import credentials (tmpfiles-setup*, sysusers, firstboot, the gettys, sysctl, journald, networkd, resolved, network-generator, udev and userdb load-credentials, vconsole-setup, fsck, quotacheck, imds)
  - and masking the generators that read them (debug, fstab, getty, import, ssh), keeping only names the product decides to honour (none today; pcrlock's own, later);
  - (2) upstream, a way to refuse ESP credentials not bound to a signed PCR policy;
  - (3) spec 21's sealing to include PCR 12, so a planted credential at least closes the machine area.
- 2026-12-18T23:10Z Coordinator's addition (Mac hardware project wants the aarch64 dev image as a raw disk for QEMU and VZ):
  - the ESP file is now the documented default (travels with the disk, no hypervisor channel), SMBIOS/fw_cfg kept as QEMU conveniences. os/tools/mac-vm (merged main into the branch) now writes the key to the disk's ESP at make (--key FILE.pub for one's own)
  - and no longer types at start (typing kept only as a fallback for an image without the door, said aloud);
  - host key recorded and checked. Steps for a raw disk on a Mac and the no-TPM behaviour written in os/docs/dev-image.md; integrity test D3 added: the same dev disk started with no TPM at all.
  - Committed locally (d2068dfa, 010cfe6b), pushed after run 50407703114 ends.
- 2026-12-18T23:55Z Run 50407703114 (951752c7): image, lint (both architectures), every integrity group green:
  - D1 pass (SSH with the ESP key 14 s after QEMU started, nothing typed; password refused, server offers publickey only; dev made and signed in, systemd-run -M dev@ --user runs as dev in /home/dev; second start with key B through SMBIOS: both keys against the host key recorded at start 1, same host key, dev signed in again).
  - D2 recorded: the TPM-sealed tmpfiles.extra planted on the ESP WAS applied at the next boot (finding confirmed on our boot chain); the null-key one refused (TPM and Secure Boot);
  - the plain vconsole.keymap made systemd-vconsole-setup fail with 243/CREDENTIALS.
  - PD pass: the product with key A on the ESP and through SMBIOS (rouge.dev, ssh.authorized_keys.root, ssh.ephemeral-authorized_keys-all, ssh.listen=22): 18 SSH attempts reset, no automatic login.
  - Failures: accounts O1 (the machine area held a dev/ folder beside shared/ and accounts/: host key now kept only on a machine given a key), update F-hang (2 lines typed at the machine while it hung on the broken image, the fallback doing its job; now counted apart, criterion is no typing at image A),
  - accounts short-3 (setup: 'Busy: the space of the partition is being rearranged', u1 waited 30 s behind u2 and u3: looks like an existing race in the space lock, unrelated; watching the next run).
  - Pushed f40e7abe with these fixes, main merged, D3 and the mac-vm changes.
- 2026-12-19T00:11Z Checked on this Mac, aarch64 under HVF, with the branch's os/tools/mac-vm and run 50407703114's image-aarch64 (scratch folder under build/dev-image): make wrote the key to the ESP (disk in 828 s, most of it sealing), start answered SSH 29.5 s after QEMU started with nothing typed;
  - dev signed in, systemd-run -M dev@ --user runs as dev. The same disk started with no TPM device at all (as VZ with none attached): SSH answered after about 18 s;
  - system 'degraded': rouge-machine-area failed (no TPM), so rouge-accounts and rouge-dev-user did not start (no test account); host key for that start only, said on the console;
  - the machine ID is new at every start.
  - So a no-TPM machine starts and is reachable, but can have no account at all: a property of the image (spec 04 section 3.6), not of the dev door; for the coordinator and the Mac hardware project.
- 2026-12-19T00:36Z Run 50414087971 on f40e7abe (main merged in): green, every job.
  - D1 pass (SSH 13 s after start, nothing typed; host key kept; dev signed in, both starts), D2 recorded (TPM-sealed ESP credential applied), D3 pass (no TPM: SSH after 25 s; machine area failed, no account service, no test account, host key for that start only),
  - PD pass, update test F pass (0 lines typed at image A; 2 typed at the machine hung on the broken image, the fallback), accounts O and short-1..3 pass.
  - Done on the agent's side; for the coordinator: the lab desktop step (see report), the product finding on ESP credentials, the no-TPM finding.
- 2026-12-19T00:37Z Coordinator: read the branch (the key script, its two units, the SSH settings, the preset and workflow changes, the product checks in the lint step).
  - The door is small: one credential name, plain public-key lines only, keys only over SSH, the account made only on a machine given a key;
  - the product gains only the masked SSH generator and checks that it carries none of this.
  - Base run 50414087971 on f40e7abe green in every job (D1, D3, PD pass; D2 records the credential fault, now T218).
  - No outside review for this piece, by the coordinator's judgment: it is in the TEST image only, which already logs root in on its consoles; the product-side fix (T218) goes to both harnesses.
  - Merged to main; the lab desktop and a Mac VM made from main's own run are checked next, from main
- 2026-12-19T02:07Z Lab check started: the lab desktop updated from main's run 50425448809 (image tagged with 335b21cd), power settings and plug checked first
- 2026-12-19T02:24Z Coordinator's check on the lab desktop, from main's run 50425448809 (green in every job, 37.6 min):
  - with the lab's public key on the disk's ESP (lab/ssh.sh install-key), the machine started on the new image with SSH answering and nothing typed, root accepting the one key from the ESP, the account dev made and signed in with its user manager running, system running with no failed unit;
  - after a restart the same again with the same SSH host key (kept in the machine area), start-up 15.7 s.
  - One fault found on the way, in the lab tool and not in the image: lab/update.sh took the changed host key of the new image for a machine that does not answer, typed the key twice through the KVM and then cut the power of a healthy machine, which came back on the previous image;
  - done by hand afterwards (key on the ESP from the old image, one-shot entry, restart, pin removed). That is T235
- 2026-12-19T02:24Z checked: A dev image (the TEST image extended, or a variant: decided with reasons) starts with its SSH server on and accepts a key given when the disk or VM is made, with no step after start;
  - how the key gets in is written (systemd credentials, a file on the ESP, or baked at build) and no private key is ever in an image or in the repository
- 2026-12-19T02:24Z checked: A preconfigured user exists and is signed in at start, so that work as a user needs no manual step; what that costs in the user's folder encryption is said plainly
- 2026-12-19T02:24Z checked: It cannot be mistaken for or offered to a product machine: its name, its signing (TEST keys only), its update tag, and a check in CI that the product image has none of it
- 2026-12-19T02:24Z checked: The lab desktop and the Mac VM tool use it: the KVM typing step is gone
- 2026-12-19T02:24Z checked: Checked by the coordinator on the lab desktop and merged
- 2026-12-19T02:24Z done
