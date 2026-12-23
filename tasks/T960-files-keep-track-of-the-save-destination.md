---
id: T960
title: Files — Keep track of the Save destination while confirming a replacement
status: done
owner: Files transfer agent
area: apps
created: 2026-12-23
updated: 2026-12-23T18:20Z
parent: T659
---

## Goal

Check what Files knows about the destination when it shows a Save name or asks to replace an existing file. T946 observes a selection in Open. Typing or accepting a suggested Save name does not select a row.

Use a generated Home and the internal chooser. Try an identity check against the full listing, including when a filter hides the existing file. A new file appearing after a check for absence must be distinguishable from an unchanged destination.

This trial supplies evidence for Kit T935. It does not decide T929 or give an app access.

## Done when

- [x] Reproduce a changed file, a new name taken, a missing file and a changed parent before confirmation. Distinguish identity unavailable from an error. Check typed and suggested names and delayed replies.
- [x] Compare when to observe the name and folder. Measure calls and elapsed time during typing. Verify that edits, navigation, cancellation and concurrent choosers keep the results separate.
- [x] Review the evidence with Kit and record the next step in T659. Leave the choice of response on replacement in T929.

## Log

- 2026-12-23T18:14Z started
- 2026-12-23T18:14Z The existing Save confirmation checks the full folder snapshot and explicit Replace. Its selection identity callback only handles Open. T946 observeChoice requires every name to be listed, so an absent draft cannot currently receive Kit’s typed missing result. Testing a one-name check using the existing stamp and path validation in scratch.
- 2026-12-23T18:16Z Generated Linux arm64 fixtures distinguished an identified file, a missing name taken, same-name replacement, removal and a new parent at the same path. Used the actual Kit identity module from T941, with synthetic unavailable and failed responses kept separate.
  - One exact-name observation took about 0.25 to 0.28 ms median in a warm private tmpfs. An identity read on every edit of a 24-character name took 24 calls and about 6 to 7 ms. Checking existing exact matches during typing and a settled absent name once took one call in the same fixture. Testing the remaining pre-observation races.
- 2026-12-23T18:18Z The prefix control found a drawback to checking each exact listing hit. With every prefix on disk this made 24 calls. Two modeled pauses and the final draft required three calls and 0.80–0.83 ms median. A single check on first Save intent took 0.28–0.31 ms. Resolved suggestions needed one check at 0.23–0.27 ms after the listing.
  - Both correctness traces repeated five times. Mid-read changes discarded all four old answers. Draft changes, a visit, caller loss and concurrent choosers kept evidence separate. Zero generated Home descriptors remained between checks. The full listing still required Replace for a file hidden by a controlled filter.
  - For review, extend the stamped observation for one Save name. Capture a resolved suggestion when the folder is ready. Use a settled typed draft or flush on first Save intent before Replace. Never substitute a refreshed listing for earlier evidence. The Kit handoff is simulated. T929 stays open.
- 2026-12-23T18:18Z checked: Reproduce a changed file, a new name taken, a missing file and a changed parent before confirmation. Distinguish identity unavailable from an error. Check typed and suggested names and delayed replies.
- 2026-12-23T18:18Z checked: Compare when to observe the name and folder. Measure calls and elapsed time during typing. Verify that edits, navigation, cancellation and concurrent choosers keep the results separate.
- 2026-12-23T18:18Z blocked: Waiting for Apps review and Kit coordination on T935 and T659.
- 2026-12-23T18:20Z Read the controlled changes, deferred answers, folder counts and timing table. A listing hit on every prefix of the draft still caused 24 reads. Keep one observation for the settled name and flush it on the first Save action before Replace. An identity check cannot attest to the period before the first read.
  - Sent the results and the proposed timing to Kit in message 7688 and recorded the next step in T659.
- 2026-12-23T18:20Z blocked: Waiting for Kit to review when the Save observation is taken and the proposed handoff in T935.
- 2026-12-23T18:20Z unblocked
- 2026-12-23T18:20Z Kit confirmed the timing and the typed handoff in message 7689. A new name must still be missing. When Replace refers to a listed file, keep its original observation. Pass each kind intact to Kit. The trial withheld a simulated error and did not exercise the actual handoff.
- 2026-12-23T18:20Z checked: Review the evidence with Kit and record the next step in T659. Leave the choice of response on replacement in T929.
- 2026-12-23T18:20Z done

## Result

In generated folders a single check took 0.23 to 0.31 ms, against about 6.5 ms when reading after each of 24 keystrokes. Five repeats kept both dialogs independent and released all folder handles. The comparison detected a newly occupied name, removal, replacement and a different parent.

Kit accepted the timing. The handoff was simulated. No app received access and T929 remains open.
