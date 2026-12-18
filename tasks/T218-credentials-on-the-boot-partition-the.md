---
id: T218
title: Credentials on the boot partition: the product image applies none it has not chosen
status: queued
owner: os coordinator
area: os
created: 2026-12-18
updated: 2026-12-18T23:14Z
---

## Goal

Security foundations; found by the dev image agent (T216) on 2026-12-18 while reading how systemd 261 takes credentials at start. Every image of ours, the product included, applies credentials found on the EFI system partition (loader/credentials/*.cred) when they decrypt with the machine's TPM, and such a credential needs no binding to the measured start-up state (sealing uses an empty PCR policy by default). So anything that once had root and the TPM on a machine (a compromised session once, or another OS started on it) can leave there files to create, extra units, mounts, an automatic console login, sysctl settings or udev rules, applied at every start. That defeats the reset that an immutable image with /etc and /var in memory is meant to give. They are measured into PCR 12, which nothing of ours seals to today. A plain or null-key file is refused when Secure Boot and a TPM are present. Also found: the product image carries systemd's SSH generator (a socket-activated sshd on a local socket, and on vsock in a VM; masked in every image by T216's branch), and the service announcer advertises SSH on the product. Proposed by the agent: (1) in our elements, an allowlist: reset ImportCredential= on the stock units that import credentials and mask the generators that read them, keeping only names the product decides to honour (none today); (2) ask upstream for a way to refuse ESP credentials not bound to a signed PCR policy; (3) include PCR 12 in what the machine area is sealed to, so that a planted credential at least closes it. To do after T216 lands, by the same hands; a change that touches start-up of every image goes to both outside review harnesses before it merges.

## Done when

- [ ] A VM test plants a TPM-sealed credential on the ESP of the product image and shows that nothing applies it
- [ ] The names the product honours are written in a spec (none, or a short list with reasons)
- [ ] The product image announces no SSH service and starts no SSH listener of any kind, checked in CI
- [ ] The PCR 12 question decided and recorded
