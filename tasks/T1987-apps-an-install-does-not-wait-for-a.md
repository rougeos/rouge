---
id: T1987
title: Apps: an install does not wait for a source that it does not need
status: in-progress
owner: t1138-app-names
area: os
created: 2026-12-27
updated: 2026-12-27T07:17Z
parent: T516
---

## Goal

An app from a source that answers should install at once, also when another source is silent.

Seen in a test on 2026-12-27: the apps' common runtime was not there yet, so the package tool asked every source that was on for it. One of them did not answer, and the installation stood still for four minutes. Nobody would know why.

First it is tried with the apps service itself, which people's installs go through: one source that answers, one that is silent, and the runtime missing.

## Done when

- [ ] Tried through the apps service with one silent source, with the time it takes
- [ ] An install whose app and runtime come from sources that answer does not wait for the silent one
- [ ] Where a source that is needed is silent, the person is told so within the service's own limit
- [ ] A test holds it

## Log

- 2026-12-27T07:17Z assigned: t1138-app-names
- 2026-12-27T07:17Z started
