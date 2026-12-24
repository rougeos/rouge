---
id: T1309
title: Apps: an install does not wait for a source that it has no need of
status: queued
owner: os-coordinator
area: os
created: 2026-12-24
updated: 2026-12-24T07:23Z
parent: T516
---

## Goal

An app is installed from one source, and another source of the account does not answer. Today the install waits for it, when the app needs a runtime that is not on the computer yet: Flatpak asks every source for it.

Measured in a VM (T516): with a name server that does not answer, 60 s before the download starts, and then it works. On a network that blocks the other source, it fails after 300 s.

A person sees nothing for a minute, or an error about a source that the app has nothing to do with.

## Done when

- [ ] With the other source not answering, an install whose runtime is in the app's own source begins to download within a few seconds
- [ ] The other source is asked only when the app's own source does not have the runtime, and then the job says that it waits for it, and for which
- [ ] A test holds both, with a name server that does not answer and with a blocked source
