---
id: T2344
title: Networks: only an administrator forgets one, the Wi-Fi switch is each account's, and each network sees another address
status: in-progress
owner: t-network-service
area: os
created: 2026-12-28
updated: 2026-12-28T12:50Z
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
