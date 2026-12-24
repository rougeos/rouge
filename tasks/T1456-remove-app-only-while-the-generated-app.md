---
id: T1456
title: Remove App Only while the generated app is still running
status: done
owner: Files removal agent
area: apps
created: 2026-12-24
updated: 2026-12-24T13:02Z
parent: T771
---

## Goal

T1418 checked recovery after reinstall. T1444 read the behavior of a running app in the service source. Check the normal Remove App Only route with a generated app that is still running, on one disposable account. Never request data deletion.

## Done when

- [x] Trace the Files and service reply, installed list, the test app’s own liveness marker and its generated saved data before and after the request. Distinguish a refusal from a completed job and a completed job from an exit. If supported, check that a normal reinstall from the same source can still see the test document after the original process exits.
- [x] Use only an identified app created for this test inside a fresh private TEST guest. No real users or apps, privilege changes, grants, forced exits or unrelated operations. Verify shutdown and retain a replay. Stop at the first unsupported step.

## Log

- 2026-12-24T12:54Z started
- 2026-12-24T12:55Z Reviewed T1418, T1443, T1444 and the landed controller at 4592227d3. Before Remove I will require two matching Files List readings with one account app and the exact installation and open build. The generated app will read its own saved document on request before and after the explicit keep choice.\nT1454 is first for the guest slot. Preparing the headless controller and offline checks in the meantime.
- 2026-12-24T12:58Z T1454 confirmed stopped. The private trial has 218 GiB free and normal memory pressure. All 77 production bundle inputs matched 4592227d3. The driver permits exactly one account Remove request containing the generated ID and its one checked installation. It follows the real receipt without retry.
- 2026-12-24T13:00Z The generated app matched both Files inventories with one open build. The single Remove App Only job progressed from removing to done, with changed true and restart false. Files reported completed 126 ms after dispatch and removed the row.
  - The original app still answered a document read with the saved text intact. Flatpak showed one instance while both installed lists were empty. It exited normally on request. Reinstalling the same build from the same source gave a new installation and reopened the note without another write.
- 2026-12-24T13:00Z checked: Trace the Files and service reply, installed list, the test app’s own liveness marker and its generated saved data before and after the request. Distinguish a refusal from a completed job and a completed job from an exit. If supported, check that a normal reinstall from the same source can still see the test document after the original process exits.
- 2026-12-24T13:00Z Shutdown verified separately and the guest PID was absent. The shared locks were released at 37.9 s. The offline replay and all evidence hashes passed in build/t1456/evidence.
  - The Watch subscription itself ended with kind unknown after the matching done event. The controller stops an idle subscription. The final job and empty reconciled list were both observed. One headless arm64 TEST run only. No data removal, forced exit or post-removal write was attempted.
- 2026-12-24T13:00Z checked: Use only an identified app created for this test inside a fresh private TEST guest. No real users or apps, privilege changes, grants, forced exits or unrelated operations. Verify shutdown and retain a replay. Stop at the first unsupported step.
- 2026-12-24T13:00Z blocked: Ready for Apps review of the isolated running-app trial and offline replay.
- 2026-12-24T13:02Z unblocked
- 2026-12-24T13:02Z done

## Result

Verified the recording and hashes. Files reported completion after the terminal event and an empty installed list. The live process and the reinstalled copy both read the document. The trial exercised only Keep on arm64.
