---
id: T2143
title: Apps: what an app with the network right reaches on this computer itself
status: done
owner: t2143-app-network
area: os
created: 2026-12-27
updated: 2026-12-29T00:02Z
parent: T1940
---

## Goal

An app that may use the network reaches the internet and the home network. What it reaches and learns on this computer itself is decided on purpose, and not left to how Linux shares one network between all programs.

It comes from the check of T1983, which looks at everything else an app of one person can learn about another's programs. It is settled before a second sign-in is offered to anybody (T1940).

First a page with a small trial: what each way costs in speed and memory, what stops working (a browser that opens a page served by a program on the same computer, printing, finding devices at home), and one recommendation.

## Choice

How should apps that may use the internet share one computer?

How it works under the hood: Linux gives all programs one network. With Flatpak, an app that may use the internet gets that same one. It includes `localhost`, the address by which programs on one computer talk to each other. Before two people can be signed in at once, that has to be split.

What I recommend: each person's apps get a small network of their own. A helper program (`pasta`, already in our image, Podman uses it) carries everything to the real network and back. Tried on the test PC: calls, games and downloads are no worse than today.

It leaves three choices.

a) May your own apps still reach each other on `localhost`?
- Example: an app says "sign in with your browser", and the browser hands the answer back to the app over `localhost`. Password managers and web pages you are developing work that way too.
- My lean: yes. Cutting every app off alone is stricter, but all of these break until we write a bridge for them.

b) What about finding devices at home?
- Example: a browser looks for your TV to cast a video. The helper carries that question out, but not the answer back, so it stops working.
- My lean: we write a small relay that brings back casting, speakers and printers, before any app is offered to people. LocalSend and games played over the home network look for each other in ways of their own, and each needs a line added by name.
- The other way: such an app may ask for the computer's real network, and gives up this protection.

c) May other devices at home reach a server inside an app?
- Example: your phone joins a game that an app on the computer hosts.
- My lean: only after you turn it on for that app.

Not urgent for the apps themselves. It holds up signing in a second person beside the first.

1. All three as recommended
2. I answer point by point
3. Cut every app off alone, also from your own other apps

Lean: 1

## Answer

- 2026-12-28T08:24Z option 1: All three as recommended; For C: could we detect when an app wants that based on whether it listens on 127.0.0.1 or 0.0.0.0? Also, let's now decide how we're going to support in-flatpak VPNs. I need to be able to install a Tailscale flatpak and, when enabled, connect my whole session to that network, including other apps (but not other users). Like VPNs work in iOS.

## Done when

- [x] A page with the ways, what each costs and what it breaks, and one recommendation, accepted by the coordinator
- [x] What the owner has to rule on is in the inbox
- [x] G28 judges an app with the network right like every other view, with nothing left to count

## Log

- 2026-12-27T17:54Z assigned: t1983-proc-list
- 2026-12-27T17:54Z started
- 2026-12-27T17:54Z The page is being written.
- 2026-12-27T18:26Z The page is there, for the coordinator to read.
- 2026-12-27T18:26Z checked: A page with the ways, what each costs and what it breaks, and one recommendation, accepted by the coordinator
- 2026-12-27T18:30Z A pack for the test PC is ready for the coordinator, to measure a call's delay and more on the real hardware.
- 2026-12-27T18:40Z Tried on the test PC, on our image: calls and games through the helper are no worse than today, also with every core busy, once the helper gets the same share of the processor as the app in front.
  - Downloads stay far above what the computer's wire carries.
  - The rule on the helper works on our kernel.
  - Every one of 188 helpers ended by itself. The one that once stayed in the first trial was not seen again.
