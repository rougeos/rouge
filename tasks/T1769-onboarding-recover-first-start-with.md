---
id: T1769
title: Onboarding — Recover first start with choices from the installer
status: done
owner: Setup resumption agent
area: apps
created: 2026-12-26
updated: 2026-12-26T20:09Z
parent: T497
---

## Goal

OS T1757 carries suggestions across from the USB stick. Onboarding has to distinguish them from confirmed answers after a restart. Compare the current setup example and the system’s actual computer answers with generated input.

Check what a person is shown on a preinstalled computer, after installing from a stick and after returning to a partially completed setup. Keep the design round and the unimplemented transfer interface separate.

## Done when

- [x] Check missing, unsupported and partial suggestions, confirmed answers that differ, and a delayed earlier reading across restart. Include the supported accessibility choices. A suggestion never completes a step by itself.
- [x] Use generated nonpersonal choices only. Show a replay, list any missing information for OS and distinguish existing behavior from the proposed handoff. No screen changes, account creation or writes to the computer.

## Log

- 2026-12-26T20:02Z started
- 2026-12-26T20:04Z The setup sample keeps choices in memory. The machine list records language, keyboard, time zone and name independently. The image can return a language or UTC before any answer.
  - I will compare an absent list, an empty list and individual recorded choices with separate installer suggestions. The comparison will retain full locales and keyboard variants.
- 2026-12-26T20:05Z The OS first-account candidate already supplies new, not-new and unavailable. Only new permits first setup. A lost confirmation calls for a fresh state reading.
  - The sample has a single French layout. The OS example also supports the oss variant. The comparison uses the full layout and variant pair, and two complete locale names.
- 2026-12-26T20:06Z For all 16 combinations of recorded answers, with and without an explicit offline choice, the same question remained next with or without USB suggestions.
  - Three cold reads kept the confirmed fr_CA.UTF-8 locale and fr keyboard with oss variant over proposed fr_FR.UTF-8 and plain fr. Two late replies could neither reset progress nor reopen setup after not-new.
  - Missing answers wait for a fresh reading. Larger instructions, increased contrast and reduced motion can be offered immediately. An explicit false and an absent choice stayed distinct.
- 2026-12-26T20:06Z checked: Check missing, unsupported and partial suggestions, confirmed answers that differ, and a delayed earlier reading across restart. Include the supported accessibility choices. A suggestion never completes a step by itself.
- 2026-12-26T20:07Z Two replays matched after the lock wait. The same four machine answers cannot show whether Continue offline was chosen, larger text was turned off, or a keyboard edit was pending. A newer confirmed variant invalidated the generated older edit.
  - OS T1757 needs to identify where setup retains these choices and how to read validated suggestions before drawing. Kit can bind to the existing answer and account facts once access is defined.
  - Private replay and comparison notes are in build/t1769. Only generated readings ran. No preview, OS settings, account or service was used.
- 2026-12-26T20:07Z checked: Use generated nonpersonal choices only. Show a replay, list any missing information for OS and distinguish existing behavior from the proposed handoff. No screen changes, account creation or writes to the computer.
- 2026-12-26T20:09Z I replayed the comparison and checked it against the setup sample, the computer answer interface and the first-account check. All 32 comparisons, three fresh starts and two late replies passed. Sent the missing facts to OS for T1757.
- 2026-12-26T20:09Z done

## Result

All 32 generated comparisons kept suggestions separate from confirmed choices. This checks a proposed flow. OS T1757 and Onboarding T497 still have to provide and verify the installed handoff.
