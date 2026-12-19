---
id: T254
title: Delivery: the public name of the dev image and where its installer disk is downloaded
status: queued
owner: coordinator
area: os
created: 2026-12-19
updated: 2026-12-19T09:39Z
blocked: waiting for the owner's answer
waiting: the owner
---

## Goal

The delivery brick (T214) needs three things that are public and so the owner's. Today our images leave CI only as workflow artifacts that need a GitHub login and expire in 5 to 7 days; the one public package is the lab's (rouge-lab, x86_64, approved 2026-12-14). People building on our image (the desktop, the Mac hardware project, later anyone) need a name to install from and to follow for updates. Proposed: (1) a public package ghcr.io/rougeos/rouge-dev for the TEST/dev image on both architectures, with the name rouge kept for the product image later; (2) that image is the same kind the lab's already is: sealed with the lab's TEST key, root on the consoles, an account dev, a warning in its name and docs, for development only; (3) the installer disk (about 2 GB) published where it can be downloaded without a GitHub login: a rolling GitHub Release on the repository, replaced by each good build of main. All free on a public repository as far as read. Nothing is published under a new name until answered; the parts of the brick that publish nothing are built meanwhile

## Choice

May the TEST/dev image be published for anyone under a new public name, ghcr.io/rougeos/rouge-dev (x86_64 and aarch64; 'rouge' stays reserved for the product), with its installer disk downloadable without a login from a rolling GitHub Release of the repository? It is the same kind of image the lab's public package already is (TEST key, root on the consoles, development only, said so in its name and docs). My lean: yes to both. The docs will tell people to run it with Secure Boot off and never to enrol the TEST key on a machine of theirs; updates stay by hand (bootc upgrade); release names and channels wait for the first real key.

1. Yes to both: the package rouge-dev and the installer disk in a rolling Release
2. The package yes; the installer disk stays behind a GitHub login for now
3. Other names, or let us discuss

Lean: 1

## Done when

- [ ] The owner's answer recorded, and the publishing part of T214 built on it

## Log

- 2026-12-19T09:39Z asked: May the TEST/dev image be published for anyone under a new public name, ghcr.io/rougeos/rouge-dev (x86_64 and aarch64; 'rouge' stays reserved for the product), with its installer disk downloadable without a login from a rolling GitHub Release of the repository? It is the same kind of image the lab's public package already is (TEST key, root on the consoles, development only, said so in its name and docs). My lean: yes to both. The docs will tell people to run it with Secure Boot off and never to enrol the TEST key on a machine of theirs; updates stay by hand (bootc upgrade); release names and channels wait for the first real key. (1: Yes to both: the package rouge-dev and the installer disk in a rolling Release; 2: The package yes; the installer disk stays behind a GitHub login for now; 3: Other names, or let us discuss)
