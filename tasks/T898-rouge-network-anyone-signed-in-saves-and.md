---
id: T898
title: rouge-network: anyone signed in saves and forgets networks, and nobody reads a password
status: done
owner: os-coordinator
area: os
created: 2026-12-23
updated: 2026-12-31T03:45Z
parent: T197
---

## Goal

A small system service through which any signed-in person saves, changes and forgets a network of the computer, and which never gives a password back (D411; T197, step 3).

NetworkManager has one right for adding a shared network and for reading its password, so no account may hold that right.

The setup user of a new computer uses the same service (T863).

## Choice

Wi-Fi: four small rules. Shall we take all four as recommended?

They are about saved networks and the Wi-Fi switch, which belong to the whole computer and not to one account. The Wi-Fi menu is being built now and none of these holds it up.

a) Who may forget a saved network? It is then gone for everybody. Recommended: anyone who uses the computer, since anyone may also add one. The other way is administrators only: then a child cannot throw out the home network, but nobody else can tidy up.

b) If somebody turns Wi-Fi off, is it still off after a restart? Recommended: yes, also for the next person who signs in. The other way is that each start turns it on again.

c) Does each network see a different address of this computer? Every network card has a fixed number, by which shops and airports can recognize a computer from place to place. Recommended: yes, a made-up number for each network, as phones do. A router that only lets listed devices in then needs the new number once.

d) Who may change networks at all? You said earlier that any signed-in user joins networks. Recommended: a little narrower, only the person whose session is on the screen, administrator or not. Somebody signed in in the background, or connected from another computer, cannot switch the network under the person who sits there.

1. All four as recommended (Recommended)
2. I answer point by point

Lean: 1

## Answer

- 2026-12-28T09:45Z option 2: I answer point by point; A. Only administrators. B. We could remember per account. C. Yes. D. Yes.

## Done when

- [x] A second person joins what the first saved, and neither can read the password by any call
- [x] A sandboxed app is refused, and so is a program of an account that is not signed in
- [x] The setup user can save a network before any account exists
- [x] Both outside harnesses have read the whole, and their findings are weighed

## Log

- 2026-12-23T15:46Z A correction by the coordinator: D411 in the goal is not a decision yet. The number is kept for the owner's answer to T197.
  - This service is needed only if NetworkManager is the answer.
- 2026-12-27T01:47Z started
- 2026-12-27T01:52Z Read: the decisions, spec 04, the service guide, two services as models, the accounts interface, and what the desktop and the apps ask for. The design comes first; nothing is built.
  - Worktree on base/network-service, from base/joint-8, not pushed.
- 2026-12-27T01:57Z Tried in a container with Fedora's NetworkManager 1.56.1, no radio (two minutes, no virtual machine):
  - As shipped, an ordinary account reads its state and hears its messages. A bus rule of ours stops both, and the permission service still works.
  - Our service's own account can save a network, change it and forget it without ever being able to ask for its password: the bus refuses that one call to it as well, and a change keeps the password.
  - A network can be tried in memory and saved to the disk afterwards, without sending the password a second time.
  - Not tried: anything with a radio. How a wrong password shows (WPA2, WPA3) is the first test of the first stage.
- 2026-12-27T02:03Z The design and the interface are written and wait for the coordinator, then for the desktop and the apps. Nothing is built, committed or pushed.
  - A file says how things are; nine calls do the rest; a network is saved once it has been joined.
  - Who may: the person at the screen and the setup, outside a sandbox. Nothing asks for an administrator.
  - NetworkManager is reached by our service alone. The update service, which asks it whether data is counted, has to read our file instead.
  - Four stages, tests NW4 to NW15. The first stage makes the menu work: the state, the list, joining, leaving, on and off.
  - Three questions for the owner, each with a recommendation; none holds up the first stage.
- 2026-12-27T02:03Z Tried again with four of NetworkManager's 17 rights only: saving, changing and forgetting work, and the password stays closed to our own service.
  - Not known until there is a radio: how a wrong password shows, with WPA3 above all; whether leaving a network keeps the computer off it; how fast the old network is back after a failed join.
- 2026-12-27T02:08Z The design and the interface are read and accepted by the coordinator, and are with Kit and Apps.
  - The rules that close NetworkManager to every account land with T897 already, not with stage 1.
  - To hold for good: a password that is kept is used only for the name and the kind of security it was typed for. Another name or kind is a new network, with the password typed again.
  - That only the person at the screen may change networks is narrower than D112. It goes to the owner with the three questions.
