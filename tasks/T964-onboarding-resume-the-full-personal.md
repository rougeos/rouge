---
id: T964
title: Onboarding — Resume the full personal setup after a restart
status: done
owner: Apps setup agent
area: apps
created: 2026-12-23
updated: 2026-12-23T18:27Z
parent: T497
---

## Goal

The original setup trial saves app choices in SQLite, but the larger T497 sample keeps its current screen in memory. Rehearse restoring the personal choices shown in the full sample, including a partial selection.

Use only generated answers in a private trial database. Treat changes made through Settings as already saved facts. T864 remains open, so keep the ordering of network and time zone independent of the trial. Leave the registered design as it is.

## Done when

- [x] Reopen after each restart point, including a changed appearance, the choice of apps, skipped accounts, an unfinished selection and Back. Keep two generated accounts separate. Derive the next applicable question without a stored step number.
- [x] Measure synchronous publication to two readers, rollback and resumption across a changed order of questions. Use existing Kit and T497 code where possible. Do not store secrets, actual accounts, credentials or transient controls.
- [x] Review the evidence in T497 and identify any missing OS or Kit behavior. Keep the design, real settings writes and sign-in division separate.

## Log

- 2026-12-23T18:23Z started
- 2026-12-23T18:23Z Read D501 and the two T497 samples. FirstRun stores appearance, picture viewer, Mail and Calendar choices and backup in memory. The earlier SQLite sample uses apps for a different question, the account features. Keeping those meanings distinct and using the earlier model for its own controls. No machine or sign-in facts are part of this trial.
- 2026-12-23T18:25Z A first replay passed 38 process exits around answer changes with two separate generated SQLite files. A pre-commit exit on Continue restored the earlier draft. An immediate exit after Back restored the open edit, and cancelling returned to the unfinished checkbox choice. Existing T497 code handled checkbox drafts and explicit Skip.
  - Two independent Kit queries both saw each complete local transaction before it returned. A rollback notified neither. A second connection updated a synthetic shared choice while an edit was open. The old edit was withheld without losing the draft.
- 2026-12-23T18:27Z checked: Reopen after each restart point, including a changed appearance, the choice of apps, skipped accounts, an unfinished selection and Back. Keep two generated accounts separate. Derive the next applicable question without a stored step number.
- 2026-12-23T18:27Z checked: Measure synchronous publication to two readers, rollback and resumption across a changed order of questions. Use existing Kit and T497 code where possible. Do not store secrets, actual accounts, credentials or transient controls.
- 2026-12-23T18:27Z Two replays matched across 43 exits each, 8 before commit and 35 after. This checks process interruption only. Back twice from a Mail draft retained both open edits. Cancel twice restored Mail. Reversing the edits in question order changed which resumed first with the same three drafts.
  - Two local readers saw both choices before return. Warm private SQLite median and p95 were 0.023 and 0.035 ms for 100 transactions, 0.055 and 0.070 ms for 100 reopens. A second connection required a refresh. External detection latency and power loss were outside this trial.
- 2026-12-23T18:27Z blocked: Awaiting Apps review for T497. The design, real Settings ownership and T864 remain open.
- 2026-12-23T18:27Z Reviewed the replay and recorded the outcome in T497. Kit publishes both local choices before the writer returns. An external Settings change still needs a refresh. A draft can be kept separately when the shared choice changes.
  - Reordering two open edits exposed an ambiguity without losing any answer. No new Kit primitive was needed for this local trial. Real Settings and the OS handoff are outside it.
- 2026-12-23T18:27Z checked: Review the evidence in T497 and identify any missing OS or Kit behavior. Keep the design, real settings writes and sign-in division separate.
- 2026-12-23T18:27Z done

## Result

Two rehearsals of 43 process exits each preserved the personal drafts and kept both generated users separate. Rolling back changed neither reader. After a reorder, answers alone cannot say which of two edits was opened last.

The results are in T497. The full sample, installed Settings and the sign-in boundary are still under review.
