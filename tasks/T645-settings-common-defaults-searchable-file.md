---
id: T645
title: Settings — Common defaults, searchable file types and direct links
status: in-progress
owner: apps coordinator
area: apps
created: 2026-12-23
updated: 2026-12-28T02:43Z
blocked: Waiting for the T372 design and the installed Settings launch to check the default across restarts. Kit T1290 covers changing viewers.
parent: T572
---

## Goal

Show common defaults and a searchable list in Settings. Apps can invite someone to the relevant choice in Settings. The person changes it there.

Keep the same values as Files. Coordinate with Kit T372 for the design and T625 for the chooser.

## Done when

- [ ] Design the common shortcuts and searchable list with the owner, including an unavailable saved app.
- [ ] Open the requested choice from an app while Settings is running and from a fresh start. An invitation alone changes no preference.
- [ ] Verify explicit choices from Files and Settings agree after restart.

## Log

- 2026-12-23T06:17Z The Settings design agent has the owner’s direction. T646 covers how a requesting app can reach a specific setting.
- 2026-12-23T06:23Z The Settings designer added the common shortcuts, searchable list and links to individual choices to the T372 page map. The visible layouts still await their design review.
- 2026-12-23T06:39Z Reviewed Kit’s T646 proposal. Apps agrees to the public page name apps.defaults and an optional file or link kind, separate from the page layout. A missing kind can fall back to the defaults page. The route and caller policy await review.
- 2026-12-23T09:00Z The image supplies text-kinds.list for file types such as scripts and JSON (OS T576). Settings and Files need the same Kit interpretation of those types. Do not copy that list into an app.
  - Asked Kit T625 about explicitly saving today’s only viewer before installing a second. An inferred choice can disappear as the installed apps change. An explicit choice must survive.
- 2026-12-23T09:01Z Kit confirmed that a saved choice must be distinct from a default inferred from one installed app. If preferences cannot be read, show that problem separately from an unavailable app and leave the preferences untouched. Kit will read the OS text-type list.
- 2026-12-23T09:03Z Kit confirmed the proposed result fields for T625. defaultFrom distinguishes a person, the image and the sole installed app. choicesUnreadable disables changing the preference, while savedAppUnavailable allows choosing a replacement. A text editor appearing for a script still saves the choice for the script type itself.
- 2026-12-23T19:37Z started
- 2026-12-23T19:37Z Kit T646 has landed. T998 checks the receiving logic for a first and later invitation. Keep the actual page with T372 and use the same source of defaults as Files. No change to a preference on opening.
- 2026-12-23T19:38Z Settings receives a kind without a file. The public Kit calls currently take file paths. Asked Kit for the list and the effective choice by kind in T999. T575 remains separate for Reset.
- 2026-12-23T19:51Z D234 settled the invitation contract. Updated the older D506 cross-reference and Settings spec. The controlled receiver b5791ba6a passed 15 local tests and is queued with Kit. The system lookup in T999 and an installed Settings launch are still open.
- 2026-12-23T20:05Z T1009 showed why a failed read cannot stand in for an empty list. I repeated the recovery check through the two public Kit readers. Loading and failure now hide earlier results in the trial. T1012 connects the controller and keeps the current invitation through retry.
- 2026-12-23T20:34Z The invitation, search and missing-viewer cases are in the combined Kit branch. T1012 awaits T999 there. A designer still needs the result in the T372 Settings window, and the installed default and reset need a real session.
- 2026-12-23T20:34Z blocked: Waiting for the T372 design, Kit T999 with T1012 and the installed Settings launch to check the default across restarts.
- 2026-12-23T21:04Z Kit T625 now proposes saveDefaultApp at 6a43907ff. T1043 connects the Settings controller to that call with generated responses. No new preference on opening a page or following an invitation. Reset remains with T575.
- 2026-12-23T21:21Z Kit T1051 can report an unrelated default change even when the selected choice was saved. T1043 will check that the entire list refreshes after either success or failure. Keep the outcome available to the page and never restore another choice automatically.
- 2026-12-24T06:49Z T999, T1012 and T1043 are on main. The design and installed checks remain. T1291 compares Settings with the changed viewer from Files T1288, before Kit T1290 settles the shared behavior.
- 2026-12-24T06:49Z blocked: Waiting for the T372 design and the installed Settings launch to check the default across restarts. Kit T1290 covers changing viewers.
- 2026-12-24T06:53Z The T1291 replay found that looking up an alias can reveal a new viewer while Settings keeps the old name for that file type. T1293 will recheck the list before allowing that choice. Kit T1290 separately covers a change after the last read.
- 2026-12-24T13:02Z T1454 verified the installed default reader and writer on arm64. Files and Settings agreed on five readings across three processes. A private test preference returned to the same saved choice. Clearing it remains untested.
- 2026-12-24T13:39Z T1475 checked 12 pairs of new reads on arm64. Without an explicit choice one remaining viewer was inferred. When the saved viewer disappeared, both apps reported it missing and did not silently choose its replacement.
  - Both readers used it again on return. The single choice remained byte-identical. Live updates and a way to reset a choice remain separate.
- 2026-12-27T00:07Z T1855 reproduced a mismatch between generated Turkish file type names and the English tag from Kit’s interface. With that tag, izmir missed İzmir. The same matcher found it with tr-TR. T1858 asks Kit how to choose the locale. Technical file identifiers and extensions stayed searchable.
- 2026-12-27T00:19Z In T1861 an English interface missed İzmir for izmir. Using Turkish rules for all labels also matched English Mail for MAİL. A private comparison kept translated groups in the message language and matched file types using the supplied session language.
  - Keep technical keys independent of either language. T1858 needs to cover untagged names and when to refresh the list.
- 2026-12-27T02:41Z Kit T1858 in the upcoming combined run provides nameLanguage for each kind. I read the contract in d646c0999. For an untagged kind use the interface language, as for translated groups. A change of session language takes effect on a new session. Keep technical identifiers exact.
- 2026-12-28T02:43Z T1291 reproduced 30 cases in which a readback could miss a replaced viewer. With Kit T1290, recheck the displayed viewer when committing a default from the list or an invitation. Verify after restart.
