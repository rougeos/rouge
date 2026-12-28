---
id: T1812
title: Task Manager — Keep a quit confirmation tied to the copies the person chose
status: done
owner: Task Manager actions agent
area: apps
created: 2026-12-26
updated: 2026-12-26T22:30Z
parent: T506
---

## Goal

D541 lets a person choose an app group or one running copy. T1369 found that replacing a copy can leave the whole usage reading unchanged. Check what the caller must keep while a Force Quit warning is open.

Use a private controller with generated launch lists and a recorder. Keep the pending design unchanged. Never send commands to real apps. Kit T1151 owns the desktop checks and actions.

## Done when

- [x] Exercise both scopes with the same name, count and usage before and after a replacement. Capture the displayed count and chosen launch identifiers. Show that a later copy cannot become a target, including after the last original exits.
- [x] Check normal Quit, a canceled and a confirmed Force Quit, a partial exit, a refusal, an uncertain outcome and a fresh choice. Record exactly what the caller would send and check for automatic retries.
- [x] Supply a repeatable trial and a control that exposes the substitution. Separate what the caller can check from what needs T1151. Leave any unresolved behavior explicit.

## Log

- 2026-12-26T22:25Z started
- 2026-12-26T22:27Z At 13b70592e the usage reader joins aggregate usage with app names. Kit exposes launches separately. Replacing one launch can leave the entire displayed reading unchanged.
  - I will run the existing reader over generated inputs and record choices separately, leaving changed group membership unresolved for T1151.
- 2026-12-26T22:28Z The private trial passed strict types with the real useRunningApps body and Kit name and launch decoders on 13b70592e. Generated inputs use a plain memo and source lookup, with no renderer, watch or helper. Two distinct app IDs showed the same name, 100 MiB and half a core.
  - The recorder takes an immutable choice. A separate warning identity can be canceled and reopened for that same choice. No changed group is resolved by the trial.
- 2026-12-26T22:29Z Both scopes held the original identifiers for A+B becoming A+C or C+D with count, name and usage unchanged. Looking up the group or ordinal again substituted a new start in all four controls. The private caller recorded zero requests for those four stale choices.
  - Reordering an unchanged group kept A+B. A single B stayed B when its sibling changed. Observed group changes stopped at an explicit difference, with no rule chosen for the survivors.
- 2026-12-26T22:29Z checked: Exercise both scopes with the same name, count and usage before and after a replacement. Capture the displayed count and chosen launch identifiers. Show that a later copy cannot become a target, including after the last original exits.
- 2026-12-26T22:29Z The recorder saw exactly one call for each deliberate Quit and confirmed Force Quit on unchanged targets. Canceled warnings and stale confirmations recorded none. Refusal, an unknown result, unavailable and a lost answer stayed at one call each across subsequent readings and old callbacks. A deliberate new choice made a separate request.
  - In a race after handoff the chosen copy departed before the answer. Only the desktop can check at the point of action. A delayed reply for the first choice could not replace the result of the second.
- 2026-12-26T22:29Z checked: Check normal Quit, a canceled and a confirmed Force Quit, a partial exit, a refusal, an uncertain outcome and a fresh choice. Record exactly what the caller would send and check for automatic retries.
- 2026-12-26T22:30Z Two isolated runs on 13b70592e passed strict types and 27 generated comparisons with 16 recorder entries. Outputs matched apart from the shared lock wait. Replay with bash build/t1812/replay. The private README and run.log cover the four substitution controls and limitations.
  - T1151 still needs trusted copy mapping and authorization, exact recheck at action time and T662 desktop behavior. A sandbox may have multiple units. T1809 tracks ambiguous helper loss. Membership changes remain undecided. Ready for coordinator review.
- 2026-12-26T22:30Z checked: Supply a repeatable trial and a control that exposes the substitution. Separate what the caller can check from what needs T1151. Leave any unresolved behavior explicit.
- 2026-12-26T22:30Z I read the caller and repeated the trial at 13b70592e. All 27 cases and strict types passed. The 16 recorded actions matched. Resolving the row again substituted another launch in all four controls. The caller sent nothing on those stale confirmations.
  - The recorder stops at a membership difference. The desktop must still verify the chosen launches at action time. There was no live quit.
- 2026-12-26T22:30Z done

## Result

The private caller preserved the original launches across changes and made no automatic retries. Rebuilding the targets on confirmation chose a new copy in all four controls. The 27 generated checks stop before desktop action. Kit T1151 and T662 remain open.
