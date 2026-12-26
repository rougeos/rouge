---
id: T1821
title: Onboarding — Check final choices after a save with no answer
status: done
owner: Setup choices agent
area: apps
created: 2026-12-26
updated: 2026-12-26T22:49Z
parent: T497
---

## Goal

In T1816 the person could press Apply again after a refusal. A lost reply still left Apply blocked even when the helper restarted and the person wanted another keyboard.

Use the Kit hooks and generated readings in a private trial. Test recovery and the final comparison across pages while Kit and OS settle what a caller can promise about a late change (T1820). Leave the setup preview unchanged.

## Done when

- [x] Reproduce the blocked press. Keep each draft through uncertainty, allow a deliberate new press and distinguish its result from an earlier one. Cover replacement, reconnect, an unavailable call and the same choice twice. Never retry automatically.
- [x] Compare the current saved language, keyboard including its variant and time zone with the last reviewed choices before the first account. If a late answer differs, require a new choice or explicit acceptance. Distinguish an absent answer from a missing reading.
- [x] Compare what the service says is active before typing. Report what still needs the window’s actual keymap (T1797). Supply the replay, request counts and limits of the trial.

## Log

- 2026-12-26T22:43Z started
- 2026-12-26T22:43Z I will replay the T1816 guard against Kit 8abc75967. The pinned reader has no isSettled field, so T1820 settlement will be a separate generated input shared between language and keyboard, with a second input for time zone. No app timer.
  - An earlier result on the same question can be hidden by useSystemWrite. I will compare overlapping requests and the current saved values independently.
- 2026-12-26T22:44Z Kit and OS withdrew the proposed settlement field. I will keep the existing public hooks unchanged. The comparison before leaving setup will concern only the latest saved values. No generated settlement signal or guarantee about future changes.
- 2026-12-26T22:45Z Three controls failed at the fresh explicit press with the unmodified T1816 guard. It blocked both the same and a changed choice after unknown, and the same choice after unavailable. The older callback added no request.
  - I will remove these blocks, retain pending and stale guards, and compare saved values separately from each request’s result.
- 2026-12-26T22:46Z The fourth control, changing a value after unavailable, already worked. Strict types and all four same or changed explicit retries now pass in the private comparison. Each retry reached the recorder once.
  - An obsolete reply and a matching disk reading both arrived while the second request was pending. Neither cleared that edit.
- 2026-12-26T22:47Z The replay now passes 11 processes and 17 requests. I corrected a fixture issue where the restarted recorder looked for an already consumed test event. The real Kit client restarted it once and sent no automatic request. A deliberate change after reconnect returned its own refusal.
  - A matching report coexisted with an unknown result. An earlier unknown was hidden while a replacement was pending. After that replacement succeeded, a later generated overwrite was caught on the time zone page.
- 2026-12-26T22:47Z checked: Reproduce the blocked press. Keep each draft through uncertainty, allow a deliberate new press and distinguish its result from an earlier one. Cover replacement, reconnect, an unavailable call and the same choice twice. Never retry automatically.
- 2026-12-26T22:48Z The final comparison detected a changed full locale, keyboard variant and time zone together. A stale acceptance could not accept a newer locale reading. Reviewing each current saved answer cleared the differences without writes. A separate keyboard case needed a deliberate edit.
  - Unknown reading, absent answer and answered without a concrete value stayed distinct. An unreviewed restart draft stayed separate from the saved answer.
- 2026-12-26T22:48Z checked: Compare the current saved language, keyboard including its variant and time zone with the last reviewed choices before the first account. If a late answer differs, require a new choice or explicit acceptance. Distinguish an absent answer from a missing reading.
- 2026-12-26T22:48Z Two final runs matched after the lock wait. Strict types and 12 generated processes passed, with 19 requests received. An additional deliberate press while disconnected returned unavailable directly from Kit and reached no helper. Reconnection caused no automatic writes.
  - The saved keyboard matched while inForce differed by variant, layout or variant position, or was absent. T1797 still needs the window keymap. Run bash build/t1821/replay. The README documents the prior controls, traces and limits. Ready for review.
- 2026-12-26T22:48Z checked: Compare what the service says is active before typing. Report what still needs the window’s actual keymap (T1797). Supply the replay, request counts and limits of the trial.
- 2026-12-26T22:49Z The unchanged T1816 guard failed my deliberate retry with a different keyboard. My replay of the revised trial matched the recorded 12 cases and 19 generated helper requests. The new Kit example in 157040757 documents the same rule. The changes there are confined to the stand-in, tests and README.
  - A late overwrite after a newer press can escape the write result. The comparison caught the changed saved value. No client timer or extra settlement field is needed.
- 2026-12-26T22:49Z done

## Result

The trial allows a deliberate press after a refused, lost or unsent request. It compares the three saved choices at the end and separately checks the layout and variant reported by the service. It never retries an edit automatically.

The readings were generated. T1797 covers the actual window keymap. Installed setup and recovering a real draft remain unverified.