- 2026-12-27T18:40Z asked: How should apps that may use the internet share one computer? How it works under the hood: Linux gives all programs one network. With Flatpak, an app that may use the internet gets that same one. It includes `localhost`, the address by which programs on one computer talk to each other. Before two people can be signed in at once, that has to be split. What I recommend: each person's apps get a small network of their own. A helper program (`pasta`, already in our image, Podman uses it) carries everything to the real network and back. Tried on the test PC: calls, games and downloads are no worse than today. It leaves three choices. a) May your own apps still reach each other on `localhost`? - Example: an app says "sign in with your browser", and the browser hands the answer back to the app over `localhost`. Password managers and web pages you are developing work that way too. - My lean: yes. Cutting every app off alone is stricter, but all of these break until we write a bridge for them. b) What about finding devices at home? - Example: a browser looks for your TV to cast a video. The helper carries that question out, but not the answer back, so it stops working. - My lean: we write a small relay that brings back casting, speakers and printers, before any app is offered to people. LocalSend and games played over the home network look for each other in ways of their own, and each needs a line added by name. - The other way: such an app may ask for the computer's real network, and gives up this protection. c) May other devices at home reach a server inside an app? - Example: your phone joins a game that an app on the computer hosts. - My lean: only after you turn it on for that app. Not urgent for the apps themselves. It holds up signing in a second person beside the first. (1: All three as recommended; 2: I answer point by point; 3: Cut every app off alone, also from your own other apps)
- 2026-12-27T18:40Z checked: What the owner has to rule on is in the inbox
- 2026-12-28T07:04Z priority: high
- 2026-12-28T08:24Z answered: option 1 (All three as recommended); For C: could we detect when an app wants that based on whether it listens on 127.0.0.1 or 0.0.0.0? Also, let's now decide how we're going to support in-flatpak VPNs. I need to be able to install a Tailscale flatpak and, when enabled, connect my whole session to that network, including other apps (but not other users). Like VPNs work in iOS.
- 2026-12-28T08:28Z The owner's answer is recorded: D454 (each person's apps share a network of their own) and D455 (a VPN carries its own person's whole session).
  - Next is one design for both, name lookups by person included, then the network itself.
  - The relay that finds devices at home is T2333. Asking when an app waits for other devices is T2334: listening on every address is the moment to ask, and not a yes.
- 2026-12-28T08:30Z Apps and Kit looked for what of theirs would notice the change. No app and nothing of the desktop talks to a system service over localhost.
  - Tests that use it and have to be looked at when the network changes: Kit's web-probe and key_phases; ours app-view, app-delivery, apps-service and apps-jobs.
  - A server in a dev environment on localhost, opened in the browser, has to work. It gets a trial of its own.
- 2026-12-28T08:41Z Step 1: the design for the network and the names, with the dev environments' case, is written and waits for the coordinator. Nothing built.
- 2026-12-28T08:42Z The design for the network and for names by person is accepted, and building begins.
  - Each signed-in person gets a network for their apps and dev environments, kept by a small program of their own and joined to the real one by a helper. An app never falls back to the computer's own network.
  - Names are answered by person. Tried with two people: the VPN of one answered that person's app, dev environment and own programs, and the other person got the computer's answers.
  - A server in a dev environment on localhost opens in the browser, and two people can each use the same port.
  - Order: the network; apps and dev environments together; names with the VPN's service (T1114); then finding devices (T2333) and the question for a waiting app (T2334). A second sign-in waits for the first two only.
  - Not tried yet, and first in line: a real app started this way, with its files, its graphics and its permissions.
- 2026-12-28T08:43Z Step 2 accepted and started on base/app-network. First: a real Flatpak app under the launcher, with our patches, before anything is polished.
- 2026-12-28T09:04Z priority: cleared
- 2026-12-28T09:40Z A real Flatpak app under the launcher was tried on the build machine. One thing has to change before building on; the coordinator has the account.
- 2026-12-28T09:48Z Tried with a real app: its window, a document, a notification and the apps' own inner sandboxes work inside the person's network.
  - The network gets two layers in place of one, so that an app keeps its person's number and has no right over the network.
  - Next: the first piece in an image, and Podman in the same network.
- 2026-12-28T10:19Z Pieces 1 and 2 are on base/app-network (3b839d09e), pushed with G35. The second trial with a real app, the file chooser included, passed on the build machine.
- 2026-12-28T11:00Z The first run of G35 was red: the holder was not enabled at sign-in. Fixed (c4bc7d52e); a second run is under way with G35, G28 and S1.
- 2026-12-28T11:26Z Second run: G28 and S1 passed; G35 red only on the name of the interface inside, which followed the computer's. Fixed (8cb48fe7f), third run under way.
- 2026-12-28T11:57Z G35 passed on the x86_64 image (8cb48fe7f). G28 and S1 passed on the commit before. Ready for the two outside readers; a full run is still needed before a merge.
- 2026-12-28T11:59Z The network of their own for each person's apps works on the image: the test of it passed, also with no network at the start and with IPv6 alone. The code is read by the coordinator and is with both outside readers.
  - A simpler lock than designed is accepted: the helper cannot use the way to this computer's own addresses at all, and looks at each start that this holds.
- 2026-12-28T12:14Z Two outside readers have read the network for each person's apps. One round of repairs:
  - The part that holds the network can end and come back without running apps losing it.
  - More room for name lookups, limits for the helper, and addresses inside that do not collide with a home or office network.
  - The test asks more: one app that keeps running while the network comes and goes, and the same from inside a container.
- 2026-12-28T12:46Z The repairs from the two readings are written and committed on the branch, not pushed. The session restarts: a handoff is in the build folder.
- 2026-12-28T12:57Z Taken up again after the session change: the crate is built and tested first, then the size of the network's packets is measured again on a quiet machine.
- 2026-12-28T13:09Z assigned: t2143-app-network
- 2026-12-28T13:11Z The source checks pass on the repairs (36 passed, 3 need Linux), the units and the element lists among them.
  - Waiting since 12:56Z for the shared build machine, which is busy and short of memory: the crate's build and tests are in its queue, and two trials are written and queued behind them.
  - The first trial says what a larger packet inside breaks, the second what an app finds on a home network through the helper.
- 2026-12-28T14:03Z The repairs build without a warning and their tests pass.
  - Measured again on a quiet machine, three times each: with packets of 1500 bytes inside, a download ran at about a fifth of the speed it has with the largest size (65520), and an upload at 13 to 28 MiB/s against 238 or more.
  - Nothing was seen that works with 1500 and fails with the largest. The other way round there is: a datagram over 1472 bytes never arrived with 1500, and arrives with 65520. So the largest is taken, and G35 gets a check for it.
  - What an app finds on a home network through the helper is measured too, with nine ways that programs use. The table goes to the coordinator.
- 2026-12-28T14:15Z Correction to the entry before: an upload with the largest size is not always 238 MiB/s or more. Eight more tries of two seconds each gave 64 to 923 (middle 130), and 23 to 49 with 1500 (middle 25). Without the helper it was 1469 or more.
  - The largest size stays the better one. But uploads through the helper wait at every size while the processor is idle, so something else holds them back. It is measured next on a line of ordinary speed and delay, where it may or may not be felt.
- 2026-12-28T14:35Z Over a line of 1 Gbit/s the largest packet size costs nothing: up and down fill the line, near and far, as without the helper. With 1500 an upload got 8 to 48 MiB/s of about 108.
  - The holder and the helper were tried again as real units on the code as it is now: ping, IPv6, a datagram of 9000 bytes, and the same network after the holder was killed. Nothing of the computer was reached.
  - All is in local commits, not pushed. The diff goes to the coordinator for reading. G35 in its new form has not run yet.
- 2026-12-28T14:37Z Read by the coordinator and pushed: cd76721c2, run 52316840974 (the image and G35 in its new form). Both outside readings go beside it; the code stays as it is meanwhile.
- 2026-12-28T14:38Z The coordinator, after reading: this piece does not land on main before the relay that finds devices at home (T2333), or before the owner has said that it may. Finding a TV, a printer or a game at home would stop working until then, and a person notices that.
- 2026-12-28T14:43Z G35 as pushed would have stopped after its new check: the size that came back had taken the name of the look before it. Repaired in the test alone and pushed (run 52317963597); the run before it is cancelled.
  - Every part of the test was run with stand-in answers: the old file stops there, the new one runs to its end in all five.
  - Review points repaired come in one more push, after this run and the second reading.
- 2026-12-28T15:40Z One check of the image test is red and being repaired; it goes into the round of repairs that is under way.
- 2026-12-28T16:57Z Two commits for the coordinator to read, on the branch and not pushed: the review points repaired, and the red check repaired.
  - Both build without a warning and pass their tests. The source checks pass.
  - The image test has new checks for each repair. It has not run on an image yet.
- 2026-12-28T17:08Z The range is read and approved. The push waits for the coordinator's word, as the hosted machines are in use.
  - The check of containers is stricter now.
- 2026-12-28T17:53Z All local runs on the final tree are green. The push waits for the coordinator's word.
- 2026-12-28T19:08Z The twenty-first joint branch is merged into the work branch, locally. Three lists had a new line on both sides; both are kept. The source checks are green. The coordinator reads the merge before the push.
- 2026-12-28T19:09Z Pushed with the twenty-first joint branch merged in; run 52365314623 builds the image and runs G35.
- 2026-12-28T20:15Z Run 52365314623: the image is built and G35 has 4 red rows of 137, by two faults of the test itself.
  - On x86 the program pasta runs under another name, and Podman's client was called without the person's variables. Both are repaired.
  - All other rows are green, among them those on what is sent to many and those on containers.
- 2026-12-28T20:23Z In the twenty-second joint branch, whose full run is 52378108775 since 20:22Z. Its rows are read when that run's tests have ended.
- 2026-12-28T20:56Z G35 is green on an image, 138 rows of 138 (run 52377679034), with both repairs of the test in it.
  - This is the relay's branch, which holds all of this task's work. On x86 the helper is started again when pasta alone ends.
- 2026-12-28T21:07Z Decided by the lead coordinator (2026-12-28): each app's own network lands with the twenty-second, before the helper that finds devices at home (T2333), which follows in the twenty-third.
  - Only our development images are touched meanwhile, and no app on them looks for a TV, a speaker or a printer today.
- 2026-12-28T21:25Z The joint branch's check of the finished image found four faults in this task's units; all are repaired and pushed.
  - The helper refuses one more group of calls. The holder is an exception by name, as such a filter would take from containers the numbers they need.
- 2026-12-28T22:54Z Run 52393649404 (the twenty-second): image lint green on x86_64 and aarch64. G28 and G35 there are in the group people, still running; not read yet. G35 green on x86_64 in run 52397467942, 142 of 142 checks.
- 2026-12-28T23:03Z Run 52393649404, group people: G28 green on the image, an app with the network right judged like the others, nothing about the other person or the system. G35 red there: the test did not keep the first start's yes for its app's files; repaired in the test (e702e8c8f0), not run in a virtual machine.
- 2026-12-28T23:03Z checked: G28 judges an app with the network right like every other view, with nothing left to count
- 2026-12-28T23:48Z The people's group is green on the twenty-second's second run (52404729987): G35 with all 137 checks, and G28 for what an app with the network can see.
  - Nothing is left but the landing.
- 2026-12-29T00:02Z done

## Result

On main (463cddb27f, full run 52404729987). Each person's apps and containers share a network of their own; nothing of the computer or of another person can be reached from it (D454). Finding devices at home is T2333.
