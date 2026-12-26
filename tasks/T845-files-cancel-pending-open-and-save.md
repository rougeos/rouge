---
id: T845
title: Files — Cancel pending Open and Save requests before a window appears
status: done
owner: Preview window agent
area: apps
created: 2026-12-23
updated: 2026-12-23T17:23Z
parent: T659
---

## Goal

Use the request handling in T735 for the Files side of the shared desktop portal chosen in D521. A caller that leaves before its dialog appears must never see a late window or grant. The other caller’s draft and an unrelated copy must survive.

Use controlled requests and real Files sessions. Leave transport, permission decisions, timers and parent windows to Kit and OS. Keep the T659 design separate.

## Done when

- [x] Check early cancellation, two callers, delayed confirmation, loss and restart of the shared service and orderly Files exit. A new connection must be able to reuse an old number without receiving any earlier result.
- [x] Review request ownership and cleanup with Kit. Verify the independent Files logic on both Linux targets. Leave actual desktop and image checks to T659, T664 and T341.

## Log

- 2026-12-23T13:57Z started: Reading D521 and the Kit proposal alongside the Files session and abort handling. Using a generated, connection-scoped handoff only.
- 2026-12-23T13:58Z T735 already owns each dialog through its result and closes unfinished requests on shutdown. Trying one connection per service lifetime over the existing session. Asked Kit to carry early cancellation with the pending request so Files need not remember unknown numbers.
- 2026-12-23T13:59Z The Kit design can give Files a separate cancellation signal for each request. Register it before asynchronous preparation and include pending requests in the active list. The API is still proposed. The shared service owns the timeout and suppresses late replies.
- 2026-12-23T13:59Z Controlled trial against a real windowless Files session passed. An already cancelled request made zero requestDialog calls. A request stopped while preparing Home disappeared synchronously from the active set and returned no target when the read finished.
  - The T625 author supports passing one signal per request and suppressing cancelled requests before startup. Proceeding with a connection-scoped module, without deciding a transport.
- 2026-12-23T14:00Z All 22 scoped checks passed on macOS with a real Files session and generated data, including five new checks. Two independent Save drafts remained active for 1,000 queries. Cancelling one preserved the other. Disconnecting one connection cancelled its delayed confirmation and second request while a fresh connection finished its own request under the reused number.
  - Closing between local confirmation and reply withheld the target. Files shutdown returned failure for both pending requests and a subsequent call. Strict Files types passed with a scratch package mapping for pictures.
- 2026-12-23T14:00Z checked: Check early cancellation, two callers, delayed confirmation, loss and restart of the shared service and orderly Files exit. A new connection must be able to reuse an old number without receiving any earlier result.
- 2026-12-23T14:00Z Pausing briefly for owner feedback on Preview T643. The final scoped rerun passed all 22 checks, including registration before folder preparation. A separate generated 256 KiB stream copy continued through disconnect and matched its source. This exercised ordinary process work, not a shipped Files copy UI. Kit confirmed the cancellation guarantees in #6293.
- 2026-12-23T14:03Z Resuming after sending the Preview comparison to Apps. Kit confirmed delivery once, a fresh cancellation signal per call, IDs scoped to the connection and dropping late answers. The typed handoff still belongs to Kit.
- 2026-12-23T14:03Z Kit proposed one cancellation signal per request with opaque IDs unique across reconnects. Adapt the independent trial to that interface. Preserve protection against an old confirmation after service loss. T659 will start with a single open or save target. Multiple saves need explicit support before they are accepted.
- 2026-12-23T14:03Z Adapted the final module to Kit’s proposal ea911088b. Files holds one set of active requests. The service supplies unique opaque strings across restarts and aborts each affected signal on disconnect. Files never parses a number or keeps cancelled IDs.
  - The 22 macOS checks and strict type check passed again. Pending calls were listed before preparation. Two strings with the same numeric suffix stayed separate and their abort listeners were released. The separate generated copy matched its source again. This covers the existing single-file dialogs and their internal result. Path conversion, filters, multiple selection, registration and real delivery await Kit and T659.
- 2026-12-23T14:04Z Signed and verified local b901b8ad4 from 4e03b7966 on kit/t845-files-dialogs. Only fileRequests.ts and the existing launch fixture changed. Sent for review, no push, UI, portal calls or permission changes.
- 2026-12-23T14:04Z blocked: Ready for Apps review and the two Linux targets. Kit confirmed request ownership. Desktop and image checks remain with T659, T664 and T341.
- 2026-12-23T14:05Z Reviewed b901b8ad4, the 22 passing checks and the session shutdown and late reply cases. The branch merges cleanly with 5f027db1a. Asked Kit to include it in the next shared run. Folder selection and saving several files require separate support.
- 2026-12-23T14:07Z Verified inclusion in Kit run 51351437019 at 7660310d6. Check both Linux results by 15:16 UTC. This replaces the earlier deadline for this work.
- 2026-12-23T15:09Z blocked: The dialog checks passed on both targets in 51351437019. Hold for T625 after the x86_64 cancellation failure. Replacement 51362524548 at 0a65f4799 is running. Check by 16:08 UTC.
- 2026-12-23T15:34Z blocked: Kit shared run 51369992705 at 5dfa68d00 started at 15:32 UTC. Check the app results for both Linux architectures by 16:39 UTC.
- 2026-12-23T15:48Z Read both unit logs from 51362524548 at 0a65f4799. The previously failing Kit user manager case now passes on both architectures. All 19 executed jobs passed. The baseline Files suite had 137 passes and one skip on each target. The combined Apps change still awaits 51369992705 and Kit landing.
- 2026-12-23T16:01Z blocked: Awaiting Kit 51375569159 at 1fb2b3752 on both Linux targets. Check by 17:06 UTC. The previous run passed the app suites on arm64 but failed in Kit Quick Look before the x86_64 checks.
- 2026-12-23T16:30Z blocked: Kit 51375569159 passed the Apps suites on arm64. A Quick Look failure in Kit prevented x86_64. Waiting for both targets in 51380399829 at 2b074cd70 with the T102 fix. Check by 17:28 UTC.
- 2026-12-23T16:54Z blocked: On main in 32a8bda73. Verified the Apps sources match 2b074cd70 in run 51380399829. The arm64 app suites passed. Waiting for the x86_64 result by 17:28 UTC before closing this check.
- 2026-12-23T17:23Z unblocked: Checked the two unit logs from 51380399829 at 2b074cd70 against the Apps files on main.
  - The five app suites passed 326 checks per Linux target. Two checks for a missing decoder skipped because it was present.
  - The x86_64 job failed in the separate Kit app-name monitor. Kit confirmed the five-second delay is tracked in T937.
- 2026-12-23T17:23Z checked: Review request ownership and cleanup with Kit. Verify the independent Files logic on both Linux targets. Leave actual desktop and image checks to T659, T664 and T341.
- 2026-12-23T17:23Z done

## Result

At 32a8bda73 Files drops a canceled dialog before delivery and isolates requests across restarts. Two callers and shutdown passed.

T935, T664 and T341 cover the portal, parent window and image.
