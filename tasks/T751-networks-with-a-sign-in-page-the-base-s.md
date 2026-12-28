---
id: T751
title: Networks with a sign-in page: the base's half, noticing one and saying so
status: in-progress
owner: t-network-service
area: os
created: 2026-12-23
updated: 2026-12-28T19:13Z
blocked: Ready. It lands with the eighteenth joint branch; where the real server runs waits for the owner (T2329).
---

## Goal

Hotel, airport and other networks that want a sign-in page first: the base notices such a network and tells the desktop, which opens the page in a window of its own and closes it once the machine is online.

The owner, 2026-12-23, on the review of Omarchy (T607, point 8): "Yes, like macOS."

The base's half is here: how a network that wants a sign-in is recognized, by whom, and how the desktop hears it and hears that it is over. The window is the desktop's half.

Two things are open. D113 allows time sync and OS updates before anyone signs in and does not name such a check (Q117): this task begins with the check while a person is signed in, and leaves the question alone. And the check asks a server on the internet: which one, and what it can learn from being asked, is written down before anything is built.

Not in the critical path.

## Choice

Hotel and airport Wi-Fi often wants a sign-in page first. You said "Yes, like macOS": the page opens by itself in a small window. The design is written, and its first version can be built without an answer from you. Two things are yours to decide.

How it works: when you join a network, the computer asks one plain web question over it. If a page answers that has no business there, the network wants a sign-in, and the window opens. The first version asks an address that belongs to nobody, so only such a network ever answers.

a) May every computer ask a small server of ours "am I online?" when it joins a network?
Example: you open the laptop at an airport and the airport's own line is down. With the server the menu says "No internet". Without it, only "Connected". Some sign-in pages are also only found this way.
The server would see the network's public address, the time, and that it is one of our computers. We would keep nothing about a single request, and Settings has a switch to turn it off. Apple, Google, Mozilla and GNOME each run such a server.
Recommended: yes, a server of ours, when we have a place to run it.

b) May the setup of a new computer ask as well?
Your rule is that before anyone signs in, only the clock and system updates use the network. During setup nobody has an account yet, but a person is there and has just picked the Wi-Fi. Example: somebody sets up a new laptop in a hotel. Without the question, setup cannot get past the hotel's page.
Recommended: yes, for the setup only. The sign-in screen of a computer that is already set up still asks nothing.

1. Both as recommended
2. I answer point by point
3. No server: only what works without one

Lean: 1

## Answer

- 2026-12-28T08:01Z option 1: Both as recommended

## Done when

- [x] A short page: how the check works, whom it asks and what that server learns, how the desktop hears the state
- [ ] On our image, a network that answers with a sign-in page is reported as such, and as online after the sign-in; seen in a test with a server of the test's own

## Log

- 2026-12-27T18:08Z started
- 2026-12-27T18:09Z assigned: t-network-service
- 2026-12-27T18:20Z The page is written and with the coordinator, with one question for the owner in it; nothing is built.
  - Tried with a hotel network, name servers and a web server all made by the test; nobody else's server was asked.
  - NetworkManager's own check notices such a network in 0.2 s, but it does not say which page to open, and it runs with nobody signed in.
  - So a small program of ours without rights asks, and it stays the same when our own manager comes.
  - The first stage needs no server: a plain question to an address that is nobody's. Only a network that catches every page answers it.
  - A second stage with a server of ours adds online and no internet. That server is the owner's question.
  - Also tried: check and sign-in window still get through while a VPN takes all names and blocks the person's other traffic. The page was a plain one, and the web engine was not part of it.
