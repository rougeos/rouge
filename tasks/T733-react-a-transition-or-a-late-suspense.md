---
id: T733
title: React: a transition or a late Suspense boundary ends the app
status: in-progress
owner: t298-bar-pictures
area: kit
created: 2026-12-23
updated: 2026-12-23T10:45Z
---

## Goal

An app may use React's transitions and Suspense: neither ends the app.

Found on 2026-12-23 while looking into two tests (T731). Our React renderer does not define a function that this version of React calls when a transition or a Suspense boundary's data is committed. The commit throws, in development and in production, and in a trial under Node the process ended.

Nothing in the framework or in our apps uses either today. Both are ordinary React, so the first app that does would crash.

## Done when

- [ ] startTransition, useTransition, useDeferredValue, and a Suspense boundary whose data arrives late each work in an app of ours, with a test that fails without the repair
- [ ] Every function this version of React's reconciler may call on a renderer is either defined by ours or named in a test as one that cannot be reached, so that the next React version shows a missing one at once
- [ ] changes.md says it

## Log

- 2026-12-23T10:45Z started
