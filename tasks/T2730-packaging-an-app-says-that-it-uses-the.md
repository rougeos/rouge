---
id: T2730
title: Packaging: an app says that it uses the network
status: in-progress
owner: kit-coordinator
area: kit
created: 2026-12-30
updated: 2026-12-30T10:08Z
parent: T503
---

## Goal

The browser (T503) cannot load a page when it is installed as a package: our packager gives no app the network, and has no way to ask for it.

The owner's ruling on permissions gives apps the network without a question (D190, G5). The package still has to say that it wants it.

So an app declares it in its package file, as it declares that it has a window. It is not among the permissions that a person is asked about. An app that does not declare it stays without a network.

## Done when

- [x] An app that declares it has the network in its package, and every other package is what it was, byte for byte
- [x] The guide for app authors says when to declare it, and a value that is not true or false is refused by name
- [ ] A packaged app with it loads a page over HTTP on an image, and one without it cannot

## Log

- 2026-12-30T05:49Z started
- 2026-12-30T05:58Z Apps built the real Cosmos package using af54a6fdd1 and the expected OS framework descriptor on both aarch64 and x86_64. With usesNetwork, Context includes shared=network. Removing that field removed exactly that line from the metadata on each processor. The remaining entries request Wayland, sound playback and graphics.
  - OS T2731 will try the HTTP article with and without network access on the image. That check is still open.
- 2026-12-30T06:13Z OS owns the installed HTTP checks in T2731. The current test starts the same package with networking disabled for the second visit and uses an uncached article on the same server. The separate build without usesNetwork has been checked for its metadata only. Apps will record the installed results here when available.
- 2026-12-30T06:13Z Agreed with Apps and OS how the last item is checked, on T2731's image: the installed browser loads a local article, fails to load a second one when started without a network, and loads that same one when started with it again.
- 2026-12-30T06:13Z Kit confirmed that no second installation is needed. The image check also needs one more visit with networking restored. Load the same article that failed offline so an incorrect address or stopped server cannot produce a false pass. OS has the request.
- 2026-12-30T06:24Z Built on kit/t-uses-network (af54a6fdd1): kit.usesNetwork writes shared=network; in the package. Package tests and type check green locally, each new test seen failing without its code. Kit run 52690949520 is running.
- 2026-12-30T06:24Z checked: An app that declares it has the network in its package, and every other package is what it was, byte for byte
- 2026-12-30T06:24Z checked: The guide for app authors says when to declare it, and a value that is not true or false is refused by name
- 2026-12-30T06:24Z Kit run 52690949520 on af54a6fdd1: the package tool's tests passed (132), macOS and every other job passed but unit-first (arm64).
  - Its one red is apps/settings, appPermissions.test.mjs: the list has one more entry, 'reached', than the test expects. It fails the same way on this machine; this change touches nothing under apps/ or what that test imports. It is the base's (T2719), for the Apps coordinator.
  - A trial merge with kit/t2723-stream has two one-line conflicts (DECLARED_FIELDS, shared.json): keep both names. Merged: 134 package tests and the type check green.
  - The image item stays open.
- 2026-12-30T06:26Z Reviewed whole and accepted at af54a6fdd1. Its run is red on one test of Settings that has nothing to do with it and is repaired on Build 79. It goes into Build 80; left is the check on an image (T2731).
- 2026-12-30T10:08Z On main with the 80th build of the desktop (2ccd649152). The full runs were green on both processors.
