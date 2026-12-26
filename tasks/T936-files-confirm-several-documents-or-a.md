---
id: T936
title: Files — Confirm several documents or a folder in a chooser
status: done
owner: Files dialogs agent
area: apps
created: 2026-12-23
updated: 2026-12-23T18:50Z
parent: T659
---

## Goal

An app can ask to open several documents or a folder. The current Files request can confirm only one regular file. Reuse its live folder and cancellation checks before the desktop grants access.

Start with an isolated trial. A confirmed row is still a selection inside Files. No caller receives a Home path or access from this code. Kit T935 covers the transport and OS T341 the image. Keep the T929 replacement decision separate.

## Done when

- [x] Agree the supported shapes and cancellation rules with Kit T935. Keep the simple one-file Open and Save cases working.
- [x] Use a generated Home and two requests. Confirm an ordered set of exact byte names or one folder. Refuse the entire choice if the selection or listing changes during confirmation. Check caller loss, cancellation and an independent Save draft.
- [ ] Review the actual Files logic and both Linux results before landing. Report separately what needs the portal, parent window, grants and design approval.

## Log

- 2026-12-23T17:23Z started
- 2026-12-23T17:23Z Starting on c52558028 with the T845 request lifetime. Comparing the proposed T935 choices with the Files dialog and its existing single-target behavior. The trial uses generated data and stays inside Files.
- 2026-12-23T17:24Z In a standalone session on generated Home data, the old chooser stayed open on two files or one directory. It confirmed a regular file for a folder request, saveSeveral, or a filtered request.
  - Checking supported shapes before any folder subscription. Unsupported combinations will fail as a whole. Only confirmed Files keys stay inside the trial.
- 2026-12-23T17:26Z The generated trial now confirms both files in the supplied order and one selected directory. Wrong row kinds stay open. Unavailable shapes fail before listing Home.
  - All 11 dialog checks passed on Linux arm64, including the exact nested byte names. On macOS 37 dialog and session checks passed with two Linux skips after fixing a case-only fixture collision. Caller loss, late cancellation and a second Save draft passed.
- 2026-12-23T17:27Z The Linux arm64 session tests also passed with an esbuild test bundle prepared on macOS. The 38 passes include delayed Close with an independent Save. One window restoration check needs the native module.
  - Apps requested the 1,000-item bound from T935 after review of the first diff. Adding the exact boundary and an oversized selection test.
- 2026-12-23T17:27Z Reviewed T935 93bfbde93 with Kit. One displayed folder is sufficient. Preserve choice order and refuse more than 1,000 items as a whole. This step supports a selected folder row only.
  - Filters, a request to save several names, choosing the current folder, actual dialog windows and handing a descriptor to the service remain separate. Asked Kit to specify how Files can check a replacement before it closes the dialog.
- 2026-12-23T17:28Z Read T935 sections 4 and 5 at 93bfbde93. The internal request now accepts up to 1,000 selected regular files in order or a single selected folder. At 1,001 it keeps all choices open. Unsupported requests are distinct from cancel and failure.
  - Strict types and whitespace passed. Linux arm64 passed 39 with the native restoration case skipped, and macOS passed 38 with two Linux skips. Watching the generated directory reads showed zero open handles while both requests waited, after one canceled, and after the other confirmed.
  - Only Files keys are returned. Filters, starting paths and saveSeveral are refused, as are multiple folders and unknown options. Selecting Home itself, grants, identity handoff, window parenting, transport and the owner design round are separate.
- 2026-12-23T17:28Z checked: Use a generated Home and two requests. Confirm an ordered set of exact byte names or one folder. Refuse the entire choice if the selection or listing changes during confirmation. Check caller loss, cancellation and an independent Save draft.
- 2026-12-23T17:28Z blocked: Waiting for Apps and T935 review of the internal shapes and for both Linux targets before landing.
- 2026-12-23T17:31Z Signed b05d6263cb727c5eff0bbea5361d7db12d1cfd3f locally on kit/t936-files-chooser from c52558028. Verified the approved checksum and matched the committed four-file diff byte for byte. No push or workflow.
- 2026-12-23T17:31Z blocked: Waiting for Kit native checks of Files on both Linux targets, aarch64 and x86_64.
- 2026-12-23T17:31Z Reviewed all four files and verified the signed patch against the approved version. Sent b05d6263c to Kit for joint verification on both Linux targets.
- 2026-12-23T17:32Z Kit confirmed b05d6263c for the next shared build with T928, T930 and T932. The updated design keeps multiple files and multiple folders as distinct capabilities.
- 2026-12-23T17:44Z checked: Agree the supported shapes and cancellation rules with Kit T935. Keep the simple one-file Open and Save cases working.
- 2026-12-23T17:47Z blocked: Verified the reviewed patch in Kit run 51398035679 at d6579deaa. Waiting for arm64 and x86_64 results by 18:52 UTC.
- 2026-12-23T18:14Z Read arm64 job 158816070024 in run 51398035679 on d6579deaa. A changed selection during confirmation kept the chooser open. Cancellation withheld all names.
  - Store passed 18 tests and Files passed 327. The check for a missing image helper skipped because the helper was present. The x86_64 result is outstanding.
- 2026-12-23T18:32Z Kit landed 14ab8a0dc. Compared every file in apps/ at ccb7327f2 on main against d6579deaa from run 51398035679. The trees match. Still checking x86_64.
- 2026-12-23T18:50Z Read x86_64 job 158838993452 and arm64 job 158816070024 from 51398035679. Each passed 386 Apps checks with two missing-helper cases skipped. Five separate Kit system checks failed on x86_64 and are tracked in T937.
  - The entire apps tree matches main. Kit landed the changes before we received both results. Asked Kit to preserve the order in future joint runs.
- 2026-12-23T18:50Z done

## Result

The chooser checks ordered documents or one folder and rejects a changed selection. Landed at 14ab8a0dc. Window design, portal grants and parenting remain in T659, T935 and T664.

Both Linux app suites passed. The timing item remains unchecked because verification finished after landing.
