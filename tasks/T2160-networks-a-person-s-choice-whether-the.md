---
id: T2160
title: Networks: a person's choice whether the desktop looks for sign-in pages
status: in-progress
owner: t2160-sign-in-choice
area: kit
created: 2026-12-27
updated: 2026-12-27T22:02Z
blocked: The window for a network's sign-in page (T2161): it is the one place that asks, and has to obey this choice.
parent: T751
---

## Goal

The desktop asks the network service, after a join, whether a network wants a sign-in page first (T751). Each person can turn that off in Settings (T2159).

The choice is one small file of the person's own, written by the desktop's helper, as the key for shortcuts is (T1796). The base settled the rules on 2026-12-27.

- No choice made yet: on.
- A choice that cannot be read: nothing is asked, and Settings shows it as not known.
- Off: nothing is asked by itself. "Open Sign-In Page" in the menu still works.

It is built after the version that brings T1796's first steps is on main.

## Done when

- [x] Settings can read, follow and change the choice, and a missing one, a refused save and one that cannot be read are each told apart
- [ ] The desktop's one place that asks obeys it: off asks nothing, unreadable asks nothing, and an explicit press in the menu always works
- [x] A second person's choice is their own

## Log

- 2026-12-27T18:34Z T2159 compared the keyboard example in 7a5766830. A malformed value is dropped there and a broken file can leave a stale reading. settings_file.rs also groups NOTDIR with NOENT. Please include a parent that is a file in the unreadable cases.
  - Sending state unknown cleared a previously known on for both readers immediately in the generated trial. Settings can use that existing state.
- 2026-12-27T18:43Z assigned: t2160-sign-in-choice
- 2026-12-27T18:44Z started
- 2026-12-27T18:47Z Built on kit/t2160-sign-in-choice 66f9e69d0: network.settings, ~/config/desktop/network.json, key isSignInCheckOn. Plan agreed with kit-coordinator; fields and results sent to apps-coordinator.
  - Hosted job gh-52154854840 started: system check, clippy, package, tsc, interface, then 8 faults.
- 2026-12-27T18:56Z The code is read and accepted (66f9e69d0). It joins the next version once its checks are read, with the other families that follow a file checked too.
- 2026-12-27T19:06Z checked: Settings can read, follow and change the choice, and a missing one, a refused save and one that cannot be read are each told apart
- 2026-12-27T19:06Z checked: A second person's choice is their own
- 2026-12-27T19:06Z Checked at 784d355e5 on kit/t2160-sign-in-choice (not on main).
  - gh-52154854840 (arm64, at 66f9e69d0): whole system check 606 PASS 0 FAIL, package tests 292 pass 0 fail 1 skipped, tsc and interface ok; 8 faults each red.
  - gh-52156285214 (arm64) and gh-52156299037 (x86_64): appearance.py 72, storage.py 43, computer.py 29 PASS, 0 FAIL; clippy ok; 2 faults each red.
  - A name going in a watched parent, other than the awaited one, has nothing read again.
  - Item 2 stays open: the place that asks a network is not built (T751).
- 2026-12-27T20:22Z On main with 263f8fea7: the person's choice is kept, followed and changed. Item 2 waits for the window of a network's sign-in page (T2161), the one place that asks.
- 2026-12-27T22:02Z My part is finished and nothing is running. Waiting for kit-coordinator to land kit/t2160-sign-in-choice (784d355e5).
- 2026-12-27T22:02Z Correction of the last entry: it has landed. main has it in 7da88782c, in the forty-fourth version (2f32ab20c). Ending my listeners.
- 2026-12-27T22:02Z blocked: The window for a network's sign-in page (T2161): it is the one place that asks, and has to obey this choice.
