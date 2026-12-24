---
id: T1370
title: Files — Recheck Open and caller feedback on the shared launcher build
status: done
owner: Files session agent
area: apps
created: 2026-12-24
updated: 2026-12-24T09:47Z
parent: T1326
---

## Goal

Kit T1315 found that the agent and joint launcher checks had different utility packages. At de37be97c, confirm the actual Files desktop entry, accepted folder, outside-Home refusal and a request combining the two. Check against the earlier T1326 evidence before the next image.

Keep direct bus admission, the answer to a waiting caller, short-lived launchers and the browser response separate. Use generated folders and an isolated host only. No owner desktop, launcher or live bus.

## Done when

- [x] Compare the generated entry and the caller and Files controller cases on the replacement sources. List any behavior the tests of the generic launcher cannot cover for Files.
- [x] Give Kit the result with the source comparison, evidence and remaining installed checks. Keep both hosted targets and the landing with T1354.

## Log

- 2026-12-24T09:43Z started
- 2026-12-24T09:44Z The Fedora launcher checks now request file alongside xdg-utils. This only changes the test container. The image recipe here still pins Files and the native module to 3687a4105. I will generate the session files from both the new sources and that image pin, then rerun the controlled caller and browser checks.
- 2026-12-24T09:45Z The generated Files entry on de37be97c matches 03fd18cfc exactly, with both bus keys and the folder Exec. Its unit and bus service match the image pin too. The current OS key checker accepts the pin and rejects the added X-Rouge-OnBus. T1335 already pairs the checker change with the next pin.
  - All seven Files browser cases and eight controlled caller cases passed. Outside and mixed requests preserved the browser and saved state. The next valid folder opened.
- 2026-12-24T09:46Z checked: Compare the generated entry and the caller and Files controller cases on the replacement sources. List any behavior the tests of the generic launcher cannot cover for Files.
- 2026-12-24T09:46Z Two joint replays matched the original browser and caller summaries. The generic repeated launcher fixture lacks opensWithin. Its separate restricted fixture covers a waiting outside-Home refusal. Neither checks the mixed request against actual Files selection and saved state.
  - Preserve the waiting image check and the direct mixed-folder case. A short-lived gio launch can still leave before identification. xdg-open status alone cannot prove navigation. No Files change indicated. Linux and landing stay with T1354.
- 2026-12-24T09:47Z blocked: Waiting for Apps review and handoff to Kit. Both Linux jobs and landing are tracked on T1354.
- 2026-12-24T09:47Z Independently generated the files and matched the browser and caller evidence against both T1326 records. Sent the launch contract, checker dependency and mixed request to Kit. No changes in Files.
- 2026-12-24T09:47Z checked: Give Kit the result with the source comparison, evidence and remaining installed checks. Keep both hosted targets and the landing with T1354.
- 2026-12-24T09:47Z done