- 2026-12-27T02:11Z Apps: the first stage fits. Three requests, all taken: a revision never repeats within one start of the computer; joining a saved network with a new password says when that password could not be kept; the file never runs behind an answer already given.
  - The build of stage 1 starts with the tests on virtual radios: how a wrong password shows comes first.
- 2026-12-27T02:11Z The design is accepted by the coordinator and stage 1 is to be built. First a test bed with virtual radios, which has to answer three questions before the rest is written: how a wrong password shows, what leaving a network does, how fast the old network is back.
  - The rules that close NetworkManager land with T897.
- 2026-12-27T02:18Z Kit has read the design as well: stage 1 is a yes from both teams. Six changes to the interface, taken now, with the examples as a file, before the rest.
  - The test bed and the questions to it are written; the parts that need no radio are being tried in a container.
- 2026-12-27T02:23Z The interface file and the examples are ready to land by themselves: d350d74f6 on base/network-service, not pushed. 68 lines: each call, each end, each kind of state; checked against the interface both ways.
  - Kit's six points and the four from before are in it. One is written wider than agreed: after Leave the file may name another known network that the computer went to by itself.
  - The first piece, the test bed, is committed too and waits to be read. It asks how a wrong password shows (WPA2, WPA3, both, and a saved one that changed), what leaving does, and how fast the old network is back.
  - Tried without a radio: the base stations' settings, the addresses and the reading of messages. With a radio: nothing yet, and it needs T897 in the image.
  - Found: every image of ours carries the virtual radio module, the product's too by the kernel's settings. How it is left out is put to the coordinator.
- 2026-12-27T02:29Z The interface and an example of every line go on main ahead of the service, so that the Wi-Fi menu (T1897) can start.
  - The test bed is read: one virtual radio for the computer, base stations of the test's own.
  - Its first run, NW0, answers what a wrong password, a refused join and leaving look like. The service's reasons are written from it.
- 2026-12-27T02:30Z Merged T897's 27f3bb40d and pushed once, for NW0 alone (b2a00d09f): how a wrong password shows, what leaving does, how fast the old network is back.
  - Meanwhile, without waiting for it: the service's part that no answer changes, in local commits.
- 2026-12-27T02:30Z T897's finished rules (57c71a34c) came a minute after the push, so they are merged on top and pushed at once: the run of b2a00d09f is replaced in its first minutes, and the one that counts has both.
- 2026-12-27T02:34Z The interface, one gap closed after a reading by Apps: Join says `password_saved` too.
  - It matters when the network was saved already, by somebody else a moment before or under a hidden name typed again, and the new password could not be kept.
  - Two examples more (70 in all), and the file passes systemd's own reader now.
- 2026-12-27T02:39Z The interface as it is on main now (75b62577b: Join says whether the new password was kept) is taken over. systemd's own reader accepts the file; a test on the image will run that.
  - The service is written without the part that joins networks: the socket, who may call, the calls and their ends, the open list, the file and its count, the unit with its locks, user 857.
  - 15 tests pass, one of them over all 70 lines of the examples. Not pushed; the radio run is still going.
- 2026-12-27T02:39Z The interface says that the file's folder is there from the computer's start and stays while the service is away, as promised to Kit (T1897). NW8 will check it: the service killed with ABRT, the folder keeps its owner and mode, the file is gone until the service is back.
- 2026-12-27T02:43Z rouge-apps reads from our file whether data costs, and its errand to NetworkManager is gone. Since T897's rules that errand gets no answer, so updates would come over a phone's connection: the two have to land together, or this first.
  - 117 of its tests pass on the build machine, one of them new. Not pushed.
- 2026-12-27T02:58Z The service's skeleton is read and accepted: the socket and who may call, the messages, the file, the locked unit. It waits in the branch for the part that joins networks, which comes after the trial with virtual radios.
- 2026-12-27T03:06Z asked: Wi-Fi: four small rules. Shall we take all four as recommended? They are about saved networks and the Wi-Fi switch, which belong to the whole computer and not to one account. The Wi-Fi menu is being built now and none of these holds it up. a) Who may forget a saved network? It is then gone for everybody. Recommended: anyone who uses the computer, since anyone may also add one. The other way is administrators only: then a child cannot throw out the home network, but nobody else can tidy up. b) If somebody turns Wi-Fi off, is it still off after a restart? Recommended: yes, also for the next person who signs in. The other way is that each start turns it on again. c) Does each network see a different address of this computer? Every network card has a fixed number, by which shops and airports can recognize a computer from place to place. Recommended: yes, a made-up number for each network, as phones do. A router that only lets listed devices in then needs the new number once. d) Who may change networks at all? You said earlier that any signed-in user joins networks. Recommended: a little narrower, only the person whose session is on the screen, administrator or not. Somebody signed in in the background, or connected from another computer, cannot switch the network under the person who sits there. (1: All four as recommended (Recommended); 2: I answer point by point)
- 2026-12-27T04:29Z The first radio run has ended (52044692863). A wrong password is told with certainty, with WPA2, WPA3 and both: the Wi-Fi program has a message of its own for it.
  - Leave holds with the network in range and when its base station goes and comes back. A password that was changed at the router is noticed after 22 to 25 seconds.
  - Three cases broke off by faults of the test, the way back to the old network among them. They are repaired, and only the radio test runs again on the same image (52056953676), with a base station that lets nobody in beside it.
  - The part that joins networks is begun; the skeleton is accepted and pushed.
