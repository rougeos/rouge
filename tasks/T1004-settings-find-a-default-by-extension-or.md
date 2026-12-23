---
id: T1004
title: Settings — Find a default by extension or local file type name
status: done
owner: Settings defaults agent
area: apps
created: 2026-12-23
updated: 2026-12-23T23:18Z
parent: T645
---

## Goal

Prepare the searchable Default Apps list from Kit’s proposed T999 reply. Work with controlled answers until Kit has the real reader. Keep the invitation separate from a change of preference.

Use one read for the list. Match a localized type name, its extensions and the file type itself. Keep the browser and mail choices together with searchable file types. Do not invent a name from an incoming link.

## Done when

- [x] Show that a search filters the supplied list with no extra lookups or writes. Keep local names and distinguish missing saved apps, unreadable choices, explicit choices and no default.
- [x] Check extension and localized-name searches, including a leading dot, case and equivalent Unicode spelling. Preserve canonical identities and the selected type on refresh when still present.
- [x] Review against T999 and connect to the real reader after it lands. Keep all Settings design work with T372 and T645.

## Log

- 2026-12-23T19:53Z started
- 2026-12-23T19:53Z T999 will provide canonical fileKind plus local names and dotless extensions. Web and mail have no type name. Use Settings’ own translated labels for those groups, and prepare the supplied snapshot once per list or language change.
- 2026-12-23T19:54Z Initial controlled suite passed. The prepared search keeps Kit ordering and row objects, filters extension-only queries after a leading dot and keeps canonical selection across changes to the name or app. Locale casing is applied to names, with language-independent MIME and extension matching. Checking access counts on repeated searches.
- 2026-12-23T19:55Z Scoped Settings type check, all 18 local tests and diff check passed. The controlled list is frozen and revoked after preparation. Search and selection still work, with one translation per web and mail row.
  - Checked .JpG, txt, application/pdf, composed and decomposed French, Turkish labels, hidden selection, renamed and removed kinds. Native Kit choice objects remain intact.
  - One local sample of 3,000 generated rows took 1.06 ms to prepare and 0.083 ms median, 0.212 ms p95 over 100 queries. This measures filtering only. The actual T999 reader and visible integration remain open.
- 2026-12-23T19:55Z checked: Show that a search filters the supplied list with no extra lookups or writes. Keep local names and distinguish missing saved apps, unreadable choices, explicit choices and no default.
- 2026-12-23T19:55Z checked: Check extension and localized-name searches, including a leading dot, case and equivalent Unicode spelling. Preserve canonical identities and the selected type on refresh when still present.
- 2026-12-23T19:55Z blocked: Only the real reader integration awaits T999. The two-file controlled search patch is available for Apps review.
- 2026-12-23T19:56Z unblocked: I reviewed the search and the read-count, selection and language tests against the T999 proposal. Preserve this patch on the work branch for Kit. The real reader remains outstanding.
- 2026-12-23T19:56Z Signed the two approved files locally as 24038c2bc on b5791ba6a. The parent and the committed diff match the reviewed patch byte for byte. No push.
- 2026-12-23T19:56Z blocked: Remaining real integration awaits the public T999 reader.
- 2026-12-23T19:57Z Verified the signature and diff of 24038c2bc. Asked Kit to include it after T998. T1006 handles a known type missing from the list after an invitation.
- 2026-12-23T20:02Z Kit confirmed 24038c2bc after b5791ba6a in the fifth batch. Waiting for T999 to connect the installed reader.
- 2026-12-23T20:22Z Reviewed Kit’s joint branch at c2c449a1d. The patch in 1b13fc810 matches the signed Apps change byte for byte. The combined Linux checks and landing are still ahead.
- 2026-12-23T21:33Z blocked: The T999 reader and T1012 connection are together on the combined branch. Waiting for Linux arm64 and x86_64 checks and landing on main.
- 2026-12-23T23:18Z On main in 3137c1af3. The Apps tree at b93445ce6 matches d04917fda from Kit run 51450202634. Verified 35 Settings tests passed on each Linux target in jobs 158994356154 and 159013598321.
- 2026-12-23T23:18Z checked: Review against T999 and connect to the real reader after it lands. Keep all Settings design work with T372 and T645.
- 2026-12-23T23:18Z done

## Result

Settings filters the list from Kit by extension, type or localized name without more reads. T1012 connects the T999 reader. Page review stays in T645.
