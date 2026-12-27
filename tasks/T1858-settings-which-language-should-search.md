---
id: T1858
title: Settings — Which language should search use for names from the session?
status: in-progress
owner: t1865-copy-open-file
area: kit
created: 2026-12-27
updated: 2026-12-27T03:45Z
blocked: Waits for an image with the thirty-sixth or a later desktop, to see it in a real Turkish session.
parent: T645
---

## Goal

Kit supplies Settings with file type names in the session language. The current useLocale hook describes the available interface translation. With a Turkish session and the English interface the two differ.

In T1855, useDefaultApps received the generated label İzmir. A search for izmir missed it when languageTag returned en. The same matcher found it with tr-TR. Settings must still search translated groups in their display language and treat technical identifiers consistently.

Identify the supported source of the session language for a caller, or the smallest addition needed. Keep this independent of catalog availability.

## Done when

- [x] Explain how Settings can determine the locale for the labels Kit supplies, including how to handle missing language information. Cover a session whose language has no matching interface translation.
- [ ] Demonstrate with a Turkish session and English interface, plus a fallback case. Tell Apps where to read the value and how it tracks changes. Check the image’s session and the public caller separately.

## Log

- 2026-12-27T00:32Z Two points from the review of T1857, to be part of the answer. Each label and each query is compared by the rules of the label's own language: with English for both, İzmir is missed for izmir, and with Turkish for both, MAİL would find Mail.
  - A list of names can hold some that had no translation and came in another language, without a word on which (comment() in entries.rs). A caller has to know the language of each name, and when the names must be read again.
- 2026-12-27T01:10Z assigned: t1865-copy-open-file
- 2026-12-27T01:10Z The form proposed: each name comes with the language it was found in, left out where the file did not say. No separate call for the session's language, because one list can hold names in two.
- 2026-12-27T01:28Z started
- 2026-12-27T01:36Z KindApps.nameLanguage written on kit/t1858-name-language (d646c0999). App names get none: Settings' search matches no app name. First hosted job gh-52038237044 was red on one line of the new check (its locale could not be ranked); repaired, running again.
- 2026-12-27T01:43Z Hosted gh-52038491537 style rerun green: kit-core all pass (411 in the library), clippy, apps results 9 of 9, typecheck, interface; four faults seen red. A kit run with x86_64 and macOS started for d646c0999.
- 2026-12-27T01:44Z Correction of the entry above: the green rerun is job gh-52039020638, not gh-52038491537 (a number written wrongly).
- 2026-12-27T02:33Z Kit run 52039761943 on d646c0999 passed, x86_64, macOS 15 and macOS 27 included; the three new or changed checks ran on both architectures. Ready for the coordinator to read.
- 2026-12-27T03:45Z checked: Explain how Settings can determine the locale for the labels Kit supplies, including how to handle missing language information. Cover a session whose language has no matching interface translation.
- 2026-12-27T03:45Z On main in bff540715 (the thirty-sixth): each name of a kind of file comes with the language it was found in, or none where the file did not say. Apps knows. What is left is the look at it on an image, in a Turkish session with an English interface.
- 2026-12-27T03:45Z blocked: Waits for an image with the thirty-sixth or a later desktop, to see it in a real Turkish session.
