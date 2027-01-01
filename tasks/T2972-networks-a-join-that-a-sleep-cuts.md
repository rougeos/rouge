---
id: T2972
title: Networks: a join that a sleep cuts sometimes runs on to 'no address' (NW8)
status: done
owner: os-coordinator
area: os
created: 2026-12-31
updated: 2027-01-01T02:30Z
---

## Goal

One row of the network test NW8 was red in two full runs: image 34 (30 December) and the new base system (31 December, run 52994557374). Everything else in both runs of the group passed, and image 34 changed nothing of the network.

The test joins a network that gives no address, and puts the computer to sleep in the middle. The join should end at once with 'interrupted'. In the red runs it ran its whole 45 seconds and ended with 'no address', as if NetworkManager had not heard of the sleep. The network came back afterwards both times.

Just before that step the test restarts NetworkManager. The report does not show NetworkManager's or the login service's journal, so the cause is not known: a fault of the test, of our service, or of NetworkManager after a restart. The last would matter to a person whose laptop sleeps right after it.

## Done when

- [x] NW8 shows both journals from the sleep on when this row is red
- [x] The cause is shown by a run that has it, and not only guessed
- [x] It is repaired where it belongs, and the step passes many times in a row

## Log

- 2026-12-31T16:44Z started
- 2026-12-31T16:52Z NW8 now writes both services' journals when this row is red. A first trial run repeats the step with NetworkManager started anew before each: run 53002749904. NetworkManager 1.58.1 subscribes to the login service's sleep signal only once its proxy is there, a short time after its start
- 2026-12-31T16:55Z Three trials running side by side on the finished image (each repeats the step for 30 minutes): 53002749904 (NetworkManager started anew, machine busy), 53003062980 (left running, busy), 53003250238 (started anew, idle). Cause not known yet
- 2026-12-31T17:12Z The first trials stopped after one round on a fault of the trial's own log reading; repaired and tried on stand-ins. Running anew: 53005334779 (NetworkManager started anew, busy), 53005648629 (left running, busy), 53006088187 (started anew, idle)
- 2026-12-31T17:14Z The first trial (53002749904) ended on a fault of its own loop. The repaired loop repeats the step in three runs: 53005334779, 53005648629, 53006088187. No cause is proven yet.
- 2026-12-31T17:31Z Reproduced: 4 of 24 rounds with NetworkManager restarted each time (53005334779), 4 of 9 with it left running (53005648629).
  - NetworkManager did get the sleep signal in the round read so far. It arrived in the few milliseconds after a new join had begun and before the device showed it, and the join went on through the sleep.
  - Next: check this against every round, then a small repair in our own network service, and the loop again.
- 2026-12-31T17:32Z Both finished trials reproduce it (4 red of 24, 4 of 9). NetworkManager does hear the sleep. Its takedown is a queued state change, and an activation step already scheduled runs first and discards it. Next: a table of every round, then the repair in our service, which already hears the sleep and needs no new right
- 2026-12-31T17:53Z Repair pushed on base/join-sleep: the service ends a join under way as 'interrupted' when the login service says the computer is going to sleep, and takes it back. Service tests 121 passed, the three new ones red without the repair. Runs: 53009346252 (table of every round, old image), 53011976175 (image with the repair, the step repeated)
- 2026-12-31T17:53Z Cause found and repaired on the branch; the coordinator has read the repair and accepts it for image 37.
  - NetworkManager hears of the sleep, but where a join has just begun it goes on with it: a step already planned throws away the order to stop. Eight red rounds fit this.
  - Our network service now ends such a join itself and answers "interrupted". It needs no new right. A saved network that joins by itself still does so after waking.
  - Its three new tests are red without the repair. The proof on an image runs now (53011976175): the same step for 30 minutes.
- 2026-12-31T17:55Z The branch to land is ready, local only: from main, the journals and the repair, no trial commit; source checks and the 121 service tests green on it. Waiting for the two runs
- 2026-12-31T23:37Z The run that should prove the repair did not reach its test: the image build was cut by our time limit, since the branch had to build everything once after the move to the new base. What it built is saved, and the same commit runs again.
- 2027-01-01T01:09Z Proven on an image with the repair: the computer was put to sleep in the middle of joining a network 191 times, with busy processors, and every join ended as interrupted; each time the computer was back on its network about 9 seconds after the sleep.
  - In 64 of the 191 rounds NetworkManager dropped its own step for going to sleep, which is what broke the old version: 8 of 33 rounds under the same load.
  - The repair is in image 37's branch and goes through its next full run.
- 2027-01-01T02:17Z checked: NW8 shows both journals from the sleep on when this row is red
- 2027-01-01T02:17Z checked: The cause is shown by a run that has it, and not only guessed
- 2027-01-01T02:17Z Image 37's second full run carries the repair: the groups with this row, network-life and sleep, are green in it (53067251393).
- 2027-01-01T02:30Z On main with image 37 (02c7e56a1a). Green there in the normal test too.
- 2027-01-01T02:30Z checked: It is repaired where it belongs, and the step passes many times in a row
- 2027-01-01T02:30Z done

## Result

A join to a network that a sleep cuts now ends as interrupted, and the computer is back on its network some 9 seconds after the sleep. NetworkManager sometimes dropped its own step for going to sleep; our network service now waits for the truth and not for that step. 191 rounds under load on an image, 64 of them with the dropped step, none red. Before: 8 of 33.
