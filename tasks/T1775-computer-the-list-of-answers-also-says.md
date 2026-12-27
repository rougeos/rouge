---
id: T1775
title: Computer: the list of answers also says what was kept
status: done
owner: t863-first-account
area: os
created: 2026-12-26
updated: 2026-12-26T22:29Z
parent: T863
---

## Goal

The setup screen and Settings can tell that an answer was kept, also when the same question is answered a second time.

The computer keeps its language, keyboard, time zone and name, and publishes a list of the questions that were answered. A second answer to the same question does not change that list, and the service that takes a new keyboard says yes even when it could not write it.

So the list also says what is kept: the values as they were checked and written to the disk, the keyboard's variant included. Asked by Apps and Kit for the first setup (T1757) and for Settings.

## Done when

- [x] The published file has the kept value of each answered question, the keyboard with its layout and variant
- [x] It follows a second answer, and stays as it was when the new one could not be kept
- [x] The document says how a program tells that its choice was kept

## Log

- 2026-12-26T20:20Z started
- 2026-12-26T20:33Z Apps asked how to tell a fresh reading from one that is older than the request. The list also says when the program began its last look at the files, so an answer is confirmed when the kept value is the wanted one and the look is later than the request.
- 2026-12-26T20:33Z Agreed by Apps and Kit. For the document, one limit: a change whose answer timed out can still take effect later, so it stays unconfirmed until it settles or its service has ended. The time of the last look is compared within one start of the computer only.
- 2026-12-26T20:33Z The list has a value for each answered question (`kept`), with its tests and the document; not committed yet.
  - Added on the coordinator's word: `looked`, the time of the reading that the list comes from.
- 2026-12-26T20:43Z Committed on base/answers-kept, local (a4db98179): `kept` and `looked`, the document's rule for a caller, and a second keyboard in CA1.
  - 39 unit tests pass. The rule was tried with the real systemd-localed (259) on a small full disk: from A to B and back to A, where the last write fails, the list says B.
  - Found: on a new computer, the default language is not written when it is the one chosen, so the question stays unanswered. Two ways round are in the document.
  - Found: a change made while systemd reloads its units is not seen before the next one (50 of 50). One change at a time does not meet localed's own reload.
  - Not run: CA1 on an image.
- 2026-12-26T20:43Z checked: The published file has the kept value of each answered question, the keyboard with its layout and variant
- 2026-12-26T20:43Z checked: It follows a second answer, and stays as it was when the new one could not be kept
- 2026-12-26T20:43Z checked: The document says how a program tells that its choice was kept
- 2026-12-26T20:43Z blocked: base/answers-kept waits for the OS coordinator: its review, and when to push.
- 2026-12-26T20:44Z started
- 2026-12-26T20:44Z Three repairs on the coordinator's word: the default language is written when it is chosen, UTC has a name that is written, and a look follows each use of the three services.
- 2026-12-26T20:44Z Two repairs instead of rules for the callers: on a new computer the language service says no language until one is chosen, so choosing English is written like any other; and a change that falls into a reload of the system's units is caught up once the service has ended. The zone UTC is offered as Etc/UTC, which is written. It goes into the fifth joint branch before its full run.
- 2026-12-26T20:49Z With the real localed 259: nothing chosen, it says nothing; LANG=en_US.UTF-8 alone is written and kept. Etc/UTC is offered and written. Changes missed during a reload of systemd are in the list once the services have ended.
- 2026-12-26T20:57Z Committed 18ba88c83, base/joint-5 merged in: 52b3c45be on base/answers-kept, not pushed.
  - The image's own localed and timedated (261.5) tried too, in a container: en_US.UTF-8 alone and Etc/UTC are written with nothing chosen before.
  - CA1 now chooses both on a new disk first.
  - After the merge: 39 unit tests, the harness tests and service-check sources pass.
- 2026-12-26T20:57Z blocked: Waiting on the coordinator: base/joint-5 takes 52b3c45be, then CA1 to CA4 in its full run.
- 2026-12-26T20:58Z Read and accepted. In the fifth joint branch, whose full run tries it on the image for the first time.
- 2026-12-26T22:29Z done

## Result

The computer's list of answered questions also says what was kept, and an image test holds it.
