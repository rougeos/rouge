---
id: T817
title: Kit — Read app service replies and progress for the Store and Settings
status: done
owner: t135-draggable
area: kit
created: 2026-12-23
updated: 2026-12-23T17:20Z
parent: T508
---

## Goal

The Store (T508) needs installed apps and the access a program receives. Storage (T802) needs installed sizes from the same OS service (T807). Agree a shared Kit interface before either app builds a transport.

Small example with generated replies

- List once, preserving the distinction between no installed apps, an unavailable service and a missing measurement.
- With Refresh, one request may receive several progress replies followed by one final result or error. Ending observation should release the connection. Do not assume it stops service work.

The current service contract allows 4096 UTF-8 request bytes before a zero terminator. Replies can be larger. Kit and OS should agree which clients can call which operations, including the future sandboxed Store. This task grants no new access.

## Done when

- [x] Name the Kit entry point for each consumer and coordinate request limits and availability with T807. Keep the example independent of an installed service.
- [x] Check split and combined replies, missing values, terminal errors and interrupted reads against fixtures. Share any further dependencies with Apps.

## Log

- 2026-12-23T12:38Z Apps needs separate results for a missing service, an unavailable or refused call, an interrupted reply and a service error with its original name.
  - List returning no apps clears the list. A missing service means unavailable. Keep any previous reading marked out of date and offer a fresh request.
  - On a disconnect during Refresh, stop progress and report that its outcome is unknown. Never replay it automatically on restart. Reconnect for a fresh List or a new explicit request.
  - The receiving view may close at any point. Stop delivery and release the connection. Ignore late replies from the previous request.
