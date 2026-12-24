---
id: T1402
title: Settings — Follow a Show in Files request through a change in the largest files
status: done
owner: Settings storage agent
area: apps
created: 2026-12-24
updated: 2026-12-24T10:48Z
parent: T1129
---

## Goal

T1398 confirmed that Settings can receive the exact entry and both identities from a live measurement. Check what happens when a person presses Show in Files and the storage reading changes, including when the order stays the same.

Use the existing Kit T1041 proposal with generated responses and the earlier selection trial. Keep the window, data format and actual launch disabled.

## Done when

- [x] Compare two presses, two windows, a replaced reading with equal text, later answers after navigation and an unavailable identity. Preserve the exact bytes, both identities and the original press when calling Kit.
- [x] Show when Settings can safely display an outcome. Count calls, distinguish every proposed refusal and failure, and report any decision or missing Kit capability. Use a private trial only.

## Log

- 2026-12-24T10:43Z started
- 2026-12-24T10:43Z T1041 expects the original Home-relative bytes and both identities at the press. The caller has no cancellation signal in the proposed call. Kit’s turn signal belongs to Files.
  - The public request is not built. I am checking a direct press with the measured T1398 entries and a controlled recipient, including a result overtaken by the same visible rows.
- 2026-12-24T10:45Z The controlled recipient recorded every request in the same press through Kit’s existing JS request helper. It received the original bytes and both identities for a direct Home child, an invalid UTF-8 parent, identical labels and two names for one item.
  - Fresh Files proof checks refused both a same-size swap and a different parent containing the same hard link. Settings rows and order were identical across each replacement.
  - An application-wide outstanding request suppressed repeated presses and a second caller. A replaced reading retired an answer without releasing that slot early. Kit’s separate ordinary request can give up via its signal, which the proposed Show call does not declare.
- 2026-12-24T10:45Z checked: Compare two presses, two windows, a replaced reading with equal text, later answers after navigation and an unavailable identity. Preserve the exact bytes, both identities and the original press when calling Kit.
- 2026-12-24T10:46Z Two Linux arm64 replays matched exactly. Of 38 generated handlers, 24 reached a recording callback, 13 were suppressed and one simulated fault occurred before submission. Of the 24 results, 14 were current answers, 9 were retired and one was a current rejection.
  - All four refusal reasons and both unconfirmed reasons stayed distinct. Shown and busy remained silent. No stale answer, retry, raw error or path was published. An already submitted call could still match in Files after the caller left.
  - A direct call needs no extra press or permission decision. The missing pieces remain the T1041 public request and receipt, and a distinct reading with per-entry evidence. Neither caller cancellation nor a real presented frame was assumed.
- 2026-12-24T10:46Z checked: Show when Settings can safely display an outcome. Count calls, distinguish every proposed refusal and failure, and report any decision or missing Kit capability. Use a private trial only.
- 2026-12-24T10:46Z blocked: Waiting for Apps coordinator review of the generated replay against T1041.
- 2026-12-24T10:48Z I reran the generated trial and matched the complete output. Of 38 presses, 24 went directly to Kit in the press, 13 were withheld and one failed before submission. Nine late answers were ignored. No automatic retries.
  - Once submitted, the request can still reach Files after Settings has changed pages. A retired result must stay retired until the request completes. The current API proposal gives a signal only to Files.
- 2026-12-24T10:48Z done

## Result

Use the exact measured row and both identities in the original press. Allow one outstanding request across Settings windows. Retire outcomes after a new reading or visit. The public Kit operation, actual launch and frame check remain open in T1041.
