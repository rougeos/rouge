---
id: T1477
title: Notes — Check the original text before retrying a rejected save
status: done
owner: Notes data agent
area: apps
created: 2026-12-24
updated: 2026-12-28T02:44Z
parent: T978
---

## Goal

In T1476 ordinary edits incremented the revision. A generated replacement that reused both ID and revision let manual Retry overwrite changed text. The final save at sign-out already refused that write. Keep the same protection for a retained draft even before adapters exist.

## Done when

- [x] Reproduce the failure first. Reuse the original text and revision in the existing conditional update when retrying a rejected edit or editing a rejected draft. Preserve a competing title or body and let Save a Copy preserve the latest rejected text once. Do not change the ordinary typing path.
- [x] Run the private controller checks at the reviewed Notes revision. Include an unchanged retry, lock, conflicting selection, two readers, old action, and final save. Keep the patch private until T496 and T978. Do not change storage or preview policy.

## Log

- 2026-12-24T13:36Z started
- 2026-12-24T13:38Z On 0fdad63da each new test reproduced a silent save where a conflict was expected. The first changed only the stored title before Retry. The second changed only the body before editing a rejected draft. Both kept the same key and revision after a real SQLite writer lock.
- 2026-12-24T13:38Z One changed call now passes the retained original to the existing update. All 27 controller tests passed with scoped types and structure, including the two earlier failures.
  - All 26 generated disk cases matched after a separate process reopened each library. Of the 24 original T1476 outcomes only manual same-key replacement changed. The peer text survived and one explicit copy held the latest draft.
  - The first ordinary write still used the revision and selection guard alone. The first write to the rejected draft checked both text fields. The next keystroke after success used the ordinary path.
- 2026-12-24T13:38Z checked: Reproduce the failure first. Reuse the original text and revision in the existing conditional update when retrying a rejected edit or editing a rejected draft. Preserve a competing title or body and let Save a Copy preserve the latest rejected text once. Do not change the ordinary typing path.
- 2026-12-24T13:38Z checked: Run the private controller checks at the reviewed Notes revision. Include an unchanged retry, lock, conflicting selection, two readers, old action, and final save. Keep the patch private until T496 and T978. Do not change storage or preview policy.
- 2026-12-24T13:39Z Signed 2d1d37c0d locally on kit/t1477-notes-retry. Separate archives repeated the two expected baseline failures, 27 passing controller checks and 26 matching reopenings. The embedded SSH signature integrity check passed.
  - The change remains private pending T496 and T978. No preview, storage or integration change.
- 2026-12-24T13:39Z blocked: Ready for Apps review of 2d1d37c0d and the generated library replay.
- 2026-12-24T13:40Z I verified the signature of 2d1d37c0d and compared the complete diff with the reviewed patch. Only a retained draft supplies the extra original to the conditional update.
  - My rerun passed scoped types, structure and 27 controller tests. The reopened results for 26 generated disk cases matched the recorded output.
- 2026-12-24T13:40Z blocked: Reviewed locally. Keep with the Notes work for T496 and T978 until window integration, Linux checks and landing. No separate recovery location has been chosen.
- 2026-12-28T02:44Z done

## Result

The private controller trial protected a competing edit and preserved Save a Copy. T978 retains the patch, window checks and landing with T496.