- 2026-12-27T05:07Z The second radio run (52056953676) has answered what was open.
  - Leave holds against everything tried: the network in range, its base station back again, Wi-Fi off and on, another saved network near by.
  - After a failed join the computer is back on its old network about 4 seconds later.
  - A network that turns the computer away whatever the password ends as one that is not there; the service tells the two apart by its own list.
  - The service now joins, leaves, looks around and says how things are: 30 tests of its own, and a trial against the real NetworkManager with our bus and polkit rules. Pushed for its tests on the image: NW4 to NW10, NW13, NW14, and one that the apps' service reads the file.
- 2026-12-27T05:18Z The image run 52060717996 is being built. Its check of the sources has failed already: the service was not on the list of licence notices. That is mended here and goes with the next push.
  - Found meanwhile and mended, also for the next push:
  - After Leave, the computer stayed off that network even once Wi-Fi was turned off and on, against what the interface says. The service now goes back to it itself.
  - A network that has gone out of range was at risk of being called one that refuses.
  - Main is merged; the 30 tests pass on the merged tree.
- 2026-12-27T05:20Z The first image run (52060717996) built no image: my element for the service's folder and start needed the whole of NetworkManager to build, for two files. Mended, and pushed once with everything collected since (52061939078): the image, then NW4 to NW10, NW13, NW14 and NW16.
- 2026-12-27T05:27Z The part that joins, leaves and looks around is read by the coordinator and accepted; its run on the image (52061939078) is under way.
  - Known now with virtual radios: a wrong password is told for certain (3 s with WPA2, at once with WPA3), and is never mixed up with a network that is out of reach.
  - After a failed join the computer is back on the network it had in about 4 s.
  - Six small points went back, none of them changes the interface. Then the two outside readers, on the head whose tests are green.
- 2026-12-27T05:28Z The coordinator accepted network.rs, manager.rs, the bus file and the polkit rule; six small points go in the commit after the image run's result: a full channel is a new read, tidying does not repeat itself, the room for 300 networks is measured, NW0 by name only, Leave after off and on in the interface, a private note.
- 2026-12-27T05:39Z Four of the six points are written, tested and committed on the Mac, not pushed while run 52061939078 is under way.
  - A message that is dropped leads to a new read; a profile that was asked to be saved or taken away is not asked again for ten minutes, by profile and by what was asked. Three new tests, each seen to fail without its change (33 in all).
  - NW0 runs only by its name. The room for 300 networks is measured on the image (new test NW17).
- 2026-12-27T06:00Z The first image run (52061939078) is read. On the image: NW4, NW10, NW13, NW14 and NW16 pass; the service has its 42 threads; the apps' service with its own locks reads the file and makes no round over a connection that costs.
  - NW5 to NW8 are red through faults of the test: it counted NetworkManager's own files, expected one file name, asked while the screen was changing hands, and had its password in its own text. Repaired.
  - NW9: a network that hides its name was not found. Not explained yet: a look around seems to end only at its limit of 10 s. Run 52066012207, by hand on the same image, shows what is said when a look ends, and measures the room for 300 networks.
- 2026-12-27T06:18Z Run 52066012207 (by hand, same image) is read: NW4, NW5, NW7, NW8, NW13, NW14 and NW16 pass.
  - The hidden network: a fault of the service, repaired. A look around takes 10 s on a computer that is joined (3 s on one that is not), and the service gave it exactly 10.
  - The room, by the area's own count: 300 networks take 256 KiB, with the longest names and passwords 320 KiB, of the folder's 1 MiB. The size and the interface's 300 stay; the 301st is refused as full.
  - The new service is in run 52067884234, with NW4 to NW10, NW13, NW14, NW16 and NW17.
