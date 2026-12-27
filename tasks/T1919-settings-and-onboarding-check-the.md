---
id: T1919
title: Settings and Onboarding — Check the network service examples against each screen
status: done
owner: Network app agent
area: apps
created: 2026-12-27
updated: 2026-12-27T02:37Z
parent: T498
---

## Goal

OS T898 published its network interface and sample messages. Check that the data Kit T1897 will expose can distinguish what a person needs during setup and later in Settings. Use the published examples and existing app designs.

Trace a delayed or lost join reply, a connection whose password was not saved, an offline setup and a saved list changed elsewhere. Keep the two screens independent of the menu. No live network changes or visual work.

## Done when

- [x] Map the relevant examples to the two screens. Check a missing service, a missing radio, a lost reply, a refused change and a newer connection.
- [x] Demonstrate which state can be recovered after restart and where the service or Kit needs more information. Send any missing cases to the Apps coordinator.

## Log

- 2026-12-27T02:32Z started: Reading the published T898 examples at 7c0a9b725 alongside the Settings and Onboarding designs. This is an offline contract check.
- 2026-12-27T02:33Z Compared the published network interface with T372 at 710527d381 and T497 at f16e754931.
  - Settings keys nearby rows by display name, which can collide. Kit needs Name.bytes plus security and the saved network identifier. The global Ask to Join New Networks control has no matching call.
  - The setup preview infers online status from a sample choice. The live page needs the separate Internet state. The explicit offline choice belongs in setup progress.
- 2026-12-27T02:34Z The offline fixture check passed six groups, skipping the two requests that carry sample secrets. The cases use the published examples only.
  - Lines 1–7 show valid states with and without a radio. No state file is unknown or unavailable. Lines 10–13 and 18–20 separate a current Wi-Fi link, another join, cable and Internet.
  - Lines 33–34 alone say whether the replacement password was saved. After a lost reply, read the current state and available list again. No automatic retry or claim that the password changed.
- 2026-12-27T02:34Z checked: Map the relevant examples to the two screens. Check a missing service, a missing radio, a lost reply, a refused change and a newer connection.
- 2026-12-27T02:35Z A fresh reading of example 10 cannot recover which of replies 33 and 34 occurred. Setup can separately restore its explicit offline answer from private progress (T1757 and T1845). Read the current connection again at sign-in.
  - ListSaved at line 41 has list revision 41. Change uses row revision 12. A later list at 42 is missing from the fixtures. Refused changed or an outdated list needs another read.
  - Sent the coordinator the remaining ambiguity in Join for a network saved by another window. The two declared reply shapes differ. The offline comparison and seven checks are in build/t1919.
- 2026-12-27T02:37Z OS clarified Join at 75b62577b. All eight offline checks passed using fixture names. The replay skipped both requests carrying sample secrets.
  - The join-done-saved-already-password-not-saved reply retains the network identifier and sets password_saved to false. An unsaved open connection instead has no identifier and sets password_saved to true.
  - A fresh State or ListSaved cannot recover this result after a lost reply. Read both again where supported and leave the save outcome unknown. Updated the comparison and check log in build/t1919.
- 2026-12-27T02:37Z checked: Demonstrate which state can be recovered after restart and where the service or Kit needs more information. Send any missing cases to the Apps coordinator.
- 2026-12-27T02:37Z I repeated the eight checks on 75b62577b and compared the four changed success replies with the first contract. The examples cover all combinations of profile ID and password result. OS corrected the ambiguity during this review. The live service and a real restart remain untested.
  - I passed the screen requirements to Kit T1897 and the two unsupported prototype controls to the Settings design agent.
- 2026-12-27T02:37Z done

## Result

Keep connection, Internet availability and the explicit offline setup choice separate. Read current state again after a lost reply. The reply alone tells whether the new password was kept. Refresh the saved list when its version changes and use the individual network’s version when editing it. The published examples passed an offline review.
