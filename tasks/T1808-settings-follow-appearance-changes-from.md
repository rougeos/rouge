---
id: T1808
title: Settings — Follow appearance changes from another window and restore a default
status: done
owner: Settings appearance agent
area: apps
created: 2026-12-26
updated: 2026-12-26T22:15Z
parent: T498
---

## Goal

Kit T1732 gives Settings and the desktop the same source for dark mode, accent, contrast and motion. Use that public source in a private controller to compare two open readers when someone changes one setting or clears it.

Use generated answers. Keep the pending Settings design in T372 and all real preferences unchanged.

## Done when

- [x] Check all four values, including an explicit false and a return to the default. Show that one edit writes only one key. During a delayed reply, change a different value from the other reader and check what both see.
- [x] Check a stale handler, refusal, an unavailable service, a lost reply and a fresh reader. Count writes and show what the controller can confirm without resending an edit. Provide a reproducible comparison and limits on an installed desktop.

## Log

- 2026-12-26T22:08Z started
- 2026-12-26T22:09Z The desktop reads colorScheme in useDarkMode and contrast and motion in useAccessibility. Turning an aid off there clears its key. Settings must preserve the distinction between a default and an explicit false.
  - Kit’s generic test helper echoes a one-key write as the whole answer. The Rust watcher publishes the understood settings together. I will measure that difference and use a separate generated full reading for the two-window cases.
- 2026-12-26T22:11Z The private controller typechecked. With two mounted readers and the desktop’s actual Dark Mode and Accessibility hooks, 12 recorded writes each named one key. Explicit motion false survived until the desktop cleared it. All four resets used null on the wire. One helper stayed open until the last reader left.
  - A callback before React committed a new reading, a later obsolete callback and a callback after unmount all sent nothing. The unmodified generic fake separately dropped three unrelated keys by echoing a one-key write. I am checking two independent helper timelines next.
- 2026-12-26T22:11Z With separate Kit family instances and controlled full readings, one delayed accent edit kept the other reader’s explicit motion false. A delayed contrast reset kept its choice of light mode. No unrelated value was reverted.
  - A late success could not overwrite a newer observed accent. Before a change was delivered, two readers could still submit the same key. Both ended on the last applied value. The source exposes no revision for a conditional write.
- 2026-12-26T22:11Z checked: Check all four values, including an explicit false and a return to the default. Show that one edit writes only one key. During a delayed reply, change a different value from the other reader and check what both see.
- 2026-12-26T22:12Z Both full runs matched after excluding lock time. There were 12 one-key requests in the shared-reader trial, eight in the independent trials and three in the failure cases. The generic helper control had one.
  - On a lost reply Kit reported unavailable and restarted the reader. A matching observation after restart could not identify which writer made the change. The controller retained an unconfirmed result and sent no automatic retry. A fresh reader inherited no action state.
  - Replay, protocol examples and limits are in build/t1808. File locking, durable writes, the portal and the installed desktop remain unverified.
- 2026-12-26T22:12Z checked: Check a stale handler, refusal, an unavailable service, a lost reply and a fresh reader. Count writes and show what the controller can confirm without resending an edit. Provide a reproducible comparison and limits on an installed desktop.
- 2026-12-26T22:13Z I matched the replay on e3cdea037. With the upcoming Kit T1780 reader at 8f5fee070 the private controller fails strict types at the response field. The shared refusal type also admits unknown and notKept. The shipped automatic brightness controller passes that type through unchanged.
  - Check the private response mapping on both versions before reuse. Keep an uncertain response distinct from a refusal.
- 2026-12-26T22:13Z unchecked: Check a stale handler, refusal, an unavailable service, a lost reply and a fresh reader. Count writes and show what the controller can confirm without resending an edit. Provide a reproducible comparison and limits on an installed desktop.
- 2026-12-26T22:14Z Reproduced TS2322 at the private response field on Kit 8f5fee070. The public refusal union now covers computer settings too. I will preserve the typed refusal and give uncertain results a separate response without assuming the appearance helper emits the new tags.
- 2026-12-26T22:15Z The corrected private controller passed strict types and all generated checks on both e3cdea037 and 8f5fee070. Results matched after excluding pin and lock time. The response keeps unknown and unavailable unconfirmed and exposes the original typed refusal.
  - Both revisions returned unavailable on appearance helper loss. The T1780 change opts computer answers into unknown on loss. Neither computer-specific result was injected into the appearance transport. The three failure-case writes had no retries. Both replay options are documented in build/t1808.
- 2026-12-26T22:15Z checked: Check a stale handler, refusal, an unavailable service, a lost reply and a fresh reader. Count writes and show what the controller can confirm without resending an edit. Provide a reproducible comparison and limits on an installed desktop.
- 2026-12-26T22:15Z I reran the revised controller against Kit 33 on e3cdea037 and the T1780 branch at 8f5fee070. Strict types passed on both. After the time and revision lines the outputs were identical. The controller kept the typed reply separately. A lost reply stayed unconfirmed even after a matching observation. No retry was sent.
  - Kit T1809 covers both the ambiguous result after a helper exits and the incomplete reading in the generic test helper. This trial used a complete generated reading to check two edits crossing in flight.
- 2026-12-26T22:15Z done

## Result

The Settings trial changed or cleared one appearance preference at a time. Both readers kept the other preferences, including explicit false. An earlier confirmation did not overwrite a newer reading. Two edits to the same preference can still end with the last change applied.

The private controller passed on both Kit versions. It used generated replies and the desktop hooks. The installed service, preference file and visible screen remain untested.
