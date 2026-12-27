---
id: T2240
title: Cosmos — Keep a typed address separate from a page update and a profile switch
status: done
owner: apps-cosmos-address
area: apps
created: 2026-12-27
updated: 2026-12-27T23:12Z
parent: T503
---

## Goal

A page redirects while someone is typing in the address bar or searching in the palette. Personal and Studio both have the same site open. Compare a continued edit, Cancel and Submit before and after a change of profile.

Try the navigation controller with a recording host. Keep this independent of the design review. Leave the lifetime of an unfinished edit open.

## Done when

- [x] Use the existing sample controller and the proposed Kit page updates. Count navigation calls and show the current address, draft and destination profile through a late update, a tab change, a completed or cancelled switch and a return.
- [x] Compare a draft scoped to a page and profile with a shared draft. Check stale submissions and cancellation after a redirect. Leave a repeatable example and identify what needs a real engine or a design choice.

## Log

- 2026-12-27T23:05Z started
- 2026-12-27T23:07Z The earlier controller keys the editor by reported address as well as profile and tab. I will compare it with a shared editor and a page-scoped one, counting commands separately from page reports.
- 2026-12-27T23:08Z I prepared four private controls using the same page connection and generated sites. The fourth also rejects an old callback after a different editor render commits. Kit 46 reports one URL. The proposed separate pending address needs a distinct model.
- 2026-12-27T23:09Z In the first 104 generated cases the address-keyed editor lost eight edits at redirects. Sharing it carried a Personal edit into four Studio submissions. A late Submit to an old loaded page sent no command, but on a blank tab it opened the old destination and restored an older Studio address in all four sample layouts.
- 2026-12-27T23:09Z checked: Use the existing sample controller and the proposed Kit page updates. Count navigation calls and show the current address, draft and destination profile through a late update, a tab change, a completed or cancelled switch and a return.
- 2026-12-27T23:10Z A strict callback guard kept a late cancellation from clearing the next edit. It also rejected four callbacks held across a title-only update, despite the draft being unchanged. I will check whether an action with no state change can strand the next keystroke.
- 2026-12-27T23:10Z Without rearming the guard, six of twelve first keystrokes were ignored after a no-change action. Explicit rearming accepted all twelve, including Cancel on blank and loaded tabs and Submit at the current address. The unguarded sample accepted all twelve too.
- 2026-12-27T23:11Z I reran all four comparisons and matched the recorded output. Without explicitly enabling the next edit after an action that left the input unchanged, the strict guard ignored the next letter in six of twelve bar cases. With renewal all twelve accepted it.
  - The strict guard still discarded four Submit callbacks held through a title change. The trial forced the timing of old callbacks. We need to check actual delivery with Kit.
- 2026-12-27T23:12Z The edit-based guard accepted all four retained Submit callbacks across title-only updates. Both guards kept the 22 intended navigation calls with no stale submit, wrong profile command or stale blank-tab open in the generated cases.
  - Two runs matched across 160 controller cases, 48 follow-up keystroke checks and two examples of the proposed pending address. Native event delivery, changing palette choices and how long to keep unfinished edits remain open.
- 2026-12-27T23:12Z checked: Compare a draft scoped to a page and profile with a shared draft. Check stale submissions and cancellation after a redirect. Leave a repeatable example and identify what needs a real engine or a design choice.
- 2026-12-27T23:12Z I reviewed how the last comparison tracks the current edit, then reran the 160 scenarios, 48 next keystrokes and two pending address examples. The output matched. All four title changes kept the intended submission. All twelve next letters reached the field in this version.
  - The navigation calls came from the sample controller. The test deliberately invoked old callbacks. Actual keyboard delivery, composition and the identity of a palette result after reordering still need the live window.
- 2026-12-27T23:12Z done

## Result

Keeping the edit with its tab and profile protected typing through redirects and a cancelled swipe. The final trial accepted all four submissions after a title change and rejected the simulated stale commands.
The comparison landed in f7f2da092. Native input, reordered palette results and whether to restore a draft on return remain open. Both design previews are unchanged.
