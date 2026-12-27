---
id: T1861
title: Settings — Search translated groups and session file types together
status: in-progress
owner: Settings search agent
area: apps
created: 2026-12-27
updated: 2026-12-27T00:15Z
parent: T645
---

## Goal

T1855 found a session file type that the English interface could not find using Turkish case rules. The same list includes Browser and Mail in the interface language. Before Kit T1858 supplies a session language, determine where Settings needs each label’s language.

Compare the current search with a private alternative over generated rows. Use the actual matcher and selection logic. No new public API, UI or system changes.

## Done when

- [ ] Check English messages with Turkish file names, the reverse and a missing locale. Cover MIME types, extensions, accents and a query that matches both sources. Check exact selected kinds and refreshed rows while a filter hides a selection.
- [ ] Give a bounded replay and a minimal case distinguishing one language from two. Identify what can be fixed in Settings and what still needs Kit. Keep the installed experience separate.

## Log

- 2026-12-27T00:14Z started
- 2026-12-27T00:15Z The Kit reader identifies file labels as session text. Settings passes its interface tag to every label and already handles MIME types and extensions separately.
  - Kit currently provides English and a pseudo-language. Testing the reverse direction with generated Turkish group labels, separately from the real English message path.
