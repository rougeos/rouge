---
id: T1743
title: Settings — Show the saved notification choice for each app
status: in-progress
owner: Settings permissions agent
area: apps
created: 2026-12-26
updated: 2026-12-29T00:05Z
blocked: Waiting for the Settings design (T372) and an installed image with T1733. Check that changing the saved answer updates an open app’s notification access.
parent: T498
---

## Goal

Follow the same answers as the desktop’s notification receiver. Start with the saved answer from OS T1733. A failed read leaves the answer unknown. Show only what the service confirms after a change. Removing and reinstalling an app must not carry a pending change to the new copy.

Start with a private controller trial against generated replies. Keep the Settings design in T372. Do not settle the owner’s first-launch choices in T1733.

## Done when

- [x] Check two readers, a change in another window, a late save after removal and reinstall, and a lost reply. Read again on Changed or an uncertain result. Keep an unanswered question distinct from a refusal.
- [ ] Review with Kit and OS. Once the design is approved, verify a change in the installed Settings app against the desktop receiver. Confirm that quitting an app is unnecessary for a change to notifications.

## Log

- 2026-12-26T17:48Z Reviewed the T1733 proposal with OS. A list of 1,000 answers with 192-character IDs uses 267,026 bytes, beyond the proposed 256 KiB. OS will size the reply for the full set and cover it with a test.
  - Settings will supply the revision it read. OS will report Changed for an older one. The later change notice will update other open windows. Requested the public Kit reader in T1744.
- 2026-12-26T17:48Z OS confirmed a revision from zero through 2^53−1. Forget advances it even when an app had no answers. Reinstalling it therefore invalidates the old row.
- 2026-12-26T17:49Z Kit accepted T1744. Settings will use the public system package. The notification receiver has its own reader. OS fixed the first interface. A successful save includes the new answer and revision. A lost reply or Failed needs a fresh reading without another automatic save.
- 2026-12-26T17:49Z started
- 2026-12-26T17:50Z T1744 has not exposed its reader yet. The trial will use generated method replies and two mounted readers for one app. A per-app reading identifies an unanswered word explicitly. Another app changing still invalidates the account revision. I will route focus through Kit’s recording host and hold replies across refresh and removal.
- 2026-12-26T17:52Z Fourteen generated cases passed with the real Kit renderer connected to a recording host. Two mounted readers share a pending change. An older switch could not submit when the other window refreshed, even in the same turn. Changed and uncertain saves triggered a read without a second save. The clear success path applied its returned word and exact revision. Checking the gap before a change notification next.
- 2026-12-26T17:53Z checked: Check two readers, a change in another window, a late save after removal and reinstall, and a lost reply. Read again on Changed or an uncertain result. Keep an unanswered question distinct from a refusal.
- 2026-12-26T17:53Z All 18 private checks passed, including independent app readings and revisions from zero through 2^53−1. A lost reply before or after the simulated commit and a Failed result each caused one read and no automatic repeat save.
  - A kept reply for revision 22 can remain visible after two later Forget operations if the window never refocuses. A subsequent deliberate press still carries 22, gets Changed and reads 24. Refocusing while the reply was held suppressed the stale display. A future change notice is needed for a continuously open page. Public T1744 decoding and installed receiver behavior remain unverified.
- 2026-12-26T17:57Z I repeated all 18 cases. The proposal for the written interface still matches the trial. Its separate explanatory page changed after the trial was packed. I checked the page again and sent the result to OS and Kit.
  - Use the saved answer directly and refresh on activation. A continuously active page still needs the planned change signal.
