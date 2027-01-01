---
id: T2732
title: Web engine: pages are shut in on Linux, by the engine's own protection
status: in-progress
owner: kit-coordinator
area: kit
created: 2026-12-30
updated: 2027-01-01T15:39Z
parent: T1662
---

## Goal

Our web engine runs today with its own protection switched off, as our documentation says. A page that breaks into its process can do what the app can.

The browser is meant for daily work on the M1 laptop. Nobody should sign in to an account in it before this is done.

The trial with a ready-made Chromium (T1674) showed that it can be done on our system with no new permission: the engine asks Flatpak for one smaller sandbox for its pages, and keeps its own filter on.

The first question is whether our ready-made engine can do the same without being built from source. If it cannot, the smallest change it needs is written down with what a build costs.

The stricter form, with no network in that place and file rules for each page, comes after it where it needs a change in the engine itself.

## Choice

May we send two small repairs to the author of zypak, a free program that our browser uses?

**Why we need it.** Every web page in Cosmos should run locked in, so that a bad page cannot reach your files or other pages. The browser's engine is Chromium, and it can lock its pages in by itself. Inside a packaged app the system does not let it do that directly.

**What zypak is.** A small helper that sits between the two. When Chromium asks for a locked-in place for a page, zypak asks the system for one in the way that packaged apps are allowed to. Other Chromium browsers and apps packaged this way for Linux use it too. Without it, Cosmos shows no page at all.

**What we changed in it:**
- It holds a private line to the part that starts and stops pages. Now only the one program that needs this line gets it.
- It keeps better track of the pages it started: it notices when one has ended, and stopping one reaches the right one.

**What the question is.** The changes work for us either way and come with the browser. Offered to the author, everybody gets them, and we need not carry them through every new version. It costs us a short message and perhaps some questions back. Nothing is sent without your yes.

1. Yes, offer both to its author
2. Not now, only keep them ourselves

Lean: 1

## Answer

- 2026-12-30T23:04Z option 2: Not now, only keep them ourselves; Keep track in the centralized place where we keep track of where we should upstream changes.

## Done when

- [ ] In a packaged app on our image, each page's process has the engine's filter on and lives in a smaller sandbox, on both processor types and with 16 KiB memory pages
- [ ] Where that protection cannot start, no page is shown and the app is told why; nothing runs unprotected instead
- [ ] The probe of T1676 reaches no file of the person's or the app's, no bus and no other page's process from a page's place; what it can still reach is written down
- [ ] Start of the engine, a new page and memory are measured with it and without it
- [ ] Read by both outside readers before it lands

## Log

- 2026-12-30T05:57Z started
- 2026-12-30T05:57Z Reading the plan and the engine's start. First question: can the ready-made engine use Flatpak's smaller sandbox for its pages.
- 2026-12-30T06:00Z Read the helper that packaged Chromium programs use (zypak v2025.09, BSD). Next: a real Flatpak sandbox with our own engine, in a Linux build machine first (arm64), then a hosted x86_64 runner.
- 2026-12-30T06:49Z arm64, Linux build machine, real Flatpak with only the network permission, our ready-made engine:
  - with its protection switched on and nothing else, it refuses to start, so no page is shown
  - with zypak, the first failure is only a missing variable that the framework clears
  - A hosted x86_64 run of the same trial is going (gh-52697766647).
- 2026-12-30T07:24Z The answer is yes: our ready-made engine, unpatched, runs with its own protection on in a Flatpak app with no permission added, by way of zypak (or a small helper of our own).
  - Seen from outside on arm64 (build machine, Flatpak 1.18.6) and x86_64 and arm64 (hosted, 1.14.6): each page's process has two filters, no new privileges, and sits in a smaller sandbox without network; the engine reports itself adequately sandboxed.
  - With no helper the engine refuses to start, so no page is shown.
  - A first page takes about 0.2 s longer; further pages and memory are about the same.
  - Not tried: 16 KiB pages, our image, a graphics card.
  - No dependency added; the choice of helper is with the coordinator.
  - Second piece, on kit/t-engine-sandbox (27a596a854): protection on by default on Linux; a package with no helper shows no page and says why. Its checks were seen red without the code. The workflow run is going (52702579981).
- 2026-12-30T10:04Z Decided by the coordinator: the helper that lets the engine shut its pages in inside a package is zypak, at a pinned commit and built from source, in the engine's own extension. A helper of our own would do the same work with more code to keep safe. If zypak fails on 16 KiB pages or on our image, that is looked at again.
- 2026-12-30T10:05Z Taken over by the next agent. Read the workflow run 52702579981: red only on the four strokes checks on x86_64, a known test correction that this branch lacks. Next: join the Build 81 branch, then the trial on each system.
- 2026-12-30T10:34Z Trial on arm64 with 4 KiB pages (build machine) and hosted jobs are going. Seen so far: in a package with only the network shared, pages are shut in with the helper; a missing helper shows no page. Added in code: the engine now also shows no page, and says why, when Flatpak gives no smaller sandbox or the engine was updated under the open app. Next: the same in a virtual machine with 16 KiB pages.
- 2026-12-30T10:50Z Hosted jobs on x86_64 and arm64 (4 KiB pages, a Flatpak with only the network shared, the engine as an extension of the app): pages are shut in (gh-52731818977, gh-52731822693, both passed), and the refusal and update checks pass. Waiting for room to start the 16 KiB virtual machine.
- 2026-12-30T11:11Z 16 KiB pages, on our own image in a virtual machine (kernel 7.4.0-pages16k, image of run 52660840838, deleted after): the engine as an extension of a packaged app shuts its pages in; the refusal and update checks pass. Found on the way: our image gives a packaged app its own network, and asks the person before an app's first start.
- 2026-12-30T11:12Z The 16 KiB virtual machine is stopped and removed: its check is finished and the 3 GB are free for the next test. No machine of this task is running, and none will be started again.
- 2026-12-30T11:16Z This piece is finished. Verdict: the ready-made engine shuts its pages in through zypak in a package with only the network shared, on x86_64 and arm64 (hosted jobs) and on arm64 with 16 KiB pages (our image, in a virtual machine). Head 43d8cc3aa2 on kit/t-engine-sandbox. Next: the delivery parts go to the OS coordinator, then both outside readers.
- 2026-12-30T11:20Z Read by the coordinator at 43d8cc3aa2. Pages are shut in through the helper in a package on x86_64 and arm64 (4 KiB pages, hosted), and on our own image with 16 KiB pages in a virtual machine.
  - Without the helper, or when the engine was updated under an open app, no page is shown and the page says why.
  - What the image needs is with OS. The kit side lands with it or after it, not before: today's packages would show no page.
  - Next: the outside readings, then Build 82.
