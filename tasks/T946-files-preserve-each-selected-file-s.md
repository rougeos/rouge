---
id: T946
title: Files — Preserve each selected file’s identity until the dialog closes
status: done
owner: Files dialogs agent
area: apps
created: 2026-12-23
updated: 2026-12-23T19:35Z
parent: T659
---

## Goal

T941 found that the window restoration code discards useful information. Open needs to distinguish a file that disappeared from one on a disk without stable identities. Keep the chooser’s evidence while the person decides, with no open directory handles.

Use the existing listing checks. Reuse the same code for restoring a window wherever practical, without changing how restoration treats an unavailable item. Keep the grant and the response to a replacement in Kit T935 and T929.

## Done when

- [x] Retain the ordered folder and item answers from Kit at selection. Preserve exact names and distinguish missing, failed and unavailable results. A new listing, selection or cancellation must invalidate an old reply.
- [x] Cover independent choosers, same-name replacement and cancellation while a read is pending. Check that unrelated rows are never identified and no directory handle remains while choosing.
- [x] Review the nonvisual chooser and check window restoration and selection on both Linux targets before landing. Leave all grants and replacement policy separate.

## Log

- 2026-12-23T17:47Z started
- 2026-12-23T17:48Z Using the reviewed T936 chooser from 412ef8b4d. The window observer can keep its restore projection while the chooser reads a complete typed batch under the same folder and listing checks. Coordinating the chooser overlap with T940.
- 2026-12-23T17:49Z Under revised Kit T935, the identity belongs only to the live request. If the selection changed the framework returns the affected indexes without a choice. Never put identity data in the result or a stored window.
- 2026-12-23T17:50Z Updated the scope for T935 at cfb3ed458. Identities stay inside the open request. A confirmation callback can inspect the typed batch and decline without closing. The dialog result contains only the existing Files keys. Existing no-grant requests keep their previous behavior.
- 2026-12-23T17:52Z Initial run passed strict Files types and the six focused suites. Linux arm64 had 143 passes and seven unrelated native skips. Used the isolated T941 identity module with the launch suite and test bundles prepared on macOS. The macOS run had 124 passes and 26 skips.
  - Checking the distinction between retiring a superseded check and handing out a successful choice. The successful check must not receive an abort on dialog completion.
- 2026-12-23T17:53Z After the review, the winning check is cleared before completion, so it cannot receive an abort when the dialog closes. Explicit assertions cover abort, supersession and success. Reruns matched the previous counts. The standalone change stays unsigned.
  - Integrating with the approved T940 change on a separate branch to check visibility, switching filters and invalidated evidence.
- 2026-12-23T17:53Z Signed cherry-pick 75cb4f75c29e2c4b47c38cf3b2e9da93b9145e14 of T940 on 412ef8b4d. The patch ID matches 888e126eb. No other commit or push.
  - Checking a narrower filter while an identity request is pending. It must keep the original order and evidence for surviving rows, without identifying a replacement after refresh.
- 2026-12-23T17:57Z The integrated Kit T942 overlay passed strict types and 154 Linux arm64 checks, with seven native skips.
  - A focused repeat on macOS caught a late notification for the creation of a fixture file. It correctly invalidated an in-flight identity read. Isolating the fixture from setup events while preserving the production listing checks.
- 2026-12-23T17:58Z The unsigned integration now preserves the original ordered identity answers when a filter narrows a pending selection. Hidden Open rows cannot reach the check. Save still checks the entire folder. Switching filters after a replacement never selects the new item.
  - An abort handler can start another confirmation synchronously. The new check sees only the new evidence. The accepted check is never aborted by successful completion.
  - With Kit T942 at aa1ecccba overlaid in scratch, strict Files types passed. Six suites passed 155 checks on Linux arm64 with seven skips and 136 on macOS with 26 skips. The Linux launch suite used the isolated T941 Kit identity module, including real byte names.
  - Fifteen repeat runs of eight chooser cases and five further repeats of three filter cases passed. The controlled macOS reads suppress delayed fixture setup events. Linux launch tests keep watches. T929 policy, grants and transport remain separate.
- 2026-12-23T17:58Z checked: Retain the ordered folder and item answers from Kit at selection. Preserve exact names and distinguish missing, failed and unavailable results. A new listing, selection or cancellation must invalidate an old reply.
- 2026-12-23T17:58Z checked: Cover independent choosers, same-name replacement and cancellation while a read is pending. Check that unrelated rows are never identified and no directory handle remains while choosing.
- 2026-12-23T17:58Z blocked: Waiting for Apps review of the unsigned integration and Kit native checks on both Linux targets.
- 2026-12-23T17:59Z Apps approved the integrated change. Signed dec31e54ea34419afe959b578c0f4c2d41b8084d on kit/t946-files-integrated over 75cb4f75c29e2c4b47c38cf3b2e9da93b9145e14 with [skip ci].
  - The committed diff for the six Files files matches the approved patch byte for byte. The worktree is clean. No push or workflow.
- 2026-12-23T17:59Z blocked: Waiting for Kit native checks on both Linux targets before landing.
- 2026-12-23T17:59Z Verified the signature and exact six-file change after T940. Narrowing the filter retained the original answers in selection order. A refresh followed by switching filters required a fresh selection to identify a replacement.
  - Asked Kit to include dec31e54e after T940 and T942 in the joint checks.
- 2026-12-23T18:13Z blocked: Kit included the reviewed change in kit/joint-c1. Waiting for the run ID and checks on both Linux targets.
- 2026-12-23T18:40Z Confirmed the reviewed change in Kit run 51407557066 on kit/joint-c2 at 3703f545c. The run began at 18:31 UTC. Check both Linux targets before closing.
- 2026-12-23T18:40Z blocked: Waiting for the results of Kit run 51407557066 and the landing. Check by 19:31 UTC.
- 2026-12-23T19:02Z Read the arm64 unit log of 51407557066 on 3703f545c. Files passed 368 checks. The missing-helper case skipped because the helper was available. The x86_64 build has started.
- 2026-12-23T19:33Z unblocked
- 2026-12-23T19:33Z Read both unit logs from 51407557066 at 3703f545c. On each Linux target Files passed 368 checks and skipped the one for a missing picture helper. All five app suites passed 427 checks per target. Sent Kit the approval to land. Compare the Files tree on main before closing.
- 2026-12-23T19:33Z checked: Review the nonvisual chooser and check window restoration and selection on both Linux targets before landing. Leave all grants and replacement policy separate.
- 2026-12-23T19:33Z blocked: Waiting for Kit to land the approved joint tree on main.
- 2026-12-23T19:35Z unblocked
- 2026-12-23T19:35Z done

## Result

Open keeps the selected file identities in order until the chooser closes. The grant and replacement policy are separate.

Landed in edd2fef5f. The Files tree at 4412a5210 matches run 51407557066 on both Linux targets.
