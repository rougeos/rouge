---
id: T2178
title: Settings — Follow a changed notification answer while the window stays open
status: done
owner: apps-store-writer
area: apps
created: 2026-12-27
updated: 2026-12-27T19:48Z
parent: T1743
---

## Goal

T2168 could keep a previous answer on screen until activation. Try the Settings reader with the Kit T1744 answers.list candidate and the T2156 installation check. Keep the design and main untouched.

Use only generated accounts, apps and replies. Exercise a change from another window and an answer forgotten before the installation notice arrives. Use the Kit test service when available. Never record answer lists or real app identities.

## Done when

- [x] Without activating the window or using a timer, compare the old reading with the followed answer after another window saves or forgets it. Check both orders of the installation and answer notices. Never send an old press twice.
- [x] Hold a read across a change. Check the resulting revision, failed or unavailable reads and explicit recovery. Identify any time a stale switch can still be pressed and what the installed check needs.

## Log

- 2026-12-27T19:40Z started
- 2026-12-27T19:40Z The T1744 branch has the new answer source and the fake change signal. Its Apps reader predates the first-start fields.
  - I will use that Kit snapshot with only appsService.ts from T2156 in a private extraction and compare the two notice orders with the previous Settings observer.
- 2026-12-27T19:43Z On the first guarded replay a second connection saved at 41. The followed reader showed 42 while the old Settings reader stayed at 41.
  - In both notice orders a pending first question withheld the retained choice. The delayed read made revision 49 pressable while 50 was still outstanding. Its one Save was refused as Changed. Neither Changed nor a lost reply repeated a press.
- 2026-12-27T19:43Z checked: Without activating the window or using a timer, compare the old reading with the followed answer after another window saves or forgets it. Check both orders of the installation and answer notices. Never send an old press twice.
- 2026-12-27T19:44Z A failed Read after restart withdrew the press until Try Again. An absent service also gave unknown.
  - When Kit’s own two-second reread deadline ended before the reply, Changed at 52 could still re-enable revision 52 from the cache. I will compare a guard that withholds the rejected revision until the next observation.
- 2026-12-27T19:45Z Paired traces verified the refusal guard. With the slow Read held past Kit’s deadline the old adapter re-enabled 52. Remembering that one rejected revision kept it unavailable until Read 53.
  - This cannot remove the gap before a revision is refused. The installed check should exercise a second connection, both reinstall notice orders, a held service reply and receiver agreement. No real service or account was used.
- 2026-12-27T19:45Z checked: Hold a read across a change. Check the resulting revision, failed or unavailable reads and explicit recovery. Identify any time a stale switch can still be pressed and what the installed check needs.
- 2026-12-27T19:46Z The paired replay, private adapter and limits are ready for review. No answer list or app identity was logged.
- 2026-12-27T19:48Z I replayed the old and guarded cases. The first two unguarded runs timed out in the 15-second limit after the external Save. A traced run and another unchanged run completed. I could not determine which notice was delayed.
  - The successful comparison reproduced the stale press at 49 and the return of rejected revision 52. Only the latter disappeared with the guard. I sent Kit both cases and the two-second limit.
- 2026-12-27T19:48Z done

## Result

Settings followed a save from another connection and hid the previous choice on reinstall in either notice order. A delayed reading could still offer a stale press. The service refused it. Withholding the refused revision stopped the old choice returning. No save repeated.

This was a private comparison with generated services and two Kit candidates. The installed receiver, signal order and a late commit after an uncertain reply still need checks.