- 2026-12-27T06:55Z Run 52067884234: everything passes but NW6, and that was a second fault of the service: a join went by what had been near when somebody last looked, so a router that had changed from WPA3 to WPA2 was asked for WPA3 and seemed to refuse. Repaired, with a unit test. Next image run under way with all the network tests.
- 2026-12-27T07:29Z Run 52071711988 on 19c773daf is green: NW4 to NW10, NW13, NW14, NW16 and NW17, on an image built from that commit.
  - Ready for both outside readings. Still to do before the merge: T897 lands, main is merged into the branch, and a full run on that head.
- 2026-12-27T07:32Z The repairs are read and accepted; NW4 to NW10, NW13, NW14, NW16 and NW17 pass on the image. Both outside readings are running.
  - Told to Kit and Apps: where there is no folder for the networks' state, the computer has no network service; a look around takes about 3 s, and about 10 s while the computer is on a network.
- 2026-12-27T07:32Z The coordinator accepted 19c773daf, also that a folder with no room for another reason joins and says that it is not saved. Both outside readings of it are under way.
  - Change of plan: the branch takes over base/joint-11 (with T897 as one commit) once it is pushed, not main. T897's files are then taken from there, and the comment on the room in network-area.conf is corrected here.
- 2026-12-27T07:32Z blocked: Waits for the coordinator: the judged findings of both outside readings, and base/joint-11 pushed.
- 2026-12-27T07:43Z Both outside readings are in and judged; the points are being repaired. Then the full run.
- 2026-12-27T07:43Z unblocked
- 2026-12-27T07:43Z started
- 2026-12-27T07:43Z The coordinator's judgement of both outside readings has come. Review points are being repaired, each with a test where one can show it; nothing is pushed before the coordinator has seen the difference.
- 2026-12-27T08:08Z Review points repaired in two commits on the work branch, not pushed. 45 unit tests, ten of them new; each repair taken out again is noticed by a test. The lint and the service check pass.
  - A real NetworkManager in a container takes the changed bus file. Not run on the image yet: that is the full run, after the coordinator has read the difference.
- 2026-12-27T08:08Z blocked: Waits for the coordinator: the difference 19c773daf..head read, and which branch to take over (main or base/joint-11) for the full run.
- 2026-12-27T08:09Z The count of tests, exactly: 45, of which twelve are new and two went with what they tested.
- 2026-12-27T08:10Z started
- 2026-12-27T08:12Z The points of the outside readings are repaired (08ad5e98d, read whole and accepted): an answer says no more than is known, a join that was given up is never saved, and of two passwords for one network the newer stays.
  - It now goes on top of the eleventh joint branch with NetworkManager, for its full run; a short second reading of the difference runs meanwhile.
- 2026-12-27T08:12Z unblocked
- 2026-12-27T08:14Z The joint branch is taken over (a2bbec6a7), with T897's files as they are there. An order that begins too late is answered and touches nothing, with a test; two sentences of the interface.
  - 46 unit tests and the lint job's checks pass on the merged tree. Pushed once, for the full run.
