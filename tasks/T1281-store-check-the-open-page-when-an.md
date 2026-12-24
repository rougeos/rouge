---
id: T1281
title: Store — Check the open page when an automatic update finishes
status: done
owner: Files session agent
area: apps
created: 2026-12-24
updated: 2026-12-24T06:38Z
parent: T851
---

## Goal

Watch can report a change to the selected app with no request from this Store window. The action owner in T1273 reconciles its own requests. Check what happens to an old installation, Access report and Update action after work that began elsewhere.

Use generated replies only. Keep T508 untouched. Check the risk before proposing production changes.

## Done when

- [x] Reproduce an external update or removal with and without a visible active job. Compare a first subscription, a replacement reading, a return after disconnect and a completion while another page is open. Record which local reads and actions occur.
- [x] Try a bounded local reread in a private comparison if needed. Preserve an unrelated page, do not repeat a write or a network Look, and keep unchanged readings quiet. Identify which service facts allow a safe correction.

## Log

- 2026-12-24T06:29Z started
- 2026-12-24T06:30Z At OS 9b99af1b5, Watch returns whole snapshots and can skip intermediate states. Completion can arrive without an observed active row. Jobs expire after ten minutes, with an exception for parts of a running group. Only active jobs are saved for restart.
  - The Store currently makes a post-job List only for a request this action owner remembers. I’m comparing other completions with the real mounted controllers and generated service replies.
- 2026-12-24T06:33Z Mounted Store controls reproduced stale pages in both delivery orders. An automatic Update and an external Remove each left one old List and Access, plus enabled Update and Remove after the job finished. The OS examples for a completed group and a still-open earlier build gave the same result.
  - A private local reread corrected these cases and kept an unrelated selected page intact. Rereading on every reconnect also changed T1279’s existing expectation of immediate availability with identical retained history. Comparing that cost and return during a pending List.
- 2026-12-24T06:33Z checked: Reproduce an external update or removal with and without a visible active job. Compare a first subscription, a replacement reading, a return after disconnect and a completion while another page is open. Record which local reads and actions occur.
- 2026-12-24T06:37Z Both private copies passed Store types and 107 generated cases, including 21 comparisons. For the OS example the private check restored the new installed build, the still-open older build and the true restart flag. One additional List and Access handled Update, one List handled removal.
  - Preserved the other page’s offer and report. During a return visit neither the first returned callbacks nor old presses reached the recipient before the new List. Resetting local-only mode before the action owner runs kept three explicit visits at three Looks. A first attempt caused a fourth.
  - Expiry and service restart can erase all history. Rechecking every disconnect adds a List to T1279’s unchanged reconnect case. The alternative that passed all checks relies on this service’s retention of independent completed Install and Remove jobs. An empty initial Watch still cannot establish when List was measured. Evidence is in build/t1281.
- 2026-12-24T06:37Z checked: Try a bounded local reread in a private comparison if needed. Preserve an unrelated page, do not repeat a write or a network Look, and keep unchanged readings quiet. Identify which service facts allow a safe correction.
- 2026-12-24T06:37Z blocked: Awaiting Apps review of the private comparison and reconnect tradeoff. No Store source or preview changes.
- 2026-12-24T06:38Z unblocked
- 2026-12-24T06:38Z Reproduced both sets of 107 checks. Use the local check after a gap. Matching old job rows are not a service guarantee that no work expired. Preserve the correction to the order in which the page resets its network lookup.
- 2026-12-24T06:38Z done

## Result

The open Store page can retain old permissions, running builds and enabled actions after an automatic update or removal. One local List, plus Access when still installed, corrected the affected page in a generated trial.

The test used controlled replies. No product change landed.
