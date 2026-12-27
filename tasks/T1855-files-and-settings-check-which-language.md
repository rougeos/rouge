---
id: T1855
title: Files and Settings — Check which language governs names after sign-in
status: done
owner: Session language agent
area: apps
created: 2026-12-26
updated: 2026-12-27T00:05Z
parent: T658
---

## Goal

OS T1776 brings a person’s language to their session. Files chooses a default collator and folds text during search. Settings passes the language supplied by Kit to its default apps search. Check the existing behavior when the person and the computer use different languages.

Use the actual app functions on generated names in fresh, isolated workers or processes. Preserve the current designs and locale rules. No change to the host, system settings or personal files.

## Done when

- [x] Trace which values reach the two callers from OS T1776 and Kit. Include language-sensitive case pairs, a name with combining characters and ordinary names. Check ordering, matches and the exact identity of a result across Files and its chooser.
- [x] Report any disagreement with a repeatable example. Separate a missing Kit facility, a policy choice and an app defect if found. Distinguish the generated local environment from installed Linux.

## Log

- 2026-12-26T23:59Z reworded item 1 of 'Done when'; it was: Trace which values reach the two callers from OS T1776 and Kit. Use at least one language-sensitive case pair, a contact with combining characters and a control with ordinary names. Check ordering, matches and the exact identity of a result across the Files browser and its chooser.
- 2026-12-27T00:00Z started
- 2026-12-27T00:01Z OS T1776 passes the chosen language in LANG through the session. In five isolated Node processes the default collator followed the generated LANG, including Turkish and Swedish.
  - Files and the chooser call the same folderRows. Settings passes the language of Kit messages, currently English or English pseudo-localization, to its search. Checking case pairs and exact identities through both paths.
- 2026-12-27T00:03Z The Turkish child process exposed a runtime distinction before importing Kit. The default collator reported tr-TR, yet implicit lowercase changed IRIS to iris. Explicit tr-TR yielded ırıs. With IĞDIR, both forms yielded ığdır.
  - The same result held with the JIT disabled. I will keep this control separate from the test of caller language selection.
- 2026-12-27T00:03Z Across seven isolated language combinations, Files and the mounted chooser agreed on all nine searches. Each chooser returned all five tested keys byte-for-byte, including separate composed and decomposed spellings and a label unlike its underlying name.
  - In Turkish, Files found İzmir for izmir. Settings missed it with the current Kit message tag en and found it with explicit tr-TR in the same matcher. MIME and extension queries stayed stable.
  - Swedish placed Ängel after Zulu, German before it. Settings retained the supplied kind order.
- 2026-12-27T00:03Z checked: Trace which values reach the two callers from OS T1776 and Kit. Include language-sensitive case pairs, a name with combining characters and ordinary names. Check ordering, matches and the exact identity of a result across Files and its chooser.
- 2026-12-27T00:04Z Two final runs matched. Replay and source references are in build/t1855.
  - Kit needs to clarify the locale for session data independently of translated messages. Files can test explicit case mapping for both query and name. Matching canonically equivalent spellings remains a separate policy question.
  - The image uses a different Node and ICU combination. Confirm the launched app environments, runtime case mapping and native MIME comments there before attributing any problem to installed sign-in.
- 2026-12-27T00:04Z checked: Report any disagreement with a repeatable example. Separate a missing Kit facility, a policy choice and an app defect if found. Distinguish the generated local environment from installed Linux.
- 2026-12-27T00:05Z I verified the checksums and reran the comparison. All seven environments reproduced the recorded readings, including the different order for Ängel, both Turkish cases and the two spellings of Café. The comparison used generated labels and a simulated Kit host.
- 2026-12-27T00:05Z done

## Result

Files and the chooser agreed on 63 searches. All 35 selections kept the exact key. In Turkish, search missed IRIS for ırıs. Settings searched session labels with the English interface tag and missed İzmir for izmir. T1857 follows Files. The installed runtime and native labels still need checking.
