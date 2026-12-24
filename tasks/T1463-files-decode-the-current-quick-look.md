---
id: T1463
title: Files — Decode the current Quick Look selection on the installed image
status: done
owner: Files Open agent
area: apps
created: 2026-12-24
updated: 2026-12-24T13:15Z
parent: T650
---

## Goal

Earlier checks covered timings and the Preview package. Follow the Files directory reader and Quick Look selection through the installed picture helper with generated images. Measure the request and the completed resource independently of drawing.

## Done when

- [x] Use an isolated test folder with two visibly different images. Verify selected identity, dimensions or content and release or reuse after switching and dismissing. Distinguish actual native operations from host simulation.
- [x] One bounded disposable arm64 TEST guest only if supported. No preview window, user content, persistent thumbnail policy, network or extra permissions. Keep an offline replay and record the first unsupported step if blocked.

## Log

- 2026-12-24T13:10Z started
- 2026-12-24T13:10Z The installed Kit and current source match for the native file reader, image reader and Quick Look picture controller. Files has later cache changes, but the Quick Look acquisition and recheck methods match. I will run the current Files controller on the installed module and compare the selected file descriptor, helper output, registered pixels and cleanup through a switch and dismissal.
- 2026-12-24T13:12Z A local negative control closed all three selected handles and reported unsupported without a helper. It used a Node stand-in for the file opener. The guest will use the installed native reader and helper and will compare every decoded byte stream with the registered pixels.
- 2026-12-24T13:14Z The initial guest wrapper timed out waiting for Node to exit. A second process in the same guest ran the unchanged exercise under the same account, recorded outstanding resources after cleanup, then exited explicitly. A separate null-component control showed React act created 12 message ports in 12 calls.
  - On this warm diagnostic run the JPEG, PNG and JPEG resources arrived in 22.52, 9.41 and 7.99 ms. The three exact file reads closed. All three pixel resources were released. Same-row redraws reused the resource. The private guest stopped after 80.62 seconds including lock and timeout.
- 2026-12-24T13:14Z checked: Use an isolated test folder with two visibly different images. Verify selected identity, dimensions or content and release or reuse after switching and dismissing. Distinguish actual native operations from host simulation.
- 2026-12-24T13:14Z checked: One bounded disposable arm64 TEST guest only if supported. No preview window, user content, persistent thumbnail policy, network or extra permissions. Keep an offline replay and record the first unsupported step if blocked.
- 2026-12-24T13:14Z Offline replay passes with python3 -B build/t1463/check.py. It checks the original timeout separately from the diagnostic read, the three native reopen and release cycles and guest stop. Drawing and automatic host termination remain unverified.
- 2026-12-24T13:15Z done

## Result

I verified the three selected identities and pixel results, three closes and three releases. The first test wrapper timed out during exit. A diagnostic process in the same guest exercised the installed helper with explicit cleanup. This measures resources before drawing, with no visible window.
