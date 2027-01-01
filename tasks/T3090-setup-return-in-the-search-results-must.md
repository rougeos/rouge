---
id: T3090
title: Setup: Return in the search results must not go on with the old time zone
status: done
owner: kit-coordinator
area: kit
created: 2027-01-01
updated: 2027-01-01T18:31Z
parent: T3071
---

## Goal

Since desktop 93, Return in a list with nothing chosen presses the default button (T3071). In Setup this has a side effect, found by Apps in the code and not tried yet.

A person searches for "Tokyo", goes to the results with the keyboard and presses Return. Before, the first result was chosen. Now Continue is pressed, with the time zone that was set before. They go on with the wrong zone and are not told.

The search for a place under Privacy does the same: Return continues, and no city is chosen.

The repair is in Setup: while the search holds words and none of its results is chosen, Continue is not the default button (`setupPanel.tsx`, `zonePicker.tsx`, `setupPrivacy.tsx`).

## Done when

- [ ] Time zone: with words in the search and none of its results chosen, Return in the results chooses the first and does not continue, in a check with real keys that is red before
- [ ] Privacy, search for a place: the same
- [ ] With a result chosen, or no search, Return continues as today, and Continue can be pressed with the pointer at any time
- [ ] Every other screen of Setup and of our apps with a search over a list beside a default button is looked at for the same

## Log

- 2027-01-01T18:31Z done

## Result

Nothing was built here. The same work is T3089, in area apps, which was made at the same moment; what this task knew is written there.