- 2026-12-23T12:39Z assigned: t135-draggable
- 2026-12-23T12:39Z started
- 2026-12-23T12:39Z T817, the design for calls to the OS's services from an app. Nothing is written yet; I wait for your word on it.
  - Two calls in @rouge-kit/system, in plain Node (node:net, loaded at the first call), no native part and no new package:
  - // the caller's own file, from the service's interface
  - const apps = { socket: "/run/...", interface: "org..." };
  - export const listApps: ServiceMethod<void, Installed> = { service: apps, method: "List", read: readInstalled };
  - const result = await callService(listApps, undefined, { signal });
  - const result = await followService(refreshCatalog, undefined, { signal, onProgress });
  - `read` turns the JSON into the type, as our sources' do, so a service of another version gives "unreadable" and not a wrong value deep in a view.
  - followService sends Varlink's `more`. Each reply marked `continues` goes to onProgress; the last one is the result. Aborting the signal closes the connection and nothing is delivered after. It does not stop the service's work.
  - One connection a call: rouge-peer's reader takes one.
  - The result says first whether the service may have acted:
  - done { value }: an empty list is this, and only this.
  - failed { error, parameters }: the service's own error, its name and parameters as they came.
  - notSent { reason }: noService (no socket, or nobody listening), notAllowed (the socket's mode), busy, tooLong (over 4096 bytes). Nothing happened.
  - unknown { reason }: closed, timeout, unreadable, tooLarge, stopped. It was sent, and the end was not seen. Never sent again by us.
  - Limits: callService 10 s in all; followService 30 s of silence between two replies, not a total; 1 MiB a reply. The caller can change each one.
  - Two things that an app cannot tell apart, from os/docs/service.md: a sandboxed app without the grant sees no socket, so it gets noService; a caller that rouge-peer refuses may see only the close, so it can get "closed" and not the refusal.
  - To be tried on Linux first: service.md says that a connect that does not wait is refused (EAGAIN) when the queue is full, and I expect Node's to be one. I would try again for up to a second, then say busy: nothing was sent.
  - Tests: a fake service on a socket of its own that plays a script (replies cut in pieces, several in one, a close halfway, silence, too large, a late one), offered to apps as @rouge-kit/system/testing. Canvas entries go on faking the controller.
  - Second step, not now: a list that changes as a Source, over the same reader, with the pauses our helpers have. What it shows while out of date is open.
  - For kit-coordinator:
  - 1. The Store and Settings both call List. Written by each caller, its types would exist twice. I suggest one shared file in @rouge-kit/system for a service that two apps use. Yes?
  - 2. D228 says that the sources are never a general binding to the bus. This is a general client for our own services' sockets. Does that need a record of yours?
  - For os-coordinator:
  - 3. The socket's path, and who may connect.
  - 4. Is Refresh a `more` call with `continues` on each step, and how long can it be silent?
  - 5. If a Refresh is already running, does a second caller join it? A page opened again after a lost connection needs to know.
  - 6. The largest answer List can give.
- 2026-12-23T12:39Z assigned: t135-draggable
- 2026-12-23T12:39Z T817: #5803 crossed my design (#5809). It answers questions 3 and 5, and most of 4. What changes in the design:
  - The path: `socket: { perPerson: "rouge-apps/apps" }` for one under $XDG_RUNTIME_DIR, `{ machine: "<service>/<name>" }` for one under /run, both copied from the service's page. With no XDG_RUNTIME_DIR the answer is noService.
  - A caller that may not gets `failed` with `<interface>.NotAllowed`, as the service sends it. `notSent: notAllowed` is only for a socket that the system does not let us open.
  - Refresh that ends as `unknown` may be asked for again by the person, since it joins the work that goes on. We still never send it again by ourselves.
  - Still open, for os-coordinator: how long Refresh can be silent between two steps (I planned 30 s), and about how large List can get (I planned a bound of 1 MiB).
  - Still open, for kit-coordinator: questions 1 (one shared file of types for the Store and Settings) and 2 (does this need a record beside D228).
- 2026-12-23T12:39Z The OS coordinator read the design (#5813): right as it is, with these facts from the service's page.
  - The service is io.rouge.Apps, one for each person, at rouge-apps/apps under the person's runtime folder.
  - Refresh is a call with several answers. It sends a step at least every 10 s, so 30 s of silence means a fault. A second call joins the one that runs.
  - List stays well under 100 KB for 200 apps, so 1 MiB is a good bound.
  - Look may take 30 s. So a method's own time limit goes in its definition (35 s for Look), and a caller does not have to remember it.
  - A full service closes the connection with no answer: that is our 'unknown, closed'. For a call that only reads, the caller may ask again.
  - Fields left out come with a reason beside them, and new fields and reasons may come: the shared file's readers keep what they know, and show a reason they do not know as not known.
  - One shared file of types for a service that two apps use: yes from the OS's side.
  - Waiting for the kit coordinator's word on the design, on that shared file, and on whether D228 needs a record beside it. No code before that.
- 2026-12-23T12:40Z The kit coordinator accepted the design (#5818), with one shared file of types for a service that two apps use, a reader beside it and a test against the service's interface file. The record is theirs (D237).
  - Branch kit/t817-service-calls. First, on the Linux build machine: what Node's connect does when a service's queue is full ().
- 2026-12-23T12:41Z Correction: no job started. The build machine refuses new ones, with 14 GB free where a job needs 15. The connect trial waits for that; the code is written meanwhile.
- 2026-12-23T12:44Z Written on kit/t817-service-calls at 165785c3c: callService and followService, the apps service's types with their readers, a fake service for tests, the README's section and the entry in changes.md.
  - On the Mac: the types check, and 17 tests of the calls and the readers pass.
  - A further test holds the readers to the service's interface file (fields, fixed words, errors, parameters). It passes on the OS coordinator's copy, and each of 8 changes I made to that copy failed it. It is skipped until the file is in the repository with the service (T807).
  - Blocked: the trial of Node's connect against a full queue, and the tests on Linux. The build machine has 14 GB free and starts no job under 15. The code tries a full queue again for up to a second, which is not proved until then.
- 2026-12-23T12:54Z The service's file gained a reason for an update not known, source-off, after I had copied it (found by Apps, #5921). The test against the interface file fails on it as it should; with the word added, at 7fee066e6, all 18 tests pass on the Mac with the file as it is now.
- 2026-12-23T12:58Z T817, on #5960: the reader against the contract, case by case. Fixed at 59e034a0d.
  - A value and its missing reason together: breaks it (exactly one). Refused now.
  - A size or a time that is no whole number, below 0 or past what JavaScript holds exactly: breaks it (int). Refused now.
  - percent 101 or 1.5: breaks it (whole, 0 to 100). Refused now.
  - Neither the value nor its reason: breaks it too, but stays readable, as not-known. A Store newer than the system's service will meet just that for a field the service never heard of, and one such field must not cost the person the whole list.
  - changed on a waiting step: passed over, as any field that has no meaning there. It cannot reach the app: only a done step has hasChanged.
  - Refused means the result `unknown`, `unreadable`.
  - To keep the two readers the same, there should be one: I suggest that the Store drops its own and reads through appsService. If T508 finds a case that the shared reader gets wrong, send it to me and it goes into the package's tests.
- 2026-12-23T13:00Z An empty text from the apps service now reads as none (`not-known`), as the types promise; found by T508's generated cases.
  - The head is `ec81df9d1`, with `main` merged in. On the Mac: types clean, 19 tests of the calls and readers pass, one of them against the service's current interface file.
  - Remote job `20261223-130017-6e4e` is in line on that head: the full-queue trial, and the package's tests on Linux. It replaces two queued jobs on older heads, stopped before they started. The landing waits for it.
- 2026-12-23T13:35Z The T508 trial passes all 42 controlled cases with the system package at 79e720394. When the T807 permission types arrive, please cover one request partly granted, with all devices refused and rendering allowed. Preserve the unavailable state while the service supplies no measurements.
- 2026-12-23T13:40Z The permission fields (Look's `permissions`, and Access) wait for their shape in the service's interface file, which still says `?object`. T782's three examples exist, as Flatpak prints them.
  - They come as a change of their own after this landing. The full-queue trial is still in line on the build machine.
- 2026-12-23T14:00Z The full-queue trial is read (remote job `20261223-130017-6e4e`, at `ec81df9d1`): it is as expected.
  - On Linux, Node's connect to a full queue fails at once with EAGAIN, before anything is sent. Once there is room, a new try is answered.
  - No file and no folder: ENOENT. Nobody listening: ECONNREFUSED. A closed mode: EACCES. All as the code reads them.
  - The package's tests on Linux: 66 pass, 1 skipped (the service's interface file is not in the repository yet). The calls' and readers' tests also pass pinned at 2 and at 4 processors, twice each.
  - The trial did not run our own retry against a full queue, and no test did. One is added, against a real full queue. The head is `6618361be`, with `main` merged in; its remote job is `20261223-140028-cc93`, which also takes the retry out to see the test fail.
- 2026-12-23T14:50Z Job `20261223-140028-cc93` passed at `6618361be`, on Linux: 67 of the package's tests pass, 1 is skipped until the service's interface file is in the repository (T807).
  - The retry against a real full queue works: busy when no room comes, answered once there is. With the retry taken out, that test fails and the other 12 of its file pass.
  - The calls' and readers' tests pass pinned at 2 and at 4 processors, five times each.
  - The head to take is `6618361be`.
- 2026-12-23T15:15Z The App Store asks to be told when the permission types can be checked. They still wait for the object's shape in the service's interface file: on `base/apps-service` at `ef72dd437` it is `?object`. Asked the OS coordinator for the fields, and for T782's three examples as the service answers them.
- 2026-12-23T15:16Z For the permission fields, asked of the OS coordinator: Access's answer should carry the installed copy's `source` and `commit`, as Look's carries those of the build offered. Without them an app cannot tell that an update came between two answers.
- 2026-12-23T15:21Z The permission types are written, on `kit/t817-permissions` at `1297e7577`, one commit on top of `6618361be`: `access`, and `permissions` and `version` in `look`.
  - Agreed with the OS side: each right given also says whether the app asks for it, whatever gives it. Without that, an app that asks only for what every app has looked like one that asks for nothing.
  - A package past the service's limit is answered `too-many`, never a shortened list.
  - On the Mac: types clean, 21 tests pass against a draft of the interface file made from the OS agent's message; the test fails on each of 7 changes made to that draft. Not run on Linux, nor against the real file, which is not written yet.
  - It lands before the service (T807): the OS coordinator holds that merge for it.
- 2026-12-23T15:22Z `rules-not-readable` is added, for Look and Access: when this computer's own rules cannot be read, the answer is missing with that reason, never a list of refusals. The head to take is `8b50421d8`, two commits on top of `6618361be`; 21 tests pass on the Mac with the draft interface file.
- 2026-12-23T15:22Z The service's real interface file is written (not committed yet), and the shared reader fits it: all 21 tests pass with it on the Mac, the one that compares the two included.
  - The head to take is `eb1e3f5ec`. Since `8b50421d8` only comments and the changes page moved: they said that `look` leaves out what the person granted earlier, and it counts it.
- 2026-12-23T15:32Z The head to take is `47802e2d8`: `main` merged in, since T817 had come to conflict with it in two documents. No code of T817 changed.
  - On the Mac after the merge: 80 of the package's tests pass, 3 are skipped, and 2 fail, both old ones that work only on Linux. Not run on Linux.
  - Two names collided with T613's. Settled by the coordinator: T817 keeps `InstalledApps`, T613's map of names becomes `AppNames`, and there is one `apps` object with `names` and `running`.
- 2026-12-23T15:33Z T817 with the permission types is in the joint tree `kit/joint-j1` at `5dfa68d00`: its code and tests there are the same as at `47802e2d8`. Its run has started, on arm64, x86_64 and macOS; it is the first on Linux for the permission types.
- 2026-12-23T15:41Z The apps service's final interface has a branch in three places, and the reader has them: a source's default (or not given), the one Look describes, and the installed one in Access. Commit ad2c7b2fd on kit/t817-permissions.
  - Checked on the Mac against the service's file: 9 of 9 tests of the reader pass, and with any one of the file's branch lines taken out the interface test fails. Not run on Linux; the joint run under way does not have this commit.
- 2026-12-23T17:20Z checked: Name the Kit entry point for each consumer and coordinate request limits and availability with T807. Keep the example independent of an installed service.
- 2026-12-23T17:20Z checked: Check split and combined replies, missing values, terminal errors and interrupted reads against fixtures. Share any further dependencies with Apps.
- 2026-12-23T17:20Z done

## Result

On main (ced1f0315, 6db11f9c4). callService and followService make one call a connection; the apps service has typed readers (list, look, access, refresh) and startFakeService is the stand-in for tests (D237).

Split and combined replies, missing values, errors and cut-off reads are checked against fixtures. The real service (T807) lands on the base system's side.
