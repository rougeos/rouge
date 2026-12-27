---
id: T1826
title: Settings — Keep local account rows current when access changes
status: done
owner: Settings accounts agent
area: apps
created: 2026-12-26
updated: 2026-12-26T23:02Z
parent: T498
---

## Goal

OS T1813 proposes a separate reading for each signed-in account. Check how two Settings windows follow it when an administrator loses access while looking at someone else’s row.

Use invented readings in a private trial only. Keep the service, account data, credentials, Kit client and T372 design untouched.

## Done when

- [x] Distinguish a complete list with nobody else, a partial list, an ordinary account and an unavailable reading. Keep inherited choices distinct from a plain keyboard variant and unavailable information.
- [x] Check rows, counts, search, selection and pending edits in two windows as coverage, rights or the viewer change. A late reading or a replacement account with the same name must never revive an old action.
- [x] Give Apps a replay and any specific gaps to raise with OS and Kit before the first stage. Separate assumptions from the published proposal.

## Log

- 2026-12-26T22:57Z started
- 2026-12-26T22:57Z OS confirmed that may is relative to the viewer. Rights or coverage changes replace the entire listing for each affected reader even if the selected account’s revision is unchanged. Missing signed_in withholds removal. I will compare a shared current reading with revision-only checks using two in-memory consumers.
- 2026-12-26T22:59Z Nine generated trials passed with two in-memory consumers and the public watch and current implementations from d7e1155c5. A complete administrator reading with only oneself gave zero others. Partial, own-only and unavailable gave no total. The plain variant stayed explicit.
  - A same-revision change to may retired both edits. A demotion invalidated the second window’s edit even before its subscriber was notified. A deliberately misbehaving fixture emitted after disposal and restored a foreign row to both new consumers, so the observer must drop late completions.
- 2026-12-26T22:59Z checked: Distinguish a complete list with nobody else, a partial list, an ordinary account and an unavailable reading. Keep inherited choices distinct from a plain keyboard variant and unavailable information.
- 2026-12-26T22:59Z checked: Check rows, counts, search, selection and pending edits in two windows as coverage, rights or the viewer change. A late reading or a replacement account with the same name must never revive an old action.
- 2026-12-26T23:00Z Added an overlapping read control. Without a freshness check an old complete reading restored one missing row and a false total after a partial reading. Both bounded runs passed ten checks. The old observer control deliberately violated the documented Kit lifetime.
  - Sent Apps the replay and brief in build/t1826. Clarify invalidation on publication failure, retire superseded reads even on reconnect and preserve revisions exactly. No account client, service, write or UI was used.
- 2026-12-26T23:00Z checked: Give Apps a replay and any specific gaps to raise with OS and Kit before the first stage. Separate assumptions from the published proposal.
- 2026-12-26T23:02Z I verified the saved inputs and reproduced all ten checks. Accepting a late older listing in the control restored one hidden row and a false total. Kit T1830 will share a single current reading across windows and drop superseded or retired reads.
  - OS T1813 will withdraw the list when the viewer or rights are unavailable or publication fails. It will require exactly one own row and revisions in the exact integer range 0 through 2^53−1.
- 2026-12-26T23:02Z done

## Result

The two simulated Settings windows discarded prior edits on a change of rights, even when the target revision stayed the same. The list, count, selection and search followed the same reading.

OS and Kit accepted the missing cases for T1813 and T1830. Check the real reader and installed Settings separately.
