---
id: T2959
title: Accounts: the library gives setup and Settings the privacy answers and the personal setup still to do
status: in-progress
owner: kit-coordinator
area: kit
created: 2026-12-31
updated: 2026-12-31T19:58Z
parent: T2945
---

## Goal

Setup asks about location, usage data and error reports, and a person can type a city. The system can now keep these answers with the account, and marks a new account whose personal setup is not finished (T2945).

The library that apps use does not pass them on yet. Until it does, setup cannot save an answer and Settings cannot show one.

A person who changes an answer would also be told that something about their password changed, because the library does not know the new event's word.

## Done when

- [x] Setup makes the first account with the answers in the same step. An answer that was not given stays apart from one that is off.
- [x] Settings reads and changes each answer and the city. Personal setup reads that it is still to do, and ends it.
- [x] A change of privacy is told as that, in the account's list and with no alert. A word that nobody knows speaks of the account, not of the password.
- [x] The stand-in answers all of it, as does an older system without these fields. Apps knows the names.

## Log

- 2026-12-31T12:49Z assigned: t2959-privacy-answers
- 2026-12-31T12:51Z started
- 2026-12-31T12:51Z Names for Apps, in @rouge-kit/system. Start on these; a change is logged here at once.
  - Read: `own.privacy` = { hasLocation, hasUsageData, hasErrorReports: boolean | undefined; place: AccountPlace | undefined }. Always there; undefined is never answered, read as off.
  - `AccountPlace` = { city, name, latitude, longitude }.
  - Read: `own.isPersonalSetupDue`: boolean. A list that could not be read is `unknown`, never false.
  - Change: `accountsService.change({ revision, privacy, isPersonalSetupDue: false })`; name any of them, with or without the older fields.
  - `privacy` = { hasLocation?, hasUsageData?, hasErrorReports?, place? }. `place` is a city or "none" (takes the city away). With hasLocation: true there is no place.
  - Refused: reason `locationOn` for a city while location is on; `notYet` on a system without these fields.
  - Setup: `create({ user, name, language, layout, variant, privacy? }, password)`, privacy as above, without "none".
  - Events: `privacyChanged`, always with isNew false.
  - Stand-ins for an older system: startFakeAccounts(list, onCall, { isWithoutPrivacy: true }), fakeFirstAccount({ isWithoutPrivacy: true }).
- 2026-12-31T12:54Z Renamed, at the coordinator's word; everywhere (own.privacy, change, create, stand-ins). Values and all else stay as logged.
  - hasLocation -> `isLocationOn`
  - hasUsageData -> `isUsageDataOn`
  - hasErrorReports -> `areErrorReportsOn`
- 2026-12-31T13:02Z Pushed 672029d58e on kit/t2959-privacy-answers: checks red first (13 of 13), then green. One whole kit run on both processors started.
- 2026-12-31T13:46Z Whole run 52969427389 on 672029d58e, both processors: unit, unit-rust, pictures, conformance, macOS and every other job green but these.
  - behaviour-8 (both): sound-menu.swipe, a known fault of the base, repaired on kit/joint-86. The behaviour (arm64) sum is red from it.
  - conformance-frames (x86_64): first-frame.entries on the Playback bar entry; another branch on the same base fails the same way.
  - behaviour-6 (x86_64): glide.page.6x8 once (arm64 passed it); that job is running again.
- 2026-12-31T14:10Z behaviour-6 (x86_64) run again: green, glide.page.6x8 passed. What is left red in run 52969427389 is not from this change: sound-menu.swipe (repaired on kit/joint-86) and the Playback bar's first-frame check on x86_64 (seen on another branch of the same base). Head 672029d58e is ready for the coordinator; desktop/ is unchanged, so no desktop run.
- 2026-12-31T14:10Z checked: Setup makes the first account with the answers in the same step. An answer that was not given stays apart from one that is off.
- 2026-12-31T14:10Z checked: Settings reads and changes each answer and the city. Personal setup reads that it is still to do, and ends it.
- 2026-12-31T14:10Z checked: A change of privacy is told as that, in the account's list and with no alert. A word that nobody knows speaks of the account, not of the password.
- 2026-12-31T14:10Z checked: The stand-in answers all of it, as does an older system without these fields. Apps knows the names.
- 2026-12-31T14:11Z Accepted and joined into build 87 (520db00b53). Never tried against the real service: that needs the base's half in the same image. The two must arrive together.
- 2026-12-31T14:18Z The system now says plainly that a city came while location was on (value, field place): the library reads `locationOn` from that, and no longer infers it. Its name and field for apps are unchanged.
  - The invented example lines gave way to the system's own, in accounts-examples.jsonl, held to os/accounts/examples.jsonl once that has them.
  - Red first (1 check), then 644 pass, 54 skipped, typecheck clean. No whole run; it goes with 87's.
- 2026-12-31T14:19Z The service's own answer for a city while location is on is in build 87 (856353551b); the examples are the system's own lines. Both halves are to arrive in image 38.
- 2026-12-31T14:21Z Apps checked build 87 at 856353551b against the service's own examples: 51 local checks pass, and the city's refusal is right. What is left is the check on image 38.
- 2026-12-31T16:01Z No agent is at work on it: the library's part is finished and in build 87. It goes into one image with the base's half (T2945, T2946); closed after it is seen there.
- 2026-12-31T17:41Z No agent is at work on it: the library's part is finished and in build 87, whose whole runs on both processors are going (kit 53009606306, desktop 53009610166). It goes into one image with the base's half; closed after it is seen there.
- 2026-12-31T19:21Z assigned: kit-coordinator
- 2026-12-31T19:58Z On main with the desktop's 87th build (8c1d063d72), green on both processors.
  - Left: seen once with the system's own service, on image 38.
