---
id: T1861
title: Settings — Search translated groups and session file types together
status: done
owner: Settings search agent
area: apps
created: 2026-12-27
updated: 2026-12-27T00:19Z
parent: T645
---

## Goal

T1855 found a session file type that the English interface could not find using Turkish case rules. The same list includes Browser and Mail in the interface language. Before Kit T1858 supplies a session language, determine where Settings needs each label’s language.

Compare the current search with a private alternative over generated rows. Use the actual matcher and selection logic. No new public API, UI or system changes.

## Done when

- [x] Check English messages with Turkish file names, the reverse and a missing locale. Cover MIME types, extensions, accents and a query that matches both sources. Check exact selected kinds and refreshed rows while a filter hides a selection.
- [x] Give a bounded replay and a minimal case distinguishing one language from two. Identify what can be fixed in Settings and what still needs Kit. Keep the installed experience separate.

## Log

- 2026-12-27T00:14Z started
- 2026-12-27T00:15Z The Kit reader identifies file labels as session text. Settings passes its interface tag to every label and already handles MIME types and extensions separately.
  - Kit currently provides English and a pseudo-language. Testing the reverse direction with generated Turkish group labels, separately from the real English message path.
- 2026-12-27T00:16Z With English messages and Turkish file labels, the current search missed İzmir for izmir. Switching every label to Turkish fixed that but also matched English Mail for MAİL.
  - For a generated Turkish browser group Tarayıcı and English file label tarayici, TARAYICI returned just the group with Turkish rules and just the file with English rules. Matching each source separately returned both in order.
  - All 12 mounted runs kept the selected MIME kind exact behind a filter, including when an equally named row moved ahead. Refresh replaced the app and then cleared the missing detail. No writes.
- 2026-12-27T00:16Z checked: Check English messages with Turkish file names, the reverse and a missing locale. Cover MIME types, extensions, accents and a query that matches both sources. Check exact selected kinds and refreshed rows while a filter hides a selection.
- 2026-12-27T00:17Z Two runs matched across 264 generated query checks, including technical keys, accents and absent session tags. All three existing matcher tests passed in both modes. Replay and minimal comparison are in build/t1861.
  - Settings can prepare two comparison keys. T1858 must clarify the supported session tag, fallback and refresh point. An untagged MIME comment can have a different language. Native and installed behavior were not exercised.
- 2026-12-27T00:17Z checked: Give a bounded replay and a minimal case distinguishing one language from two. Identify what can be fixed in Settings and what still needs Kit. Keep the installed experience separate.
- 2026-12-27T00:19Z I verified the checksums, read the matcher and reran the controller trial. All four output records matched exactly. Each covered 22 queries in three modes, and both versions passed the three existing tests. Kit has the untagged fallback example for T1858.
- 2026-12-27T00:19Z done

## Result

A single language missed one of two matching labels or included an unrelated one. The private comparison used each label’s language and kept selection tied to the exact current kind. The 264 checks used generated rows. No installed session or production change.
