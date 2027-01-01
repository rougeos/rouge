---
id: T3041
title: Settings: remove a development environment
status: in-progress
owner: apps-coordinator
area: apps
created: 2027-01-01
updated: 2027-01-01T18:23Z
blocked: waiting for the owner's answer
waiting: the owner
parent: T2726
preview: canvas kit/t3041-remove: Apps/Settings/Remove and Stop on one page; Apps/Settings/Removing one in use; Apps/Settings/Removing an idle environment; Apps/Settings/Removing the last environment; Apps/Settings/Removal fails; Apps/Settings/No environments left
---

## Goal

Settings can make a development environment and cannot remove one. Found in the check of images 38 and 39. The system has the call, and it leaves a person’s own folders and files alone.

To be designed with the owner first, beside Stop (T3016):

- Where Remove stands on an environment’s page.
- What the question says before it: what goes (the programs and settings installed inside), what stays (the chosen folders and everything in them), and which linked apps and open terminals lose it.
- What is shown after the last one is removed.
- What happens when something still runs there, or the removal fails.

## Choice

May removing a development environment look and work like this? In Open Preview, press Remove… in “Remove and Stop on one page”, and compare the question in “Removing one in use”. Your folders always stay; what was installed inside is deleted for good.

1. Yes, as shown
2. Yes, but ask for more care, such as typing the name
3. Something should change (say what)

Lean: 1

## Thread

- 2027-01-01T12:05Z agent, iteration 1: You can remove a development environment at the bottom of its page in Settings. It is sample data, nothing on your computer changes.
  - In Remove and Stop on one page, press Remove… and read the question.
  - Removing one in use shows the question when a shell is open and an editor is linked.
  - No environments left is what Settings shows after the last one is gone.

## Done when

- [ ] The owner says that the design is right
- [ ] Removing asks first, names what goes and what stays, and leaves every file of the chosen folders as it was
- [ ] Seen on an installed image, with a linked editor open, on both processors

## Log

- 2027-01-01T11:56Z started: A design is being made ahead, beside Stop (T3016). Nothing lands before the owner has seen it.
- 2027-01-01T12:00Z Design built over sample data on kit/t3041-remove, on top of T3016. Types and the Settings tests pass; stills next.
- 2027-01-01T12:01Z Design ready for the coordinator's look: kit/t3041-remove at 5bba84d7bf, on top of T3016.
  - Settings tests 173 of 173, types clean, structure and style checks pass. Stills looked at; the Mac module for Open Preview is current.
  - Nothing was run against the real service or in a real window.
  - Found: with no environment left, Terminal's empty view speaks of administrator and Developer Mode, which is not the cause.
- 2027-01-01T12:02Z A first design is made, over sample data: Remove… is the last row of an environment’s page, beside Stop (T3016).
  - The question before it is being shortened. It is to say first what is deleted and what stays.
  - After the last one is removed, Settings offers to add one. Terminal’s words for that case are wrong today: T3044.
- 2027-01-01T12:03Z Shorter question, as asked, with new stills. Settings tests 174 of 174, types clean. No preview set.
- 2027-01-01T12:05Z Title back to the fixed 'Remove Environment?' (T286), name in the first sentence. kit/t3041-remove at 6d270d6b42; tests 174 of 174; Mac module current.
- 2027-01-01T12:05Z preview: canvas kit/t3041-remove: Apps/Settings/Remove and Stop on one page; Apps/Settings/Removing one in use; Apps/Settings/Removing an idle environment; Apps/Settings/Removing the last environment; Apps/Settings/Removal fails; Apps/Settings/No environments left
- 2027-01-01T12:05Z asked: May removing a development environment look and work like this? In Open Preview, press Remove… in “Remove and Stop on one page”, and compare the question in “Removing one in use”. Your folders always stay; what was installed inside is deleted for good. (1: Yes, as shown; 2: Yes, but ask for more care, such as typing the name; 3: Something should change (say what))
- 2027-01-01T17:28Z Made ready, nothing landed: kit/t3041-remove-on93 (0638317c3c) is removal alone on desktop 93; joins with T3016 and T2987 are prepared on kit/t3016-t3041-on93 and kit/env-all-on93.
- 2027-01-01T18:21Z kit/t3041-remove-on93 is now e02aa520ac: removal alone did not compile (a missing import and an old type name), fixed; types and 169 tests pass on both processors (53178816896, 53178836986). Joins with T3016 (73dcbd8bc8) and with all three (29f7879464) have the same trees as checked (53173154467, 53173176918). With T3016 in, stills match the preview but for spinner positions. Without T3016 the page has no Stop row and keeps the old hint under Folders. Nothing landed.
- 2027-01-01T18:23Z Ready on desktop 93. What the preview shows is this together with Stop and Restart (T3016), so the two land together (kit/t3016-t3041-on93). If only this one is answered, it waits for T3016, or the owner is shown how it looks alone.
