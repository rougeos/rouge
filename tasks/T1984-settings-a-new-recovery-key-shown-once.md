---
id: T1984
title: Settings: a new recovery key, shown once and confirmed
status: in-progress
owner: t2424-accounts-reset
area: kit
created: 2026-12-27
updated: 2026-12-29T04:31Z
blocked: On main. What is left is a try against the real account service on an installed image.
parent: T1830
---

## Goal

A person can ask for a new recovery key in Settings. The accounts service makes it, and the person confirms that they have written it down (`NewRecoveryKey` and `Confirm` of the base's interface, T1813, stage 4).

The other calls of the accounts are built (T1830). These two are apart, because the key is a secret that the screen shows: it goes from the service to the screen without passing through the app's own state, as a password does the other way (D248).

It begins when the base has stage 4, and after the owner has said who sees a new person's key.

## Done when

- [x] The key is drawn by the native part from the service's answer, and is in no state, log or inspect output of the app
- [x] The confirmation goes out by its own call, and an end that is not known is said as such
- [ ] Tried against the real service on an image

## Log

- 2026-12-28T15:45Z assigned: t2424-accounts-reset
- 2026-12-28T15:45Z Next for the agent of T2424, right after it. Until this is on main, Settings has no button that ends in a new key.
- 2026-12-28T16:16Z started
- 2026-12-28T16:24Z Built on kit/t1984-recovery-key at 2b9df9d9d: native store, the key read by the native part, RecoveryKeyText, confirm refused until drawn, the wipes, a behaviour part with a stand-in (recovery-key), docs and change note. Node tests and types pass here. First hosted run gh-52336214603 (Rust tests, clippy, behaviour) is under way; nothing of the Rust or the window behaviour is checked yet.
- 2026-12-28T17:24Z Fault round gh-52342261511 (7e1921448): whole part 15 PASS 0 FAIL; 15 faults put back, each seen red by the check it is for (confirm before drawn, each wipe, given up, reading without waiting, another window's frame, a key in an error, no call keyed, key passed to the app, forget that keeps, inspect). Copies measured after a drawn key leaves the tree or window: 2 to 5 stay in the renderer's memory; a key never drawn leaves none. For the 65th: kit/t1984-65 (my commits cherry-picked onto main over kit/t2424-65), head f52def018; landing job gh-52347079651 under way.
- 2026-12-28T17:32Z Kit coordinator: both outside readings received, judged; one round of repairs and a second short reading. For the 66th build.
- 2026-12-28T17:56Z Both readings received, judged. The second round is on kit/t1984-65; the full hosted run passed (467 unit tests, 108 behaviour checks). The run that puts faults back is still going.
- 2026-12-28T18:09Z Third round is pushed on kit/t1984-65 (04d573408). The Node tests of the system, react and components packages pass with no type errors. The hosted run and the run that puts faults back are going.
- 2026-12-28T18:19Z Third round passed the hosted run: 468 unit tests, 110 behaviour checks, none failing. The faults put back were each caught where a check can catch them. Head 04d573408 on kit/t1984-65.
- 2026-12-28T18:20Z Both outside readings and two rounds after them are done; accepted for the 66th. Without a check, and staying so: a read that cannot be given a second handle, and no thread to read on.
- 2026-12-28T19:48Z Head for the 66th is 56a8a8274 on kit/t1984-65, with the 65th's joint tree merged. 495 unit tests and 111 behaviour checks pass on it; clippy is clean but for a lint that is not this task's.
- 2026-12-28T21:28Z Waiting for the 66th to be on main; nothing else is left to build. Then apps-coordinator is told what Settings can offer.
- 2026-12-28T22:49Z On main with the desktop's sixty-sixth build (a936014a4), 2026-12-28. What is left is what an image shows.
- 2026-12-28T22:49Z checked: The key is drawn by the native part from the service's answer, and is in no state, log or inspect output of the app
- 2026-12-28T22:49Z checked: The confirmation goes out by its own call, and an end that is not known is said as such
- 2026-12-28T22:49Z Ticked the first two items on what the checks show: the recovery-key behaviour part with its faults put back (gh-52342261511, gh-52371764128) and the Node tests of the confirmation's ends. Left: a try against the real service on an image.
- 2026-12-29T00:29Z blocked: On main. What is left is a try against the real account service on an installed image.
- 2026-12-29T04:31Z Nobody works on it at the moment: what is left waits for the owner, an image or a later build, and the coordinator holds it.
