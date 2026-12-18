---
id: T216
title: A dev image: reachable over SSH from the first start, with a user already signed in
status: in-progress
owner: dev image agent
area: os
created: 2026-12-18
updated: 2026-12-18T22:48Z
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
