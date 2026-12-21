---
id: T254
title: Delivery: the public name of the dev image and where its installer disk is downloaded
status: done
owner: coordinator
area: os
created: 2026-12-19
updated: 2026-12-21T09:44Z
---

## Goal

The delivery brick (T214) needs three things that are public and so the owner's.

Today our images leave CI only as workflow artifacts that need a GitHub login and expire in 5 to 7 days; the one public package is the lab's (rouge-lab, x86_64, approved 2026-12-14).

People building on our image (the desktop, the Mac hardware project, later anyone) need a name to install from and to follow for updates. Proposed:

(1) a public package ghcr.io/rougeos/rouge-dev for the TEST/dev image on both architectures, with the name rouge kept for the product image later;

(2) that image is the same kind the lab's already is: sealed with the lab's TEST key, root on the consoles, an account dev, a warning in its name and docs, for development only;

(3) the installer disk (about 2 GB) published where it can be downloaded without a GitHub login: a rolling GitHub Release on the repository, replaced by each good build of main.

All free on a public repository as far as read. Nothing is published under a new name until answered; the parts of the brick that publish nothing are built meanwhile

## Choice

You asked what keeping it private costs. Three things.

(1) Updates need a secret on every machine.
An installed machine pulls its updates from the registry, and GitHub's registry takes only a classic token for a private package.
That token reads every private package the account can reach and cannot be narrowed to one.
It would sit on machines that have root open on the console and a published password. Our rule so far is that no token goes on a test machine.

(2) Money.
Public packages are free.
Private ones count against the plan's storage and transfer (2 GB and 10 GB a month on a Team plan, less on Free), and we push about 2 GB per architecture with a tag per commit.
Not measured what that would come to. Pulls from GitHub Actions stay free.

(3) It would be the odd one out.
The lab's image, the same kind of image, is already public.

What private does not protect: the repository is public and the image holds no secret.
What it does give: no public name to live with, and no stranger running an image with root open and taking it for the product.

There is also a third way, which costs nothing today: publish nothing new yet.
Then x86_64 machines keep following the public lab image, and arm64 machines (the Mac work) have nothing to update from and are reinstalled from a run's files, which need a GitHub login and expire.

Which one?

1. Public, as first proposed: the package rouge-dev for both architectures, and the installer disk in a rolling Release
2. Publish nothing new for now; come back to it when the first Mac needs to update or someone outside our account wants to try it
3. A private package rouge-dev: our CI and the Mac project's CI can read it, each machine that updates carries a token

Lean: 1

## Answer

- 2026-12-21T04:15Z option 1: Public, as first proposed: the package rouge-dev for both architectures, and the installer disk in a rolling Release

## Done when

- [x] The owner's answer recorded, and the publishing part of T214 built on it

## Log

- 2026-12-19T09:39Z asked: May the TEST/dev image be published for anyone under a new public name, ghcr.io/rougeos/rouge-dev (x86_64 and aarch64; 'rouge' stays reserved for the product), with its installer disk downloadable without a login from a rolling GitHub Release of the repository?
  - It is the same kind of image the lab's public package already is (TEST key, root on the consoles, development only, said so in its name and docs). My lean: yes to both.
  - The docs will tell people to run it with Secure Boot off and never to enrol the TEST key on a machine of theirs; updates stay by hand (bootc upgrade);
  - release names and channels wait for the first real key.
  - (1: Yes to both: the package rouge-dev and the installer disk in a rolling Release; 2: The package yes; the installer disk stays behind a GitHub login for now; 3: Other names, or let us discuss)
- 2026-12-21T03:21Z answered: What are the downsides of keeping that private?
- 2026-12-21T03:23Z asked: You asked what keeping it private costs. Three things.
  - (1) Updates need a secret on every machine: an installed machine pulls its updates from the registry, and GitHub's registry takes only a classic token for a private package, which reads every private package the account can reach and cannot be narrowed to one;
  - it would sit on machines that have root open on the console and a published password. Our rule so far is that no token goes on a test machine.
  - (2) Money: public packages are free;
  - private ones count against the plan's storage and transfer (2 GB and 10 GB a month on a Team plan, less on Free), and we push about 2 GB per architecture with a tag per commit.
  - Not measured what that would come to. Pulls from GitHub Actions stay free.
  - (3) It would be the odd one out: the lab's image, the same kind of image, is already public. What private does not protect: the repository is public and the image holds no secret.
  - What it does give: no public name to live with, and no stranger running an image with root open and taking it for the product.
  - There is also a third way, which costs nothing today: publish nothing new yet.
  - Then x86_64 machines keep following the public lab image, and arm64 machines (the Mac work) have nothing to update from and are reinstalled from a run's files, which need a GitHub login and expire.
  - Which one? (1: Public, as first proposed: the package rouge-dev for both architectures, and the installer disk in a rolling Release; 2: Publish nothing new for now; come back to it when the first Mac needs to update or someone outside our account wants to try it; 3: A private package rouge-dev: our CI and the Mac project's CI can read it, each machine that updates carries a token)
- 2026-12-21T04:04Z reworded: You asked what keeping it private costs. Three things.
  - (1) Updates need a secret on every machine. An installed machine pulls its updates from the registry, and GitHub's registry takes only a classic token for a private package.
  - That token reads every private package the account can reach and cannot be narrowed to one. It would sit on machines that have root open on the console and a published password.
  - Our rule so far is that no token goes on a test machine.
  - (2) Money. Public packages are free.
  - Private ones count against the plan's storage and transfer (2 GB and 10 GB a month on a Team plan, less on Free), and we push about 2 GB per architecture with a tag per commit.
  - Not measured what that would come to. Pulls from GitHub Actions stay free.
  - (3) It would be the odd one out. The lab's image, the same kind of image, is already public.
  - What private does not protect: the repository is public and the image holds no secret.
  - What it does give: no public name to live with, and no stranger running an image with root open and taking it for the product.
  - There is also a third way, which costs nothing today: publish nothing new yet.
  - Then x86_64 machines keep following the public lab image, and arm64 machines (the Mac work) have nothing to update from and are reinstalled from a run's files, which need a GitHub login and expire.
  - Which one? (1: Public, as first proposed: the package rouge-dev for both architectures, and the installer disk in a rolling Release; 2: Publish nothing new for now; come back to it when the first Mac needs to update or someone outside our account wants to try it; 3: A private package rouge-dev: our CI and the Mac project's CI can read it, each machine that updates carries a token)
- 2026-12-21T04:15Z answered: option 1 (Public, as first proposed: the package rouge-dev for both architectures, and the installer disk in a rolling Release)
- 2026-12-21T04:16Z checked: The owner's answer recorded, and the publishing part of T214 built on it
- 2026-12-21T04:16Z Coordinator: the owner's choice recorded as D189 (public: the package rouge-dev for both architectures, the installer disk in a rolling Release).
  - The publishing is built under T214, next after the install command's merge; this task is closed when that part is on main
- 2026-12-21T09:44Z done
