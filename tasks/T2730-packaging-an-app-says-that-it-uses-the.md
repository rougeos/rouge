---
id: T2730
title: Packaging: an app says that it uses the network
status: in-progress
owner: kit-coordinator
area: kit
created: 2026-12-30
updated: 2026-12-30T05:49Z
parent: T503
---

## Goal

The browser (T503) cannot load a page when it is installed as a package: our packager gives no app the network, and has no way to ask for it.

The owner's ruling on permissions gives apps the network without a question (D190, G5). The package still has to say that it wants it.

So an app declares it in its package file, as it declares that it has a window. It is not among the permissions that a person is asked about. An app that does not declare it stays without a network.

## Done when

- [ ] An app that declares it has the network in its package, and every other package is what it was, byte for byte
- [ ] The guide for app authors says when to declare it, and a value that is not true or false is refused by name
- [ ] A packaged app with it loads a page over HTTP on an image, and one without it cannot

## Log

- 2026-12-30T05:49Z started
