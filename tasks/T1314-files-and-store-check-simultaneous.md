---
id: T1314
title: Files and Store — Check simultaneous requests on the same app
status: queued
owner: Files actions agent
area: apps
created: 2026-12-24
updated: 2026-12-24T07:33Z
parent: T771
---

## Goal

T1272 used a stand-in for delivery. Now both the Files removal recipient and Store actions can follow jobs. Compare them against one generated service when the same installation is open in both apps.

Exercise an update or removal in Store while a Files confirmation is open, the opposite order and two simultaneous requests. Use only generated inputs and simulated state in the build folder. No real app, network, service, UI or erasure.

## Done when

- [ ] Reproduce the service rules for busy jobs, changed branches and a replacement installation. Count requests and applied changes separately. Report what each app can confirm and how it refreshes its view.
- [ ] Distinguish two deliberate presses from an automatic retry. Include a lost answer and verify that neither app can send an erasure request. Report any disagreement with the service and what remains for the installed check.
