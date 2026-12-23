---
id: T998
title: Settings — Follow a Default Apps invitation without changing a preference
status: done
owner: Settings defaults agent
area: apps
created: 2026-12-23
updated: 2026-12-23T23:18Z
parent: T645
---

## Goal

Use the Kit T646 public launch contract for the receiving side of Default Apps. A request can select a known file or link type or the page. It never changes a default. Keep the T372 and Files previews untouched.

Prepare the smallest reusable nonvisual logic in the Settings app with controlled launches. Check how Kit supplies the choices and what remains for real launch integration. Reuse Kit’s interpretation of links, kinds and preferences.

## Done when

- [x] Exercise both a first and subsequent request. Handle a missing or unknown kind, another page, a slow earlier answer, repeated requests and a saved app that disappeared. Never display caller text or write a preference on receipt.
- [x] Verify the known choice with the public Kit types. Compare the meanings of unavailable, unreadable, implicit and explicit choices with Files. Route missing Kit support before adding any workaround.
- [x] Review the nonvisual work and check both Linux targets before landing any code. Leave real launches, interaction and restart checks in T645.

## Log

- 2026-12-23T19:37Z started
- 2026-12-23T19:38Z Kit supplies onLaunch and readSettingsLink. Its public appsForFile and appsForFiles require real paths. No public list or lookup by kind for Settings, including link handlers. Reported the gap to Apps for Kit. Controlled checks will use the public AppsResult shape.
- 2026-12-23T19:38Z Routed the missing lookup by kind to Kit T999. Use a controlled lookup for now, with no dummy file or preference write.
- 2026-12-23T19:39Z The receiver passed a first controlled run through Kit’s launch queue and real parser, including repeated requests and delayed replies. Aligning the unknown result with the provisional T999 contract and tightening the test around asynchronous React updates.
- 2026-12-23T19:39Z Kit proposed appsForKind and openableKinds in T999. A known kind can have zero handlers. An unknown kind or the Settings scheme returns unknownKind. An alias uses the canonical fileKind. Asked for the same localized name as Open With. The proposed contract may change.
- 2026-12-23T19:40Z The controlled reader follows the provisional T999 result. A known row keeps Files’ defaultFrom (person, system, onlyApp), savedAppUnavailable permits a replacement, and choicesUnreadable prevents saving. An empty list of handlers still belongs to a known kind.
  - A queued first launch and later links passed through Kit onLaunch and readSettingsLink. Checked canonical answers, repeated and stale requests, ignored pages, malformed and oversized links, no kind, unknownKind, failures and unmount. No launch or preference write.
  - Settings type check, 15 Settings tests and diff check passed locally. T999 and T645 retain real data, launch and interaction checks.
- 2026-12-23T19:40Z checked: Exercise both a first and subsequent request. Handle a missing or unknown kind, another page, a slow earlier answer, repeated requests and a saved app that disappeared. Never display caller text or write a preference on receipt.
- 2026-12-23T19:40Z checked: Verify the known choice with the public Kit types. Compare the meanings of unavailable, unreadable, implicit and explicit choices with Files. Route missing Kit support before adding any workaround.
- 2026-12-23T19:40Z blocked: Waiting for Apps review of the four-file patch before signing. Linux checks remain open.
- 2026-12-23T19:42Z unblocked: Reviewed the four files at d895f71d9c8a. Kit revised the return type in T999. Include the two unavailable reasons in the controlled checks before signing.
- 2026-12-23T19:42Z started
- 2026-12-23T19:42Z Revised the controlled result for T999. A sandbox refusal and a timeout keep their separate reasons. A delayed timeout cannot replace a newer mail row. Unknown kinds and rejected reads remain separate.
  - File, web and mail fixtures carry the proposed metadata. A known kind with zero handlers and no saved app has noDefault. Only the Kit reader resolves aliases or chooses which schemes count.
  - Scoped Settings type check, all 15 local tests and diff check passed.
- 2026-12-23T19:42Z blocked: Waiting for Apps review of the revised patch before signing. Both Linux checks remain open.
- 2026-12-23T19:43Z unblocked: Reviewed f3306340 including both reasons and the late answer. Sign the four files on the local work branch.
- 2026-12-23T19:44Z Signed the approved four files locally as b5791ba6a on b7b300fd6. The committed diff matches the reviewed patch. No push.
- 2026-12-23T19:44Z blocked: Awaiting the Kit train on both Linux targets and coordinator landing.
- 2026-12-23T19:44Z Verified the signed commit b5791ba6a matches the reviewed diff and sent it to Kit for a joint Linux run. T645 will connect the actual lookup when T999 is available.
- 2026-12-23T19:48Z Kit confirmed b5791ba6a is on the list for the fifth joint run.
- 2026-12-23T20:22Z Reviewed Kit’s joint branch at c2c449a1d. The patch in ff936768e matches the signed Apps change byte for byte. The combined Linux checks and landing are still ahead.
- 2026-12-23T23:18Z On main in 2b8f9c214. The Apps tree at b93445ce6 matches d04917fda from Kit run 51450202634. Verified 35 Settings tests passed on each Linux target in jobs 158994356154 and 159013598321.
  - The landing subject says T1004. Verified the patch against the reviewed change for T998.
- 2026-12-23T23:18Z checked: Review the nonvisual work and check both Linux targets before landing any code. Leave real launches, interaction and restart checks in T645.
- 2026-12-23T23:18Z done

## Result

Settings receives a Default Apps invitation without changing the preference. Navigation retires earlier invitations. Installed launches remain in T645.
