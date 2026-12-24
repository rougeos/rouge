---
id: T1309
title: Apps: an install does not wait for a source that it has no need of
status: in-progress
owner: t807-apps-service
area: os
created: 2026-12-24
updated: 2026-12-24T08:51Z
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

## Log

- 2026-12-24T08:05Z The service it changes is on main.
- 2026-12-24T08:05Z assigned: t807-apps-service
- 2026-12-24T08:08Z started
- 2026-12-24T08:08Z Started, on one branch with T1250: base/apps-own-source.
  - An app's runtime that is not here is looked for in the app's own source first; only when it is not there are the others asked.
- 2026-12-24T08:40Z Built on base/apps-own-source, not pushed yet.
  - The first half names the runtime itself when the app's own source has it, for an install and for an update that needs a new one, so no other source is asked.
  - When only another source can have it, the job says so with one new optional field in the interface: waits_for, the source's name, there with preparing at the most.
  - Each repair taken out once makes its unit test fail; 80 unit tests pass.
  - In my VM with a silent name server, and with an address that never answers, an install from our test source is done within seconds.
- 2026-12-24T08:50Z Pushed as base/apps-own-source (348d064dd): the full run 51549260689 is on its way.
  - F14 has 66 checks now, and all of them pass in my VM with a silent name server.
- 2026-12-24T08:50Z Measured in the VM, the app and its runtime from our test source: 1.2 s with a name server that does not answer, 0.7 s with an address that does not answer.
  - On the image's service before this change the first took a minute, and the second did not end within the test's limit.
- 2026-12-24T08:51Z The change is read by the coordinator and right. Two outside readings of it are under way beside its run 51549260689; it lands on both.
