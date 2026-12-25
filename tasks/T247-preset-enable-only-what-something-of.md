---
id: T247
title: Preset: enable only what something of ours uses (cloud metadata socket and others)
status: queued
owner: small-faults
area: os
created: 2026-12-19
updated: 2026-12-25T07:15Z
---

## Goal

Remove from the product image what nothing of ours uses and that listens or runs:
- the outside review of T218 found the cloud metadata service's socket (systemd-imdsd) enabled in the product preset;
- nothing of ours uses it.

Read the whole preset for others of the kind

## Done when

- [ ] The preset enables only units that something of ours needs, each with its reason beside it
- [ ] A lint fails the image when a unit outside that list is enabled

## Log

- 2026-12-19T07:52Z assigned: coordinator
- 2026-12-19T09:10Z From T218, to settle here: its item 'the product image announces no SSH service and starts no SSH listener of any kind, checked in CI'.
  - The listener half is tested (PD: the product refuses the development door);
  - whether anything in the product announces an SSH service on the network (the mDNS responder's service files) is not checked by any lint yet
- 2026-12-25T07:15Z assigned: small-faults
