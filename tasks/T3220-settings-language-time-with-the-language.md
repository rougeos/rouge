---
id: T3220
title: Settings: Language & Time, with the language, the formats and the time zone
status: in-progress
owner: apps-coordinator
area: apps
created: 2027-01-02
updated: 2027-01-02T10:33Z
parent: T3217
---

## Goal

The Language & Time area of the approved Settings (T372): the tabs Language and Time.

The system can change the language, further languages and the formats for an account already (T2170). Whether a person may set the time zone from Settings is asked of OS.

## Done when

- [ ] The language, further languages and the formats are changed from the page, and it says plainly what follows at once and what needs a new sign-in
- [ ] Open apps of ours follow the language at once (T3130)
- [ ] The time zone shows, and can be set if the system allows it
- [ ] Tested on both processors, and seen on an installed image

## Log

- 2027-01-02T09:20Z blocked: Waiting for the list of areas and the tabs from T3218, a matter of hours
- 2027-01-02T09:26Z From OS, read in the code of image 48: language, further languages, formats and keyboard are set with Accounts.Change. Language and formats count from the next sign-in, the keyboard at once. So the page says 'the next time you sign in' and shows a saved choice as waiting until then; the item about open apps following at once falls away.
  - The time zone is shown; setting it comes after T2960, which waits for the owner. No zone by itself, and no switch for 24 hours: the clock follows the formats.
- 2027-01-02T09:34Z unblocked: The frame's list of areas and tabs is pushed (kit/t3218-settings-frame, 9b82c51a5d)
- 2027-01-02T09:34Z started
- 2027-01-02T09:34Z Started on branch kit/t3220-language-time from the frame branch. Reading the design and today's Settings.
- 2027-01-02T09:51Z Language and Time pages built on the branch, with tests on fakes; Settings suite and types pass locally (two older tests fail by chance, on the frame branch too). Next: pictures and window checks.
- 2027-01-02T09:56Z Frame branch merged. Pictures taken (en, de, ko, long text, light and dark, narrow) beside the design's; window checks added, suite 194 of 194. Hosted window checks started on arm64 (53281282274) and x86_64 (53281324080).
- 2027-01-02T10:15Z Frame branch merged again. Window checks on arm64 passed (53282514084 at f42bfd0c5b): 192 checks, no FAIL or UNJUDGED. Waiting for x86_64 (53282548235).
- 2027-01-02T10:21Z x86_64 run 53282548235 passed (exit 0): 168 checks, no FAIL; settings-header UNJUDGED there, the job had no compositor (a second try, 53283429422, could not build one: no libudev in the job's container). arm64 judged it: 192 checks, all pass. Ready for the coordinator's review; nothing marked done.
- 2027-01-02T10:33Z Accepted by the coordinator: Language & Time is in kit/apps-settings, with a window check part of its own; its pictures were looked at, and the README says what it does.
  - Left: saving against the real accounts service on an installed image, and a screen reader.
  - Known: a saved language that the image lacks shows as waiting; the system cannot set the time zone yet (T2960).
