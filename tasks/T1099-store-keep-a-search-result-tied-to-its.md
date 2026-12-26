---
id: T1099
title: Store — Keep a search result tied to its source as catalogs arrive
status: done
owner: Apps delivery agent
area: apps
created: 2026-12-23
updated: 2026-12-23T23:13Z
parent: T508
---

## Goal

A second catalog can arrive while someone is opening a result from the first. Two sources may offer the same ID. Use the real listing, inventory and catalog controllers with generated local catalogs and a controlled Look to establish whether an older result can open the wrong page.

Compare a late addition with a retired catalog for the same inventory. Keep the design in T508, the service in T807 and actual installs in T851.

## Done when

- [x] Hold a row action through a late source, a query change, a same-path reader replacement and a new inventory. Check which entry, icon, branch and Look answer the page can use, including a duplicate ID in two sources.
- [x] Distinguish a real stale result in the existing controllers from hypothetical UI wiring. Report a repeatable case or the minimum safe handoff including when the offered branch differs. Keep live services and UI out of this trial.

## Log

- 2026-12-23T23:08Z started
- 2026-12-23T23:09Z At 4485f58ed, prepareSearch validates inventory identity. useStoreCatalogs also tracks reader, architecture and locale. Testing current outputs separately from saved objects and a held row action, with a generated second source sorting ahead of the first.
- 2026-12-23T23:10Z All 40 Store tests and five handoff cases passed. A late source took index zero and matched the same app ID. The previous listing object survived at index one. A held action checked against current matches kept its source. A deliberately ID-only caller issued Look for the other source.
  - On a reader, locale or architecture change the current catalog hook withdrew search and page artwork immediately. A caller reusing both saved objects with unchanged inventory could still supply retired text and art. Replacing List invalidated even those saved objects.
- 2026-12-23T23:10Z checked: Hold a row action through a late source, a query change, a same-path reader replacement and a new inventory. Check which entry, icon, branch and Look answer the page can use, including a duplicate ID in two sources.
- 2026-12-23T23:10Z Two locked runs passed 47 checks each with identical generated records. The pending Look for zulu kept zulu beta and its page icon while only alpha stable remained in search. Missing matches omitted artwork and text. A saved selection handed directly to inventory during replacement still issued Look. No installed row action currently does that.
  - At activation verify the exact held listing in the latest committed matches. Then pass only ID and source. Use current pageCatalog for details and icons, with the service branch and commit. Preserve a page already opened across search changes. No controller patch proposed.
- 2026-12-23T23:10Z checked: Distinguish a real stale result in the existing controllers from hypothetical UI wiring. Report a repeatable case or the minimum safe handoff including when the offered branch differs. Keep live services and UI out of this trial.
- 2026-12-23T23:10Z blocked: Waiting for Apps review of the handoff recommendation.
- 2026-12-23T23:13Z Verified the input archive against 4485f58ed and replayed 47 checks. All seven generated records matched. The open page kept the right source and beta branch even after a new search returned only the other source. Recorded the activation rule in T508.
- 2026-12-23T23:13Z done

## Result

Verified search to page identity across reordered and replaced catalogs with generated data. The existing controllers held the right source. T508 still needs to validate current matches when an action fires.