- 2026-12-26T17:57Z blocked: Waiting for Kit T1744, OS T1733 and the Settings review in T372 before connecting this to a visible switch. The installed notification receiver still needs checking.
- 2026-12-26T18:11Z Kit started T1744. Its proposed save result distinguishes a confirmed revision, refusal including a changed revision and a lost reply. Read again after an uncertain result. Wait for the published interface before binding the control.
- 2026-12-26T18:13Z unblocked: Kit accepted answersService on 86cf7cd48. Exercise it from the private controller and Kit fakes. The visible Settings review and installed service still wait.
- 2026-12-26T18:14Z Kit 86cf7cd48 exposes read, kept, refused and notKnown through the system package. Updating the private trial to read again after every save other than kept, including a definite refusal, and comparing independent readers with a shared pair over the Kit test socket.
- 2026-12-26T18:14Z The private controller now type-checks against both Kit answersService and startFakeAnswers.service. All 18 generated baseline cases passed. A Full refusal keeps the switch disabled until a fresh reading and remains distinct from a saved no. Exercising the public Kit stand-in and wire reader next.
- 2026-12-26T18:16Z Strict types and 31 private controller checks passed with Kit 86cf7cd48, including 13 using its test socket and actual reader. Two independent readers submitted 41 before either reply. One save was kept at 42, the second received Changed and read 42. A shared pair issued one save.
  - Two Forget operations before delivery advanced 41 to 43 and prevented stale changes. A dropped reply before or after commit, Failed and Full each led to one fresh read and no repeated save.
  - With no change signal an active page retained 41 while the stand-in reached 43. A 30-minute simulated timer advance made no calls. Activation read 43. The controller also rejected a deliberately invalid duplicate notification word that the reader passed through. Installed Settings, receiver behavior and the T372 design remain open.
- 2026-12-26T18:16Z blocked: The private Kit trial is ready for review. Installed verification still needs the T372 design review, T1733 service and T1744 integration, then a check against the desktop receiver while the app stays running.
- 2026-12-26T18:21Z I repeated strict types and all 31 cases at Kit 86cf7cd48, including the 13 socket cases. Two saves with the same revision produced one success and one Changed followed by a read. A lost reply never caused an extra write.
  - Told Kit and OS that an active page without a change signal can stay stale until activation. Also reported the duplicate word fixture. T1733 requires each word once.
- 2026-12-26T18:22Z Kit agreed to reject duplicate known words and duplicate app IDs before landing T1744. Repeat the test on the corrected reader when it is available.
- 2026-12-26T18:23Z Replayed the controller against Kit’s corrected reader at ddf5db754. Strict types, all 31 controller cases and all 14 Kit answer service tests passed. For the duplicate word fixture the public reader now reports notRead. The Settings controller was unchanged.
  - The Kit interface copy after its source comment matches OS T1733 exactly. This used private sockets and generated answers.
- 2026-12-26T19:02Z T1733 requires every Settings save to name the revision it displayed. The only save in the private reader supplies that revision. Kit at ddf5db754 requires it in the type and sends it on the wire. Confirmed this to OS and Kit.
- 2026-12-26T20:26Z Kit T1744 landed in 186cef199. Its answer reader matches the corrected ddf5db754 trial. Settings still needs the installed service, receiver check and the T372 design review.
- 2026-12-26T20:27Z blocked: Waiting for the Settings design (T372) and the installed OS service (T1733). Verify the Kit reader and notification receiver together while the app stays open.
- 2026-12-26T22:38Z OS T1733 landed the first service in 10bfb5ad3. I compared its declarations with the Kit copy. They match. The updated comment spells out that Settings must supply revision, which Kit already sends.
  - This saves a choice. OS has yet to connect it to starting an app. Check the installed notification receiver after T372.
- 2026-12-26T22:49Z Kit confirmed there is no change signal yet. Until OS connects that part of T1733, read when the page opens and after each save. The current page may otherwise miss a change from another window.
- 2026-12-26T23:02Z I repeated all 31 private notification cases against the combined Kit revision 0f8daa76e, including 13 cases through its test socket. They passed without skips. The installed receiver and live updates still need verification.
- 2026-12-27T00:30Z T1871 compares the Settings reader with Kit T1859. The existing 31 cases ran before Kit corrected the result for a service that refuses a caller without reading the request first.
- 2026-12-27T00:40Z T1871 repeated the early refusal through the public Kit reader and the private controller. Keep a definite refusal through a superseding read for this visit. Do not show it in a later visit. Counting the last unsubscribe as the end of the visit worked in the generated example. Verify what that means for the mounted page in T372.
- 2026-12-27T18:05Z In T2155 the two Settings trials showed an earlier answer if a replacement went unnoticed. Read on activation and retire the reader and its pending presses on a change of installation. A successful Answers read alone can still return data from an earlier install.
  - Kit T2156 requests a distinct first-start reading. A true reading cannot promise a dialog until OS confirms that this app declares requests. Check change notices with T1744.
