---
id: T733
title: React: a transition or a late Suspense boundary ends the app
status: done
owner: t298-bar-pictures
area: kit
created: 2026-12-23
updated: 2026-12-23T13:01Z
---

## Goal

An app may use React's transitions and Suspense: neither ends the app.

Found on 2026-12-23 while looking into two tests (T731). Our React renderer does not define a function that this version of React calls when a transition or a Suspense boundary's data is committed. The commit throws, in development and in production, and in a trial under Node the process ended.

Nothing in the framework or in our apps uses either today. Both are ordinary React, so the first app that does would crash.

## Done when

- [x] startTransition, useTransition, useDeferredValue, and a Suspense boundary whose data arrives late each work in an app of ours, with a test that fails without the repair
- [x] Every function this version of React's reconciler may call on a renderer is either defined by ours or named in a test as one that cannot be reached, so that the next React version shows a missing one at once
- [x] changes.md says it

## Log

- 2026-12-23T10:45Z started
- 2026-12-23T10:54Z The repair is written, on kit/t731-chance-failures. The reconciler of React 19.3 may call 19 functions that an ordinary app can reach and ours did not define: one at any commit of a transition or of a boundary's data, 14 for `<ViewTransition>`, 4 for a ref on a `<Fragment>`.
  - All 19 are defined. `<ViewTransition>` draws its children and animates nothing; a ref on a `<Fragment>` stays null, said once in the log.
  - test/host-config.test.mjs reads the installed reconciler's own files, development and production, for every name it takes. Each is defined by ours, never called, or listed under the feature we do not support (hydration, persistence, resources, singletons, test selectors), after its calls were read. Without the repair it names the 19.
  - test/transitions.test.mjs holds ten uses in both builds: startTransition, useTransition, useDeferredValue, late data, a boundary that suspends again (with and without a transition), useActionState with useOptimistic, ViewTransition, Activity, a Fragment's ref. Without the repair all 20 fail; with it all pass.
  - Two findings beyond it:
  - When a boundary waits at its first showing, the elements of the abandoned first try are never given back, here or in the backend: 42 nodes each time for a panel of 20 rows. A kept app then never has its collection at rest either.
  - A `<Window>` inside a waiting boundary closes, and opens again with the data. changes.md says to put the boundary inside the window.
- 2026-12-23T11:07Z checked: startTransition, useTransition, useDeferredValue, and a Suspense boundary whose data arrives late each work in an app of ours, with a test that fails without the repair
- 2026-12-23T11:07Z checked: Every function this version of React's reconciler may call on a renderer is either defined by ours or named in a test as one that cannot be reached, so that the next React version shows a missing one at once
- 2026-12-23T11:07Z checked: changes.md says it
- 2026-12-23T11:07Z Pushed with T731 on kit/t731-chance-failures, head f92ac7dc, main merged in. The type check and the React package's whole suite pass (75 of 75). Each new test passed 200 of 200 under load.
- 2026-12-23T12:47Z Waiting on the joint run 1223r, which holds this branch (f3407fec9). Nothing is left to do here before its result.
- 2026-12-23T12:48Z Its verdict is the joint run 1223o: green on arm64, the x86_64 half is running. It lands with T731 when that is read.
- 2026-12-23T13:01Z done

## Result

On main as 012c0c6a5: React's transitions, deferred values and late Suspense data work in our apps, and a test names every function React may call on our renderer, so that the next version shows a missing one at once. Green on arm64, x86_64 and macOS.
