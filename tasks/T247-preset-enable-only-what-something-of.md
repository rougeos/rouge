---
id: T247
title: Preset: enable only what something of ours uses (cloud metadata socket and others)
status: queued
owner: coordinator
area: os
created: 2026-12-19
updated: 2026-12-19T07:52Z
---

## Goal

Remove from the product image what nothing of ours uses and that listens or runs: the outside review of T218 found the cloud metadata service's socket (systemd-imdsd) enabled in the product preset; nothing of ours uses it. Read the whole preset for others of the kind

## Done when

- [ ] The preset enables only units that something of ours needs, each with its reason beside it
- [ ] A lint fails the image when a unit outside that list is enabled

## Log

- 2026-12-19T07:52Z assigned: coordinator