- 2026-12-27T18:09Z OS confirmed the replacement check. Follow Apps.Watch, reread List after each change and end this visit when the row disappears or its installation changes. Withdraw its presses and read the installation, access and answers together for the next visit.
  - OS plans a separate revision notice after Save or Forget. Watch for the file before reading and reread when the revisions disagree. The path and example still need confirmation (T1744).
  - An explicit empty asks list means no requests. A missing list leaves them unknown. For a new installation with declared requests, show that the next open asks for access. Do not compare List’s branch identifier with the whole folder in Answers.
- 2026-12-27T18:35Z OS ada3b3a59 documents the Answers revision file. Watch its parent before Read and compare revisions after the reply. On any mismatch or loss of the file, read again. If the file is still absent after the fresh Read, wait for the next change.
  - The file contains no choices. Keep Apps.Watch and List for installation changes separately. Kit T1744 owns the change signal.
- 2026-12-27T19:03Z In T2168, a fresh Answers read alone could return a retained yes from the previous installation. An edit refused as Changed could then offer a new press before the first question was recognized.
  - On Changed or a lost reply, retire that visit and check List, Access and Read together. Never repeat the press. Until T1744, changes from another window can remain unseen until activation.
- 2026-12-27T19:39Z Kit’s T1744 branch now follows the notification revision through answers.list. It refreshes after a save. Ask again on activation or Try Again. A failed read cannot tell us whether someone refused.
  - T2178 will compare answer and installation changes in both orders while the window stays active. The Kit change is still on its branch. The installed service and T372 review remain separate.
- 2026-12-27T19:48Z In T2178 the Kit candidate followed another window’s save. Both reinstall orders hid the previous choice when a first question was pending. A delayed read still exposed a stale press.
  - A Save can return before the reread after two seconds. Keep a refused revision unavailable while waiting. I sent Kit the timing. Check the installed receiver and uncertain commits separately.
- 2026-12-27T19:50Z In fda8b3bea Kit skips a reading if a newer revision notice reached it before the answer. An unseen change can still arrive too late. Kit plans to run the bounded version in group 45.
  - I asked for a refresh result that distinguishes reaching the deadline from confirming the same revision. A save with an uncertain result must never run again automatically.
- 2026-12-27T19:54Z Kit’s c269220a5 candidate answers refresh with isCurrent. False can mean the two-second deadline elapsed or there was no active watch. True still requires checking the list for an unavailable service or a failed read. A save keeps its own separate result.
  - Check the caller against the final Kit branch before using it. The previous T2178 exercise predates this flag.
- 2026-12-27T20:01Z T2181 confirmed that Try Again can distinguish an unchanged answer from a timeout. Require both a completed refresh and readable data. On expiry keep the switch inactive until a confirmed retry.
  - Two fresh reads can still precede a late commit. Keep checking the revision on every new press. The generated service refused a separate stale edit, and no press ran twice. Check service ordering once the installed pieces are available.
- 2026-12-27T21:23Z Kit T1744 landed in 6c6e27247. Use answers.list and request answers.refresh() on activation or Try Again. Check both isCurrent and the reading.
  - The Kit trial used a stand-in. The Settings design and the installed service with change notifications remain outstanding.
- 2026-12-28T20:26Z The service that stores permission answers is in the image 22 build (T1733, run 52378108775). Its installed checks are pending. The Settings trial still needs the design in T372 and a check that an open app follows the changed notification choice.
- 2026-12-29T00:05Z The answers service and first-launch questions are on main at 463cddb27f and enabled in the development image. OS still has the three-app trial in T1733. Check a first launch through the bus as well as from the launcher.
- 2026-12-29T00:05Z blocked: Waiting for the Settings design (T372) and an installed image with T1733. Check that changing the saved answer updates an open app’s notification access.
