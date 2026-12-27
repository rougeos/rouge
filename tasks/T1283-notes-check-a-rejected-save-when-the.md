---
id: T1283
title: Notes — Check a rejected save when the session ends
status: done
owner: Files actions agent
area: apps
created: 2026-12-24
updated: 2026-12-24T06:38Z
parent: T978
---

## Goal

OS T859 confirms that the entry in the sign-out list decides whether the person gets a question. An ordinary end of session still reaches the app. T1259 protects a local Quit but can leave the last edit in memory.

Compare what Notes reopens after a rejected edit and a session end. Check whether the ordinary database can safely accept the draft when a temporary failure clears. The decision about creating a second file stays in T977.

## Done when

- [x] Exercise an ordinary saved edit, a temporary refusal, a continuing refusal and a changed or deleted note. Include another editor. Reopen the generated library from disk and compare the content without disclosing any note text.
- [x] Compare the current controller with one private bounded attempt only if the original database is available. Protect newer edits, preserve explicit discard and do not duplicate notes. Document timing against the closing allowance, unresolved risks and what remains for T977.

## Log

- 2026-12-24T06:31Z started
- 2026-12-24T06:32Z The private Notes controller keeps only an editor token in its count reporter. Calling Retry at session end would ask Kit to start work after closing began. Retry for a conflict can also insert a new note.
  - Testing one conditional database UPDATE per retained, unambiguous draft against a no-handler control. The private trial will use the already open connection and keep zero busy wait.
- 2026-12-24T06:34Z All 34 initial runs reopened in a fresh process. With a released writer or restored page limit the current controller reopened only the prior edit. The isolated attempt restored the last draft, including a same-turn end before render.
  - Blocked or full writers still failed. A second library recovered independently. Changed, deleted or deselected notes kept their stored state. A conflict or two pending drafts of one note did not create another row.
- 2026-12-24T06:34Z checked: Exercise an ordinary saved edit, a temporary refusal, a continuing refusal and a changed or deleted note. Include another editor. Reopen the generated library from disk and compare the content without disclosing any note text.
- 2026-12-24T06:36Z All 39 generated writer and reopen comparisons passed. JS session-end dispatch to acknowledgement took 0.64–7.37 ms in the private pass versus Kit’s 200 ms allowance. Real delivery delays and blocked disk I/O remain unmeasured.
  - A synthetic adapter reusing a deleted note’s ID and revision exposed an overwrite with the usual revision guard alone. Matching the original text too prevented that overwrite. Current Notes creates random IDs.
  - The private attempt wrote only to the existing database. Persistent refusal, competing drafts and abrupt termination still need separate treatment. T977 remains open.
- 2026-12-24T06:36Z checked: Compare the current controller with one private bounded attempt only if the original database is available. Protect newer edits, preserve explicit discard and do not duplicate notes. Document timing against the closing allowance, unresolved risks and what remains for T977.
- 2026-12-24T06:38Z Replayed 39 generated cases. The conditional pass took at most 1.02 ms here. Restored space or a released lock let it save a draft. A persistent refusal or ambiguous drafts could still leave edits only in memory. Neither a paused disk nor a native sign-out was tested.
- 2026-12-24T06:38Z done

## Result

A single write to the existing library can recover some drafts after a transient failure. It must leave newer notes, deleted notes and competing drafts alone. No app change landed. T977 still covers separate recovery and T978 the Notes window.
