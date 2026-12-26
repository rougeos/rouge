---
id: T247
title: Preset: enable only what something of ours uses (cloud metadata socket and others)
status: done
owner: small-faults
area: os
created: 2026-12-19
updated: 2026-12-25T09:27Z
---

## Goal

Remove from the product image what nothing of ours uses and that listens or runs:
- the outside review of T218 found the cloud metadata service's socket (systemd-imdsd) enabled in the product preset;
- nothing of ours uses it.

Read the whole preset for others of the kind

## Done when

- [x] The preset enables only units that something of ours needs, each with its reason beside it
- [x] A lint fails the image when a unit outside that list is enabled

## Log

- 2026-12-19T07:52Z assigned: coordinator
- 2026-12-19T09:10Z From T218, to settle here: its item 'the product image announces no SSH service and starts no SSH listener of any kind, checked in CI'.
  - The listener half is tested (PD: the product refuses the development door);
  - whether anything in the product announces an SSH service on the network (the mDNS responder's service files) is not checked by any lint yet
- 2026-12-25T07:15Z assigned: small-faults
- 2026-12-25T07:16Z started
- 2026-12-25T07:36Z On base/small-faults: taken out the cloud metadata socket (and its generator masked, so that it stays off on a cloud machine), netavark's DHCP socket (root containers are not offered) and the two systemd-report sockets (nothing uses them). The image announced SSH and SFTP over mDNS through avahi's sample files, with no SSH server in the product: removed. The image lint now checks on every image that each enabled unit is on the preset list and that no service is announced (tried on a dev image with a planted unit: fails). Not yet run on a built image. Units still marked unsure are left for the coordinator.
- 2026-12-25T07:37Z Read by the OS coordinator. What a product feature still has to decide stays on: printing, network discovery, smart cards, Bluetooth file transfer, the look for new firmware.
  - What nothing of ours uses goes off: systemd's helpers for mounting images and handing out user numbers, its storage volumes, its report sockets, the cloud metadata service, the unused reset units, AppArmor's loader and an empty sound filter.
  - Asked in addition: names are no longer answered over LLMNR, and a test of the product image says what it listens on over the network, each with its reason.
- 2026-12-25T07:45Z Coordinator's rulings done on base/small-faults: mountfsd, nsresourced (and its drop-in), storage providers, factory reset and TPM clear, AppArmor and filter-chain are off; static links masked. LLMNR and mDNS of resolved off (tried in a booted container: nothing on 5355, only avahi on 5353). S1 now checks what listens on the network, on the TEST image: the product has no shell to ask. Run 51749500917.
- 2026-12-25T08:13Z The first run is green (51749500917), read by the OS coordinator. It goes to its full run together with the desktop's next version (T1533).
- 2026-12-25T08:15Z checked: A lint fails the image when a unit outside that list is enabled
- 2026-12-25T08:15Z Test run 51749500917 passed on both architectures. 55 and 59 enabled units read, all on our list; S1 finds only the expected listeners.
  - The first item is left for the coordinator: a few units stay until Q157 is decided, or for now (auditd).
- 2026-12-25T08:17Z checked: A lint fails the image when a unit outside that list is enabled
- 2026-12-25T09:27Z checked: The preset enables only units that something of ours needs, each with its reason beside it
- 2026-12-25T09:27Z done

## Result

On main since 2026-12-25. What is enabled has a user or waits for a product decision (Q157), and the lint fails on anything else, in all three images (run 51753638440). The list is in spec 24, section 12.14.
