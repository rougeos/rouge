---
id: T2344
title: Networks: only an administrator forgets one, the Wi-Fi switch is each account's, and each network sees another address
status: done
owner: t2344-network-rules
area: os
created: 2026-12-28
updated: 2026-12-28T19:13Z
parent: T197
---

## Goal

The network service keeps the owner's rules for a computer's networks (D462).

The owner on 2026-12-28, answering T898: "A. Only administrators. B. We could remember per account. C. Yes. D. Yes."

- Only an administrator makes the computer forget a saved network. Everybody else gets an answer of its own, so that the menu and Settings can say why.
- Whether Wi-Fi is on is remembered for each account. The choice of the person at the screen counts. An account that never touched the switch has it on. With nobody signed in it is as the last person left it.
- Each network sees a different hardware address of the computer, always the same one for the same network.

The fourth rule, that only the person at the screen changes networks, is built.

## Done when

- [x] A person who neither saved a network nor is an administrator cannot forget it by any call; whoever saved it first can, and an administrator can forget any (D465). Who is one is asked anew at each call
- [x] Two people with different choices each find Wi-Fi as they left it, after a sign-out, a switch and a restart, and a removed account leaves nothing behind
- [x] Two networks see two addresses, neither of them the card's own, and one network sees the same one again after a restart
- [x] Kit and Apps have the changed words of the interface before they are on main, with an example of each

## Log

- 2026-12-28T09:55Z started
- 2026-12-28T09:55Z Design first: the interface's new words, where each account's switch is kept, and the addresses go to the coordinator before anything is built
  - Who is an administrator is asked of the account service at each call; the base's crate has that already
  - NetworkManager's manual: a saved network can carry an address of its own
- 2026-12-28T09:56Z The design is with the coordinator: the words with their examples, the place of each account's switch, a change of the person in front, the addresses. Nothing is built before the answer
- 2026-12-28T10:19Z The owner changed the rule for forgetting on 2026-12-28 (D465, in the answer to T2224): whoever saved a network may forget it, an administrator any, everybody else with an administrator's password.
  - The service keeps who saved a network first. Settings is told "mine", "another person's" or "not known".
  - The administrator's question comes with T878's second stage.
- 2026-12-28T10:21Z The words of the interface stand, D465's among them (who saved a network: me, another, unknown), and are with the coordinator for Kit and Apps
  - Built so far, tests pass: the list, a change, forgetting, who is an administrator, each account's own switch, an address for each network. D465's rule comes next
  - Wi-Fi that was left off stays off over a restart from NetworkManager's own start: its small file of switches moves to the machine area
- 2026-12-28T10:58Z The base's files are written: the service's folder and its limit, NetworkManager's switch file in the machine area, and a check that stops the build when NetworkManager's own start line changes.
  - Next: the test NW26, the README, one image run.
- 2026-12-28T11:14Z The code, the base's files, the README and the test NW26 are written. One unit test's stand-in had a clock that a busy test could hold up; that is repaired.
  - The unit tests wait for the short-job slot of the build machine, about ten minutes a turn with seven others in the queue.
- 2026-12-28T11:36Z Pushed to base/network-rules, on top of base/online-server and today's main. All 81 unit tests pass, and the source checks pass.
  - The run names the network tests: NW1, NW4, NW8, NW10, NW18, NW24 and the new NW26.
- 2026-12-28T11:45Z Nine faults were put into the code one at a time, and each turned its test red: among them the note about who saved a network written after the network, anybody allowed to forget, and an old state of the list accepted.
  - The image run is under way.
- 2026-12-28T11:50Z The first image run stopped in the build after 8 minutes: the step that looks at NetworkManager's start line used a tool that is not there in the build. It is written with the shell alone now, tried here with four different units, and pushed again.
- 2026-12-28T12:32Z checked: Two people with different choices each find Wi-Fi as they left it, after a sign-out, a switch and a restart, and a removed account leaves nothing behind
- 2026-12-28T12:32Z checked: Two networks see two addresses, neither of them the card's own, and one network sees the same one again after a restart
- 2026-12-28T12:32Z Run 52288867122 is green: NW26 passes with its 45 checks (208 s), and so do NW1 to NW10, NW13, NW14, NW16 to NW18 and NW24, on x86_64.
  - In the 25 s after NetworkManager starts with Wi-Fi left off, the radio was never up, with a saved network near.
  - One check was added afterwards and has not run on the image: that the test sees the radio up while Wi-Fi is on.
  - The change is ready for both outside readings.
