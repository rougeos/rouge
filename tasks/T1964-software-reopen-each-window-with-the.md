---
id: T1964
title: Software — Reopen each window with the catalog choice it saved
status: done
owner: Software window agent
area: apps
created: 2026-12-27
updated: 2026-12-27T05:45Z
parent: T508
---

## Goal

Try restoring two independent Software pages from Kit’s live database (D501). T1963 passed a selection through a private JSON caller. Check the persistence boundary when the disposable catalog index is rebuilt or an edit cannot be saved.

Use generated examples only. Keep the storage shape private while the app design is under review.

## Done when

- [x] Reopen two windows in a fresh process after an index rebuild. Keep direct lookup separate from catalog selection. Show what happens for unchanged, replaced and incomplete sources and when a window is closed.
- [x] Refuse a save, retry it and check both readers and the next process. Record any question for the owner before committing to a storage design.

## Log

- 2026-12-27T05:40Z started: Checking two saved choices across a search index rebuild in a private database.
- 2026-12-27T05:40Z The index keeps disposable listings. Its selection carries the app ID, source name and source mark. A direct lookup can have the same ID and source name, so the private caller will also remember how the page was opened.
- 2026-12-27T05:42Z The trial uses a small typed window reader over Kit LiveDb. Two mounted readers share Software’s jobs and refresh owner. Rebuilding the index reverses the physical row numbers, while one fixture changes the source behind the same listing.
- 2026-12-27T05:43Z Nine successive processes passed on generated data. Swapping index row numbers kept both choices intact. Missing supplier information or replacing S2 with S25 at C18 stopped A’s Look and Install. B still reached its offer at S3.
  - Two refused saves published nothing. The next process retained S2 and S3. Retrying notified A once and B zero times, then both reopened at S25 and S3.
  - A missing saved mark gave no lookup. Explicit lookup of the same ID and source reopened. Closing B retired its row even after a late save. No Install calls were made.
- 2026-12-27T05:43Z A tenth process separated a missing current source mark from a catalog missing its supplier. Both withheld A’s offer. Only the missing supplier prompted Refresh. All ten passed.
  - The private trial leaves one presentation choice for design review. An unavailable saved page could stay in place for reselection or return to results.
- 2026-12-27T05:45Z I read the private page controller and repeated all ten stages in separate processes. Reversing the row numbers in the index left each selection intact. Missing source evidence and replacement blocked only the affected page.
  - Two refused saves sent zero notifications. The retry updated only its own window. A closed page stayed closed. A direct lookup opened without reinterpreting an incomplete catalog entry. No Install was sent.
- 2026-12-27T05:45Z checked: Reopen two windows in a fresh process after an index rebuild. Keep direct lookup separate from catalog selection. Show what happens for unchanged, replaced and incomplete sources and when a window is closed.
- 2026-12-27T05:45Z checked: Refuse a save, retry it and check both readers and the next process. Record any question for the owner before committing to a storage design.
- 2026-12-27T05:45Z done

## Result

The private LiveDb caller kept the page independent of search index rebuilds. Keep the kind of selection explicit. The unavailable page’s presentation remains for T508. This trial used generated replies and made no production storage change.