- 2026-12-27T18:21Z asked: Hotel and airport Wi-Fi often wants a sign-in page first. You said "Yes, like macOS": the page opens by itself in a small window. The design is written, and its first version can be built without an answer from you. Two things are yours to decide. How it works: when you join a network, the computer asks one plain web question over it. If a page answers that has no business there, the network wants a sign-in, and the window opens. The first version asks an address that belongs to nobody, so only such a network ever answers. a) May every computer ask a small server of ours "am I online?" when it joins a network? Example: you open the laptop at an airport and the airport's own line is down. With the server the menu says "No internet". Without it, only "Connected". Some sign-in pages are also only found this way. The server would see the network's public address, the time, and that it is one of our computers. We would keep nothing about a single request, and Settings has a switch to turn it off. Apple, Google, Mozilla and GNOME each run such a server. Recommended: yes, a server of ours, when we have a place to run it. b) May the setup of a new computer ask as well? Your rule is that before anyone signs in, only the clock and system updates use the network. During setup nobody has an account yet, but a person is there and has just picked the Wi-Fi. Example: somebody sets up a new laptop in a hotel. Without the question, setup cannot get past the hotel's page. Recommended: yes, for the setup only. The sign-in screen of a computer that is already set up still asks nothing. (1: Both as recommended; 2: I answer point by point; 3: No server: only what works without one)
- 2026-12-27T18:21Z checked: A short page: how the check works, whom it asks and what that server learns, how the desktop hears the state
- 2026-12-27T18:21Z The design is read and accepted by the coordinator. The first version, which asks no server, is built now: a small program with its own user and no rights finds the page, and the network service says so in its file. The window and its way out are the desktop's part and come with the web view.
- 2026-12-27T18:21Z The page is accepted. Stage 1 is being built on base/network-check: the check, its place in the service, and its tests. The way out for the window waits for the window.
- 2026-12-27T18:31Z The check and its place in the service are written, with their tests (9 and 59 pass on the build machine).
  - The program is called rouge-online: the registry refuses a name that is another service's name with more after a dash. It has no crate and follows, looks up and opens nothing.
  - Next: the units, the element, the texts, then the tests on the image.
- 2026-12-27T18:44Z main is merged (the thirteenth joint branch is in it).
  - As settled with the desktop and the apps: a join, a sleep and a wake each take away what was found, until the first answer after them; the service hears the sleep from the login service itself. Whoever asks within three seconds hears the last answer and no error.
  - 61 tests of the service and 9 of the new program pass. The tests on the image, NW19 to NW23, are written; the first run of them comes now.
- 2026-12-27T19:29Z The first version's text is read by the coordinator: a small program that asks one address that is nobody's, reads one reply and ends, and a call for it in the network service. Both outside readings of it have begun. The run on an image is under way.
- 2026-12-27T19:38Z Both outside readings are judged: review points to repair, among them an answer that came back after a cable was plugged in and out.
  - One thing gets simpler: the address of the network's page is no longer handed on. The sign-in window always opens the one fixed address, and the network sends it on to its page.
- 2026-12-27T19:44Z Review points repaired: the check hands on no page address any more, only sign_in or unknown.
  - What was found goes for good as soon as the computer is on anything else (cable in and out again, a sleep, a wake).
  - 60 + 5 unit tests pass; the first image run is in its tests, the next push waits for it.
- 2026-12-27T20:07Z First image run: the sign-in screen, the setup and another service are refused, and nobody asks by itself (10 checks); a hotel's network is noticed, once per question (9 checks).
  - A sleep takes the answer away while NetworkManager stands still: seen. Then the test took its stand-in for the sleep away too early and the machine really slept: a fault of the test, repaired.
  - NetworkManager 1.58.1 does not ask for a network's own announcement (option 114) and hands none on, so it is not used.
  - Second run is on its way, with the review points in it.
- 2026-12-27T20:08Z The version after the review is read and accepted by the coordinator. Left: this image run, one run with the check taken out, the fourteenth, a full run.
- 2026-12-27T20:09Z The version after the review is read and accepted: the service that asks looks at one line of the reply and says one of two words; the page's address is not kept at all. Its image tests are running.
- 2026-12-27T20:50Z Second image run: NW19 to NW22 pass (44 checks), the sleep and the wake among them; in NW23 one of 19 checks is red.
  - That one is G22's comparison of a unit's locks with its process. The unit has one line more now, and `service-check` asks for it in every unit.
  - Next is the run with the check taken out, which has to be red.
- 2026-12-27T21:25Z With the check taken out, NW19 is red as it has to be: the answer is unknown at once, and the test's hotel sees no request. That commit is undone.
  - New rule in service-check: a unit with ProtectKernelTunables=yes also has PrivateNetwork=yes or BindReadOnlyPaths=/sys. It refuses no unit of today.
  - The fourteenth is merged; the full run is on its way.
- 2026-12-27T22:35Z The full run on 8dbb8edf7 is green (52173733821), and the accounts run beside it.
  - NW19 to NW23 pass, 63 checks; NW18, the other network tests and G22 pass too.
  - Stage 1 is ready for the coordinator to land.