- 2026-12-28T12:40Z The image run is green: the calls for the saved networks, who may forget one, each person's own Wi-Fi switch, and an address of its own for each network (45 checks). The code is read; both outside readings are under way.
- 2026-12-28T12:40Z reworded item 1 of 'Done when'; it was: A person who is no administrator cannot forget a network by any call, and an administrator can; who is one is asked anew at each call
- 2026-12-28T12:40Z checked: A person who neither saved a network nor is an administrator cannot forget it by any call; whoever saved it first can, and an administrator can forget any (D465). Who is one is asked anew at each call
- 2026-12-28T12:50Z checked: Kit and Apps have the changed words of the interface before they are on main, with an example of each
- 2026-12-28T12:50Z The words of the interface are with the desktop's and the apps' coordinators, and the desktop accepted them. One of two outside readings is in; both are judged together next.
- 2026-12-28T12:56Z started
- 2026-12-28T13:01Z Both readings are being judged against the code, point by point
- 2026-12-28T13:09Z assigned: t2344-network-rules
- 2026-12-28T13:15Z Both outside readings are judged against the code; the review points that are true and worth it are repaired, each with a test of its own. The tests wait for the short-job slot, which is long today
- 2026-12-28T13:22Z Waiting since 13:01Z for the short-job slot: 17 jobs of up to 5 minutes are in the queue, and the build machine's load is 45 to 65
- 2026-12-28T13:52Z My jobs are out of the build machine's queue; the unit tests, clippy and the counter-checks go to hosted runners once the change is read and pushed
- 2026-12-28T13:53Z Review points repaired and committed locally, with a test for each; the interface's text says more exactly when a saved network's revision goes up, and that the list has 300 at the most
  - The unit tests ran once: 89 of 90. The red one was a fault of the test's own line, repaired since and not run again
  - Next: the change is read, then pushed; the suite, clippy and the counter-checks run on hosted runners
- 2026-12-28T13:56Z The change is read and pushed (abb6e833d). check-sources: 34 passed, 3 need Linux. The suite and clippy run on a hosted runner, x86_64 (gh-52309654537); the counter-checks follow when that is green
- 2026-12-28T13:56Z For later, not in this piece:
  - Which account calls is asked of the account service on the thread that joins networks, up to 2 s each time. It belongs on the caller's own thread, once a call, as the question about administrators is
  - NW26: one check that the service's log has no "not told when another person comes to the screen". Since the service then looks every 10 s, the test's waits of 15 s would no longer show that the notice is missing
- 2026-12-28T14:12Z All 90 unit tests pass and clippy is clean on abb6e833d, x86_64. Each of the 15 repairs was taken out once, and its test went red
  - One of them went red only after its test was made to wait until it is quiet: two lines, committed locally, not read yet
- 2026-12-28T14:12Z Open: a change that root's own tools make to a saved network in the same moment as the service writes to it can be lost. A repair is written and not applied: it rests on a number that NetworkManager is said to compare, and that could not be seen at work here in two tries
- 2026-12-28T14:19Z The image run for the network groups goes: 52313299398, on 5f287db8e (an empty commit on the last change of a unit test). Nothing more is pushed to the branch meanwhile
- 2026-12-28T14:19Z Kit's test of the networks (network.test.mjs), run on the Mac with this branch's files: 26 of 27 pass, 1 is red. On main all 27 pass
  - The red one: Kit's client reads the refusal not_administrator as "other", since it does not have that word yet. The word is in this branch's examples, and so in Kit's copy of them
  - Needed in Kit, before or with the merge: the word in RefusedReason and in REFUSED of kit/packages/system/src/network.ts. Not changed here, it is Kit's code
- 2026-12-28T14:55Z Seen in the TEST image, NetworkManager 1.58.1: yes, a saved network's version number changes on an edit by nmcli between our read and our write (2, then 3)
  - A write with the old number is refused and the edit stays. A write without a number, as the service does until now, loses the edit
- 2026-12-28T14:55Z The repair for that is committed locally, 87af120fc, to be read: the service sends the number it has read. 91 of 91 unit tests, clippy clean, its test goes red without it (gh-52319544190); check-sources 34 passed, 3 need Linux
  - Not pushed: the image run 52313299398 goes on without it, and a full run has to follow it
- 2026-12-28T14:56Z The coordinator has read the last repair: a change that root's own tools made to a saved network is no longer written over. It goes into the twentieth joint landing; that run is its image run.
- 2026-12-28T15:02Z The image run of the network groups is green: 52313299398, on 5f287db8e
  - Two commits have come after it, 87af120fc and 1603e94d9, and are pushed with [skip ci]. No image test has run with them: the full run of the joint branch has them
- 2026-12-28T15:02Z Two questions of the coordinator to 87af120fc
  - Can the service's own second write be refused by its first? No: each write to a network comes after a new look, and there is one for each profile
  - Could it write an address for ever to a network that does not keep it? Yes, since 87af120fc. Now three tries, and then none until somebody has changed the network or the service starts again (1603e94d9)
  - Shown on this code: 92 of 92 unit tests, clippy clean, the test red without the limit and red without the fresh start after a change (gh-52320645222); check-sources 34 passed, 3 need Linux
- 2026-12-28T15:03Z Final for the twentieth joint landing. The last repair ends a circle: a saved network that does not keep the address it is given is given one three times at the most, until somebody changes it.
- 2026-12-28T15:03Z 1603e94d9 is read and final for the twentieth image. Next: the full run of the joint branch
- 2026-12-28T16:43Z blocked: The work is finished and in the twentieth joint branch, whose full run starts now. Closes when that is on main.
- 2026-12-28T18:50Z In tonight's landing. Its full run is in its tests since 18:37Z; it goes to main once the red rows, all of them faults of tests, are green with their repairs on the same image.
- 2026-12-28T18:58Z The test NW26 was red now and then on a right image. A made-up base station of the test never switched its own radio on after a start with Wi-Fi off, and mostly worked by luck.
  - It switches it on by the switch's number now, and says whether it is on (7dd8cc73b). All seven network tests that use made-up radios run with that on tonight's image.
- 2026-12-28T19:13Z done

## Result

On main (c679471ad, run 52346729081): whoever saved a network may forget it and an administrator any, Wi-Fi is on or off as each person left it, and each network sees an address of its own (D462, D465). NW26 shows it on the image.
