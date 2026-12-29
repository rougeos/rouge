---
id: T2644
title: Screen reader: the second round of what is said twice or not at all
status: done
owner: kit-coordinator
area: kit
created: 2026-12-29
updated: 2026-12-29T22:09Z
parent: T2602
---

## Goal

What the first round of the audit and the later listening left (T2602, T2611, T2635), heard with the real reader and repaired.

- A warning in the question card is read twice (row 14), and the battery's sentence twice as the control center opens (row 15).
- The first arrow in a table or a list chooses the row the reader already stands on, and nobody says that it is chosen now.
- Coming to a list with several rows chosen does not say how many are.
- Not heard at all in the first round: the installer's last pages, the dock by keyboard (T2613), the start-up keys' sentences (T2445).

## Done when

- [x] Each of the five is heard with Orca, with its keys, as a person needs it, once and not twice, on both processors
- [x] Each repair has a check over the bus that is red without it, and nothing looks different on the screen
- [x] The audit's page has the second round, with what is left

## Log

- 2026-12-29T19:04Z started
- 2026-12-29T19:04Z Listening first: temporary walk on kit/t2644-reader-round (our compositor, Orca 50.3 with its keys); hosted jobs gh-52592323124 (arm64) and gh-52592348438 (x86_64).
- 2026-12-29T19:40Z Heard with the keys on arm64 (gh-52593492210, gh-52596686007). Now: the first arrow in a list or table is silent; a list come to with several rows chosen says one row; the installer's last question and end pages say their title only (not the disk, not what is erased, not the start-up keys); the card's description is said twice when it is the dialog that Orca presents (Orca caches it, 50.3 and 51.2); the dock by keyboard is heard as needed. First repairs and forms of the card are being heard.
- 2026-12-29T20:56Z Repairs landed on branch kit/t2644-reader-round and heard with Orca on arm64 and x86_64.
  - Green: arm64 gh-52602183078, gh-52606418259, gh-52608366294 (questions 73 PASS); x86_64 gh-52602201872, gh-52606507509, gh-52609993375 (questions 73 PASS). The older runs' only failures were in checks changed since.
  - Red without the repairs: gh-52602229049 (assistive 3, installer 3 FAIL) and gh-52606484554 (column 1, questions 9 FAIL).
  - The second round is on the audit's page. Still running: x86_64 listening to the dock.
- 2026-12-29T21:11Z x86_64 listening done (gh-52612123601, gh-52606532639): the dock and the question notice as on arm64, the card, battery, lists and installer as repaired. Branch is ready for the coordinator to review and land. No audio was heard: the words are what Orca 50.3 gave to speech; Orca 51.2 was not run.
- 2026-12-29T21:11Z checked: Each of the five is heard with Orca, with its keys, as a person needs it, once and not twice, on both processors
- 2026-12-29T21:11Z checked: Each repair has a check over the bus that is red without it, and nothing looks different on the screen
- 2026-12-29T21:11Z checked: The audit's page has the second round, with what is left
- 2026-12-29T21:15Z Read and joined into kit/joint-76 (5c17a68ba9): lists and tables say how many are chosen, the question card and the control center say nothing twice, and the installer says what its pages say. In the closing runs of the 76th.
- 2026-12-29T22:09Z done

## Result

On main with the 76th (cbe2a7b0b6). The second round of what the screen reader says: how many are chosen, nothing twice, and the installer's pages. What is left stands in kit/docs/proposals/screen-reader-audit.md.