- 2026-12-28T01:45Z Stage 1 is on main with the fifteenth joint branch: `unknown`, `sign_in` and `offline` are told apart. `online` waits for the owner's answer.
- 2026-12-28T07:04Z priority: high
- 2026-12-28T08:01Z answered: option 1 (Both as recommended)
- 2026-12-28T08:03Z priority: cleared
- 2026-12-28T08:08Z The owner's answer is recorded as D453. Next on a branch: the setup of a new computer may call the check. Then the question to a server, over plain web and HTTPS, tried against a server of the test's own. The real server is a task of its own, T2329.
- 2026-12-28T08:09Z started
- 2026-12-28T08:09Z The owner's answer (D453) is in work: first the setup of a new computer may ask too, on a small branch of its own; then the question to a server of ours.
- 2026-12-28T08:23Z Piece 1 is pushed (base/setup-check): the setup of a new computer may ask while it is at the screen; the sign-in screen and a setup behind another screen may not.
  - 60 unit tests pass; the test for this fails when either half of the rule is taken away. The image run with NW19 to NW23 is on its way.
  - For the question to a server: a throwaway trial with the system's own TLS library was measured on the build machine; the note goes to the coordinator before any code.
- 2026-12-28T08:30Z Stage 2, the question to a server: the interface's lines are settled (sign_in_open), the code is being written on base/online-server
  - Asked over HTTPS first; the plain question goes beside it after 0.7 s
  - A caught plain question waits for an HTTPS connection that has come about already
  - The servers' file has a last day; after it the computer does as in stage 1
- 2026-12-28T08:51Z The setup of a new computer may ask too (D453): run 52255996680 is green, NW19 to NW23 pass
  - With the sign-in screen in front, it and the setup behind it are refused and nobody is asked
  - With the setup at the screen its call is one question
  - Branch base/setup-check, commit 66c84464c; the last run before a merge is still to be a full one
- 2026-12-28T08:51Z The setup's part is read, and green on an image (run 52255996680, NW19 to NW23): the setup of a new computer may have the network asked while it is at the screen, the sign-in screen never. It goes into the eighteenth. The question to a server of ours is written against a server that the test makes; on a network that drops secure connections without a word, the sign-in page is found after 0.75 s.
- 2026-12-28T09:02Z The question to a server is written: base/online-server, commit 1110b24e8, run 52261908808 is going
  - No server is named in the image, so a computer asks nobody's address as before
  - Unit tests: 23 of rouge-online, 62 of rouge-network, against servers that the tests make
  - The interface has sign_in_open, with three example lines for the desktop
  - New record NW25: a server of the test's own on the image
- 2026-12-28T09:41Z Run 52261908808: NW19 to NW23 pass, NW25 red in one of 18 checks
  - The fault was the test's own server: it hung up after the first message's second packet, where it should stay silent
  - Shown on the build machine both ways, and repaired; the program is unchanged
  - The run goes again
- 2026-12-28T09:48Z Both outside reviews of the second part are read. One fault found: with the first server silent and a sign-in page that holds the secure connection open, the answer was "unknown" instead of "sign-in page".
  - It is being repaired, with small points beside it.
  - The one red check of the last run was the test's own fault, and is repaired.
- 2026-12-28T09:56Z The points of both outside readings are repaired in one commit, which goes up when the current run has ended
  - A page that was caught at the second server counts at the end of the round
  - The build tries the servers' file as the program does
- 2026-12-28T10:17Z Run 52268430291 on b94798ac4 is green: NW19 to NW23 and NW25 pass. Pushed 5e97c8dd2, the repairs from both readings, with the same tests named
- 2026-12-28T10:56Z Run 52274213962 on 5e97c8dd2 is green: NW19 to NW23 and NW25 pass on x86_64.
  - The repair's diff is with the coordinator. The branch merges with today's main without a conflict.
- 2026-12-28T11:08Z The coordinator has read the repair and accepts it. The piece waits for the eighteenth joint branch, where the full set runs on x86_64 and aarch64. base/online-server stays as it is.
- 2026-12-28T11:19Z The repairs after the outside readings are read and accepted, and their run is green on x86_64. Waits for the eighteenth joint branch.
- 2026-12-28T13:01Z The repair of the second stage (a question to a server) is green and ready on base/online-server. It lands with the eighteenth image.
- 2026-12-28T13:01Z blocked: Ready. It lands with the eighteenth joint branch; where the real server runs waits for the owner (T2329).
- 2026-12-28T18:50Z In tonight's landing. Its full run is in its tests since 18:37Z; it goes to main once the red rows, all of them faults of tests, are green with their repairs on the same image.
- 2026-12-28T19:13Z On main with the eighteenth joint branch (run 52346729081): a network that wants a sign-in page is noticed, and the setup of a new computer may ask too. Left: T2329 runs, and one computer asks it.
