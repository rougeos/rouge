---
id: T1780
title: Give setup and Settings the computer’s current and saved keyboard choices
status: done
owner: kit-coordinator
area: kit
created: 2026-12-26
updated: 2026-12-27T00:45Z
parent: T1778
---

## Goal

Onboarding (T497, OS T1757) and Settings need a typed way to apply a computer keyboard choice and distinguish what works for typing from what was saved. T1774 applies the layout in the compositor. It does not report a successful save to an app.

For example, change a Swiss keyboard from its French variant to plain. The live service can echo that change after a failed save. OS T1775 publishes the layout and variant kept on disk. A missing reading cannot confirm either choice.

Please agree the smallest shared interface with Apps and OS under D228. Keep the computer’s keyboard separate from a personal override (T1776).

## Done when

- [x] An app can request a layout and variant, then observe the live and saved choices separately. Cover an empty variant, a missing reading, a refused write and a second edit while a reply is late.
- [x] Document what the setup role can use before an account exists. Give both apps a repeatable example using the public types and a stand-in, and name any missing support on the image.

## Log

- 2026-12-26T20:32Z assigned: kit-coordinator
- 2026-12-26T20:32Z Taken by the coordinator of the framework. First form, sent to the base and the apps for correction:
  - One family for what the computer remembers (keyboard, language, time zone), each read as what is in force and what is kept on the disk. A missing reading means "not known".
  - A write ends as done, refused, failed, not sent or unknown. Only the kept value, read after the answer, says that it is saved.
  - One write at a time; a newer choice replaces the one that waits.
  - A person's own keyboard is not part of it (T1776).
  - It is built after T1774.
- 2026-12-26T20:33Z The apps' coordinator agrees, with three points that go into the form:
  - Three cases stay apart: a list that can be read and has no keyboard yet (ask the first question), a list that is not there (wait and read again), and an answer whose value is missing (this change cannot be confirmed).
  - The next change waits until the one before it has settled on the disk, not only until it was answered. Otherwise an old value could be taken for the new one.
  - After an unknown end nothing is tried again by itself. The setup keeps the draft while it waits.
- 2026-12-26T20:34Z The form is agreed by all three, with the base's file (T1775):
  - The file also says when it was last read back from the disk. So saved means: the kept value is the one asked for, and it was read back after the change was sent.
  - Not so within three seconds after the answer: not kept. No answer: unknown, until a later reading settles it or the service has gone.
  - The next change waits for that. The framework compares the times; an app sees only the end.
- 2026-12-26T20:35Z One more point of the apps' coordinator, agreed: after three seconds without proof there are two different ends. Not kept: a fresh reading of the disk still says something else. Unknown: there is no fresh reading, or none that can be read. Only the first may be told to a person as not saved.
- 2026-12-26T20:37Z Reproduced by the apps' coordinator with made-up inputs: after a change that was not kept, the disk has the old value while the service still says the new one. Choosing the old one again then has to be sent once more, or the keyboard goes on typing the new one.
  - So a change is left out only when what is in force and what is kept both have the wanted value, and none is under way.
- 2026-12-26T20:44Z From the base's coordinator, found while the file of kept answers was tried with the real services:
  - The language in force can be missing: nobody has chosen yet. Choosing English is then written like any other.
  - The time zone named UTC is never written on a new computer, as the service calls a computer without a choice that. The list of zones offers Etc/UTC in its place.
  - Now and then a change shows in the file only half a minute later. The end "unknown" covers it, and a later reading settles it.
- 2026-12-26T21:28Z started
- 2026-12-26T21:28Z Plan accepted with four points. Built to the list's document as it stands on base/answers-kept at 52b3c45be (not on main yet). Branch kit/t1780-computer-answers.
  - A replaced choice ends superseded (the word for not sent, replaced); a write behind a call with no answer is given 30 s, then ends unavailable.
- 2026-12-26T21:42Z First hosted job gh-52011306690: 20 of 24 check cases passed, package tests passed, all six faults seen. Three faults of mine: a write's done came before the kept value was told (helper); the stand-in's second owner took the name at once; one case waited for half of what it judged. Fixed in ec9ff178e; second job gh-52012925630. Clippy had not run (not installed); it is in this one.
- 2026-12-26T21:59Z Apps T1805 reproduced a lost result with the public hooks at ec9ff178e. A scripted computer helper published a saved layout, read and recorded a keyboard change, then exited without reporting its result. useSystemWrite returned unavailable and the source went unknown.
  - The package README describes unavailable as not sent. In family.ts the exit path gives that same answer to every pending write. Receipt by the helper proves neither delivery to the system service nor failure to save. Setup retains the draft and does not send the request again.
- 2026-12-26T22:10Z Ready for the coordinator: kit/t1780-computer-answers at 8f5fee070 (main merged, thirty-third build).
  - Third job gh-52014504985: the family's check 24 PASS 0 FAIL, all seven planted faults seen red. Second job gh-52012925630: clippy clean, the helper's whole check 553 PASS 0 FAIL, package tests 0 failed.
  - Found by Apps and repaired in 4fc2e0546: a write the helper took with it ends unknown, not unavailable. Its two cases were seen red with the old line; run locally (plain Node, types), not in a hosted job. Apps replayed 25 setup cases on it.
  - Not run: a workflow run of the branch; the real localed, timedated and base list (the list's format is from base/answers-kept, not on main); the setup's right to call them (OS, T1757).
- 2026-12-26T22:10Z checked: An app can request a layout and variant, then observe the live and saved choices separately. Cover an empty variant, a missing reading, a refused write and a second edit while a reply is late.
- 2026-12-26T22:10Z checked: Document what the setup role can use before an account exists. Give both apps a repeatable example using the public types and a stand-in, and name any missing support on the image.
- 2026-12-26T22:15Z Two repairs from the coordinator's reading, in 8abc75967 (main merged): a read that fails keeps what a write carries over, and one is read before a locale call or it is not sent; one question at a time for any number of signals. Hosted jobs on both types started. os/docs/computer-answers.md is on main now, so the links resolve.
- 2026-12-27T00:45Z done

## Result

On main in c2607f420. @rouge-kit/system reads and sets the computer's keyboard, language and time zone, each with what is in force and what is kept. Checked against stand-ins of the base's services; not yet against the real ones on an image.
