---
id: D570
title: The development image may carry a ready-made web engine until ours is built
status: decided
date: 2026-12-30
decided_by: lead-coordinator
supersedes: []
superseded_by: []
refined_by: []
refines:
  - D18
  - D69
specs:
  - specs/07-from-source-base.md
  - specs/os-plan.md
---

# D570: A ready-made web engine on the development image

The TEST and development images may carry the browser Cosmos with a web engine that we did not build: the published files of the Chromium Embedded Framework, pinned by their hash. A product image never carries them. The exception ends when our own build of Chromium is there.

**Status:** decided on 2026-12-30 by the lead coordinator, who has the owner's authority, on the recommendation of the base system's coordinator (task T2731). Not on a published image yet.

## Context

Everything on the image is built from source (D18). The browser is to stand on our own embedding of Chromium (D69), which is not built yet. Until then the framework's web view runs on ready-made files of the Embedded Framework, under a program of ours that is built from source.

On 2026-12-29 the owner asked for an M1 laptop with Rouge as the machine on which Rouge is developed. That needs a browser. On 2026-12-15 the owner had said that Chromium is not built from source on their Mac, that work with web content uses ready-made engine files until then, and that a build of our own needs a plan and a machine for it first.

## The options

1. **A named exception for the TEST and development images** (chosen).
2. **No browser on the image until our own engine is built.** The rule stays whole, and the laptop has no browser until a build machine and that work are there.

## Why

- The laptop is of little use for the work without a browser, and nobody can say yet when our own engine will be there.
- The files change nothing that has to stay: the program around them, the package's form and the way it is updated are the ones that our own build will use. One element knows where the files come from, and only that one is replaced.
- The product images keep the rule, so nobody outside gets such a file with a release.

## Costs and consequences accepted

- We trust that the project publishes what its source says. We have not checked that by building it.
- The engine adds about 165 MB to the download and 388 MB on the disk (measured on x86_64).
- It plays no H.264 or AAC, as far as is known.
- The licences of the Embedded Framework and of Chromium's parts are carried with it.
- `os/files/product-absent` keeps the engine and the browser out of every product image, and a check of the build holds that.
- **A condition of its own:** the engine does not yet shut a web page in by itself. Until it does (T2732), the browser is for test pages, and nobody signs in to an account with it.

## Links

- [D18](D018-from-source-base.md): built from source. [D69](D069-a-chromium-web-view-in-the-framework-and-a-browser-built-on-it.md): the web view and the browser
- [D468](D468-zigs-one-compiled-file.md): the other named exception
- [The web engine's delivery](../os/docs/web-engine-delivery.md)
- Tasks T1662, T2731 and T2732
