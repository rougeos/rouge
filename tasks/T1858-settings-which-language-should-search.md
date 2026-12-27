---
id: T1858
title: Settings — Which language should search use for names from the session?
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-27
updated: 2026-12-27T00:32Z
parent: T645
---

## Goal

Kit supplies Settings with file type names in the session language. The current useLocale hook describes the available interface translation. With a Turkish session and the English interface the two differ.

In T1855, useDefaultApps received the generated label İzmir. A search for izmir missed it when languageTag returned en. The same matcher found it with tr-TR. Settings must still search translated groups in their display language and treat technical identifiers consistently.

Identify the supported source of the session language for a caller, or the smallest addition needed. Keep this independent of catalog availability.

## Done when

- [ ] Explain how Settings can determine the locale for the labels Kit supplies, including how to handle missing language information. Cover a session whose language has no matching interface translation.
- [ ] Demonstrate with a Turkish session and English interface, plus a fallback case. Tell Apps where to read the value and how it tracks changes. Check the image’s session and the public caller separately.

## Log

- 2026-12-27T00:32Z Two points from the review of T1857, to be part of the answer. Each label and each query is compared by the rules of the label's own language: with English for both, İzmir is missed for izmir, and with Turkish for both, MAİL would find Mail.
  - A list of names can hold some that had no translation and came in another language, without a word on which (comment() in entries.rs). A caller has to know the language of each name, and when the names must be read again.