- 2026-12-30T11:30Z Both outside readings are in and sorted by the coordinator. A second round follows, with changes on our side and a few to the helper program that we would ship.
  - Open pages will need an explicit switch, also outside a package.
  - Each way a start can fail gives its reason to the app, within one time limit.
- 2026-12-30T11:30Z assigned: Kit agent (page protection, round 2)
- 2026-12-30T11:34Z Second round started: the two outside readings are in, the points on our side and in the helper are being checked and worked.
- 2026-12-30T13:51Z Back at work after a pause: reading the hosted trial's results. Meant for Build 82.
- 2026-12-30T14:08Z Hosted trials of the engine in a package are running on both processors; earlier checks of the web view passed.
- 2026-12-30T14:27Z Hosted trials in a package passed on both processors; one more round is running on the latest change.
- 2026-12-30T14:46Z The latest round of hosted trials passed on both processors. Work is on the branch, ready for the coordinator's review; what the base system needs is written down for its coordinator. Meant for Build 82.
- 2026-12-30T14:47Z The second round is read by the coordinator: accepted for desktop 82 (bec7e738e9), checks green on both processors in a real package. It needs the base's part (T2783) first or in the same image. Not checked: the full workflow, macOS, our own image.
- 2026-12-30T14:47Z asked: We carry two small changes to zypak, the free helper that shuts web pages in inside a package. They are in our public repository. Shall we also offer them to its author? (1: Yes, offer both; 2: Not now)
- 2026-12-30T18:54Z Joined with the current main; the check of a page's process was extended and passes on both processors. The full framework run and two packaged trials are running. Meant for Build 82.
- 2026-12-30T19:22Z The full framework run found one missing line in the list of notices; added, and the run started again with both processors. The packaged trials passed. Meant for Build 82.
- 2026-12-30T20:23Z The full framework run had two failures in parts this work does not touch; those jobs are running again, and x86_64 follows them. Meant for Build 82.
- 2026-12-30T21:14Z The full framework run passed on both processors, with the macOS build, after two unrelated jobs were run again. Ready for review and for the base system. Meant for Build 82.
- 2026-12-30T21:17Z assigned: kit-coordinator
- 2026-12-30T21:17Z Read whole and accepted; joined into the 82nd build's branch (e145773f87), whose final full runs are going: 52841789706, 52841793320. It goes into an image only together with the helper in the web engine's extension (T2783).
- 2026-12-30T23:01Z answered: I don't understand the question. Explain better what zypak is, why we need it, and what the changes are.
- 2026-12-30T23:01Z asked: May we send two small repairs to the author of zypak, a free program that our browser uses? **Why we need it.** Every web page in Cosmos should run locked in, so that a bad page cannot reach your files or other pages. The browser's engine is Chromium, and it can lock its pages in by itself. Inside a packaged app the system does not let it do that directly. **What zypak is.** A small helper that sits between the two. When Chromium asks for a locked-in place for a page, zypak asks the system for one in the way that packaged apps are allowed to. Other Chromium browsers and apps packaged this way for Linux use it too. Without it, Cosmos shows no page at all. **What we changed in it:** - It holds a private line to the part that starts and stops pages. Now only the one program that needs this line gets it. - It keeps better track of the pages it started: it notices when one has ended, and stopping one reaches the right one. **What the question is.** The changes work for us either way and come with the browser. Offered to the author, everybody gets them, and we need not carry them through every new version. It costs us a short message and perhaps some questions back. Nothing is sent without your yes. (1: Yes, offer both to its author; 2: Not now, only keep them ourselves)
- 2026-12-30T23:01Z The question to the owner is written anew, with what zypak is, why it is needed and what the two changes do. The kit side is not held up by it.
- 2026-12-30T23:04Z answered: option 2 (Not now, only keep them ourselves); Keep track in the centralized place where we keep track of where we should upstream changes.
- 2026-12-30T23:04Z The owner answered, 2026-12-30: not now, only keep the two changes ourselves, and "Keep track in the centralized place where we keep track of where we should upstream changes."
  - Both are in that list already, os/docs/upstream.md, which reaches main with the 82nd build. Their state there becomes: not now, the owner, 2026-12-30. Nothing is sent.
- 2026-12-30T23:24Z What is built of this is on main with the desktop's 82nd build (3fe5ae3bbe), checked on both processors. It reaches a computer with the image that takes this build, which OS decides. Open for the points left under "Done when".
- 2027-01-01T15:39Z Image 40, x86_64 only (full run 53133603452, play set): Cosmos's page processes have the system call filter, no new rights, no person's file, no network of their own, no bus and no other process in sight. arm64 and 16 KiB pages are not seen on this image.
