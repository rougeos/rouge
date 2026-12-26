---
id: T1800
title: Files, Preview and Notes — Review the proposed app command format
status: done
owner: Apps command review
area: apps
created: 2026-12-26
updated: 2026-12-26T21:39Z
parent: T1613
---

## Goal

Review the app side of the proposal in spec 38 against current Files, Preview and Notes. What can an app author reuse from a menu command and what information does the proposal still need for a reliable answer?

Use existing code and generated examples only. The permission choices in T1613 remain open. Do not expose an action, open a real window or connect a service.

## Done when

- [x] Trace one concrete example in each app to its actual handler or intended design. Identify which window or document it acts on, when the work is complete and what happens if the target closes or changes. Distinguish shipped and planned behavior.
- [x] Provide a small reproducible comparison over generated inputs where useful. Report the minimum changes needed to the proposal or Kit, and separate owner choices from app requirements. No new app interface or permissions.

## Log

- 2026-12-26T21:31Z started
- 2026-12-26T21:32Z Traced file.open in Files, go.nextPage in Preview and file.newNote in the private Notes candidate. Files currently opens one directory and resets selection. Preview schedules a page read. Notes selects a new blank note in a transaction.
  - Kit invoke returns whether a handler ran. That alone does not establish any of these outcomes. I will compare dispatch and delayed completion with generated inputs and no app access.
- 2026-12-26T21:34Z Generated handlers used the actual registry and three existing command declarations, independently of shortcuts. invoke returned true for a successful transaction, a rejected transaction and a handler that returned early after closure. The private Notes schema allowed the same note ID in two libraries.
  - The real Files controller rejected a late update after another lifetime reused its placement. A simulated page result was retired on document replacement. The checks opened no screen and connected no service.
- 2026-12-26T21:34Z checked: Trace one concrete example in each app to its actual handler or intended design. Identify which window or document it acts on, when the work is complete and what happens if the target closes or changes. Distinguish shipped and planned behavior.
- 2026-12-26T21:35Z Two offline replays matched. The comparison and source references are in build/t1800. Both the current Files Open and private Notes New Note change selection. Passing explicit items alone cannot meet the proposed selection rule.
  - Resolve the current window once, keep the item or document version with the request, and say whether success confirms a write, a read or a frame. Stop cannot promise rollback. T1613 permissions and T1796 shortcuts remain separate.
- 2026-12-26T21:35Z checked: Provide a small reproducible comparison over generated inputs where useful. Report the minimum changes needed to the proposal or Kit, and separate owner choices from app requirements. No new app interface or permissions.
- 2026-12-26T21:39Z I traced all three handlers and replayed the comparison. Dispatch succeeded for an inserted note, a rejected insert and an already closed target. The delayed page reply did not reach a replacement document.
  - OS included the four findings in the proposal in spec 38 at f2573161b. I read that change. T1613 still holds the permission questions.
- 2026-12-26T21:39Z done

## Result

Open in Files clears the current search and selection. The private Notes command selects the inserted note. Offer a folder read or a separate creation action if the selection must stay intact. Preview schedules a page read before it knows whether the page can appear.

The proposal now binds a call to one window and its exact items, including a note’s library. It distinguishes a saved change, a completed read and a displayed result. An unknown outcome calls for a read before retrying. This review exposed no app action and changed no permissions.