- 2026-12-27T08:15Z Four small points of the last outside reading are being repaired, on this computer only: nothing is pushed before the full run has ended and is read.
- 2026-12-27T08:21Z The four points are repaired and committed on this computer, each with a test that fails without it; 51 unit tests. Waiting for the full run.
- 2026-12-27T09:19Z The full run is not over yet. One check of the play group is red, G22 (a unit's locks are compared with its process); looking at which test or unit it comes from.
- 2026-12-27T09:27Z Full run 52079942497, 59 of 60 jobs ended: two parts red.
  - Updates part I: a fault of the test, repaired on main since.
  - Integrity group play: G22 alone (a unit's locks are compared with its process); the difference is another service's, not the network's. Being repaired with the four small review points that wait; then one more push.
- 2026-12-27T09:41Z The full run on a2bbec6a7 is read: every check of the networks passes.
  - Two were red: one update test, not from here, and G22 (a unit's locks are compared with its process), which is repaired.
  - One fault of this branch found in the log and repaired: the service ended and was started again when it was there before NetworkManager. It waits now, and the image test checks it.
  - Pushed once, with the network's tests and the play group.
- 2026-12-27T09:41Z Full run 52079942497 read: the network's own checks all pass (NW1 to NW17, G16).
  - G22 was another service's: the account service's folder is now out of reach of the idle guard and of the journal of outside programs.
  - A fault of the service's own, found in the log: started before NetworkManager, it ended and was started again up to three times. It now waits; a check holds it.
  - Four commits (dccee1480) read and accepted. Their run is the last before the joint branch.
- 2026-12-27T10:23Z Run 52089600414 on dccee1480 is green: the network's tests and the play group, G22 among them.
  - The service is there before NetworkManager and waits for it in one process.
  - The branch is ready for the next joint branch, whose full run holds the rest.
- 2026-12-27T10:25Z Run 52089600414 is green on dccee1480: NW4, NW8, NW10, G22 and the rest of its groups. Nothing restarts before NetworkManager is there any more.
  - Joined to the eleventh joint branch as one commit, together with NetworkManager itself (T897).
  - The four Wi-Fi rules are still a question to the owner; the service is built so that each can be changed.
- 2026-12-27T10:25Z blocked: In the eleventh joint branch; its full run and the landing are the coordinator's. The owner's answer on the four Wi-Fi rules is in the inbox.
- 2026-12-27T11:34Z The eleventh joint branch's full run started at 11:34Z on 022977caf (run 52102315716).
- 2026-12-27T13:15Z The eleventh joint branch: its full run (52102315716) is good but for two test groups, both the shut-down that hangs (T2027), which main has too.
  - The repeat of those groups never started on GitHub's side, so the account tests run once more by hand on the same image (52114071232). The rehearsal of the publishing is at 12 of 15 jobs, none failed.
- 2026-12-27T14:12Z checked: A second person joins what the first saved, and neither can read the password by any call
- 2026-12-27T14:12Z checked: Both outside harnesses have read the whole, and their findings are weighed
- 2026-12-27T14:12Z On main since 14:00Z with the eleventh joint branch (90c7e62ba), with NetworkManager (T897). The four Wi-Fi rules are still the owner's question.
- 2026-12-27T14:12Z checked: A sandboxed app is refused, and so is a program of an account that is not signed in
- 2026-12-27T15:46Z blocked: On main. The owner's answer on the four Wi-Fi rules; then the setup's test that saves a network before there is an account.
- 2026-12-27T15:58Z unblocked
- 2026-12-27T15:58Z The test of the last open item is given out: on an image without an account, the setup's own screen saves a network, and it is joined after the first restart.
  - The owner's answer on the four Wi-Fi rules is still open; it changes nothing in this test.
- 2026-12-27T15:58Z started
- 2026-12-27T15:58Z Started on the last open item: a test on an image without an account, NW18, on a branch of its own from main.
- 2026-12-27T16:05Z NW18 is written: two starts of a machine of its own, in the group network-calls (9.3 min now; the group setup has 9.0 and gets four more starts with G30).
  - Its first run is started by hand on the image of main's green run 52119376345, without a build.
- 2026-12-27T16:19Z NW18 passes on main's image (run 52134773152): 21 checks in 97 s, two starts.
  - The rule for the setup's user taken out, widened to any sign-in screen, or without its session: the unit test notices each.
  - Next: the image test seen red, with a service that does not see who is at the screen. That commit is not to land.
- 2026-12-27T16:36Z NW18 seen red (run 52136611030): with a service that does not see who is at the screen, the setup's program is refused, lists nothing and keeps nothing.
  - The fault is out again; the last push asks for the image and the whole group network-calls.
- 2026-12-27T17:14Z Run 52138707218 (the image and the group): NW18, NW5, NW6 and NW7 pass, NW4 is red on one check, and the fault is the test's.
  - After Leave the computer was already going back to its saved network by itself. The interface allows that; the check did not.
  - The check now says what the interface says. The group runs again on the same run's image.
- 2026-12-27T17:36Z checked: The setup user can save a network before any account exists
- 2026-12-27T17:36Z NW18 is done, on the branch base/network-setup, with main merged in: run 52143401517 is green, NW4 to NW7 and NW18.
  - On a computer with no account the setup's program joins a network and it is kept. After the first account and a restart it is joined before anybody signs in.
  - It adds 94 to 102 s to the group network-calls. The service is unchanged.
- 2026-12-27T17:42Z NW18 accepted at 6936ea9cf (run 52143401517 green): a network saved during a new computer's setup is there at the next start, before anybody signs in. It lands with the fourteenth joint branch.
- 2026-12-27T20:50Z On main with the fourteenth joint branch: the setup can save a network before there is an account (NW18). Left: the owner's answer on the four rules.
- 2026-12-28T09:04Z priority: high
- 2026-12-28T09:45Z answered: option 2 (I answer point by point); A. Only administrators. B. We could remember per account. C. Yes. D. Yes.
- 2026-12-28T09:48Z done
- 2026-12-28T09:50Z priority: cleared
- 2026-12-31T03:45Z Coordinator: one row of NW8 was red once in image 34's full run and green when repeated: a join that a sleep cuts said 'no address' after 45 s in place of 'interrupted'. The network came back both times, and image 34 changes nothing of the network. A second time makes it a task of its own.

## Result

The service is on main. The owner's four rules are recorded (D462); the three that are not built yet are T2344.
