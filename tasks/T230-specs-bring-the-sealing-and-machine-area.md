---
id: T230
title: Specs: bring the sealing and machine-area sections in line with what is built
status: done
owner: t246-signers
area: os
created: 2026-12-19
updated: 2026-12-25T15:30Z
---

## Goal

The specs say what is built and what is only designed, where the sealing page (os/docs/sealing.md) found them out of date

## Done when

- [x] Spec 04 sections 1.3, 3.6 and 8.4, question Q110, the record of D110 (the mode without a TPM is not built),
  - spec 21 section 2.7 (two kernel arguments listed as ours that are not on the command line, one of them from a newer systemd) and the note on integrity test T10 each match the code or say plainly what is not built

## Log

- 2026-12-19T01:26Z assigned: coordinator
- 2026-12-19T01:31Z assigned: coordinator
- 2026-12-25T15:27Z assigned: t246-signers
- 2026-12-25T15:27Z started
- 2026-12-25T15:27Z Started: each named section against origin/main 41cbbe21c; a patch in build/t230, no branch.
- 2026-12-25T15:29Z Patch ready for review in build/t230/specs.patch: spec 04 (1.3, 3.6, 8.4), Q110, the D110 record, spec 21 (status, 2.9, 3.3, 8, 9.1). Spec 21 2.7 already matched. It also applies on base/joint-1. Not committed.
- 2026-12-25T15:30Z checked: Spec 04 sections 1.3, 3.6 and 8.4, question Q110, the record of D110 (the mode without a TPM is not built),
- 2026-12-25T15:30Z done

## Result

The state model and the start-up security spec now say what is built and what is only designed. Each statement was compared with the code on main.

- What had been wrong: the state model said that no protected area existed and that people came from the image. Both have been built for days.
- The start-up spec named a way of checking updates that cannot work with our updater. It now names the one being built (T1546).
- A computer without a security chip: the page points to the later decision (D188), a separate variant. That variant is not built.
