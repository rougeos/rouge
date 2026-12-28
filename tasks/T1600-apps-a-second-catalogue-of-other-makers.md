---
id: T1600
title: Apps: a second catalogue of other makers' apps, with its keys in the image
status: done
owner: t1600-flatport
area: os
created: 2026-12-26
updated: 2026-12-28T19:13Z
---

## Goal

The image can carry the keys of a second catalogue of other makers' apps, beside Flathub, so that a person can install from it with nothing to add by hand.

Relayed by the agent that builds the catalogue, as the owner's wish; the owner has not said so on the board yet.

Its keys stay apart from ours. The folder that our own source trusts (`/usr/share/ostree/trusted.gpg.d`) never holds them, so that a key of the catalogue can never sign one of Rouge's own apps.

It waits for the catalogue to be online at an address that lasts.

## Choice

FlatPort as a second built-in place to get apps: please confirm, and one choice.

The agent that builds FlatPort told us today that you want it built into Rouge, with its two keys in the system. This decides which apps every Rouge computer trusts, so I need it from you and not from an agent.

What it means: today a new computer knows one place for other makers' apps, Flathub. With this it knows two, and nobody has to add anything. The keys are how a computer checks that an app really comes from FlatPort and was not changed on the way.

What I checked today: the address answers, it holds 37 apps, and a computer accepts its list with either key and refuses it with any other. No app in it uses one of our own names.

a) Is FlatPort built in, and on for everyone from the start?
- Recommended: yes. Its keys stay apart from ours, so they can never sign one of Rouge's own apps. A key that is lost or stolen is replaced by a system update.

b) Some apps are in both places: LibreOffice, Obsidian, Bitwarden and Brave, for example. Which one does a person get when they press Install?
- Recommended: FlatPort's, since those are adapted and tried for this system. The app's page says where it comes from and still offers Flathub's.
- What it costs: when Flathub has an urgent fix first, a person has it only once FlatPort has it too.
- An app that is installed already stays with the place it came from.

Already decided by you (D443): apps from FlatPort count as confirmed, so they start without the warning about an unknown publisher.

1. Both as recommended
2. Built in, but Flathub's copy first where both have an app
3. Not built in yet
4. I answer point by point

Lean: 1

## Answer

- 2026-12-28T09:11Z option 1: Both as recommended; New consumer machines will get three repos: rouge, flatport, flathub. In that order of priority in case of conflicts. On managed machines, where we want to provide more guarantees, it might be limited to just rouge, or just rouge and flatport.

## Done when

- [x] The owner has said that this source is in the image, whether it is on for everyone from the start, and who holds its keys
- [x] Its keys have a file of their own in the image, named for that source alone; a test shows that they cannot sign an app of ours, and that ours are not needed for theirs
- [x] It cannot offer an app under our own ids, and it is settled what a person gets when Flathub has the same app
- [x] A key of it can be changed and withdrawn with an OS update, and the check for keys near their end covers it

## Log

- 2026-12-26T14:26Z Sixteen third-party apps were tried on the test PC under the system's permissions, with nothing added.
  - Fourteen start. One needs X11 (T919). One is packed wrongly by its maker.
  - What some of them ask for and do not get, without failing: a place for passwords (now on main, T1536), an icon in the menu bar, notifications through the portal, and the drawing tablet's protocol.
- 2026-12-26T20:18Z To build with it: when the address behind a source's name changes, the person is asked, and updates from that source wait until they answered. Today an installed app follows the name wherever it leads (from Apps' question T1773).
- 2026-12-28T09:04Z asked: FlatPort as a second built-in place to get apps: please confirm, and one choice. The agent that builds FlatPort told us today that you want it built into Rouge, with its two keys in the system. This decides which apps every Rouge computer trusts, so I need it from you and not from an agent. What it means: today a new computer knows one place for other makers' apps, Flathub. With this it knows two, and nobody has to add anything. The keys are how a computer checks that an app really comes from FlatPort and was not changed on the way. What I checked today: the address answers, it holds 37 apps, and a computer accepts its list with either key and refuses it with any other. No app in it uses one of our own names. a) Is FlatPort built in, and on for everyone from the start? - Recommended: yes. Its keys stay apart from ours, so they can never sign one of Rouge's own apps. A key that is lost or stolen is replaced by a system update. b) Some apps are in both places: LibreOffice, Obsidian, Bitwarden and Brave, for example. Which one does a person get when they press Install? - Recommended: FlatPort's, since those are adapted and tried for this system. The app's page says where it comes from and still offers Flathub's. - What it costs: when Flathub has an urgent fix first, a person has it only once FlatPort has it too. - An app that is installed already stays with the place it came from. Already decided by you (D443): apps from FlatPort count as confirmed, so they start without the warning about an unknown publisher. (1: Both as recommended; 2: Built in, but Flathub's copy first where both have an app; 3: Not built in yet; 4: I answer point by point)
- 2026-12-28T09:05Z The catalogue is online and was checked from a clean folder: its index is accepted with either of its two keys, refused with a stranger's, and holds nothing under our own names.
  - The owner is asked to confirm it, and which copy comes first when Flathub has the same app.
  - A third key, kept offline, is being considered for it. The keys go into the image only once that is settled, so that they go in once.
- 2026-12-28T09:05Z priority: high
- 2026-12-28T09:11Z answered: option 1 (Both as recommended); New consumer machines will get three repos: rouge, flatport, flathub. In that order of priority in case of conflicts. On managed machines, where we want to provide more guarantees, it might be limited to just rouge, or just rouge and flatport.
- 2026-12-28T09:14Z Apps checked how the current service orders an inventory. sources::of_image reads our own sources first, then sorts the others by filename. That would put flathub before flatport. List preserves that order. Please make the consumer order explicit and say whether List supplies the effective order to Software (T851).
  - The app keeps installed origins. Its search index gives name matches priority, so it cannot choose an install source by taking the first search result.
- 2026-12-28T09:15Z The owner's answer is recorded as D459: Rouge's own source, then FlatPort, then Flathub, on every new computer of a person's own.
  - Today the service gives other makers' sources by name, which would put Flathub before FlatPort. The order gets a place of its own in the image, and List gives the sources in it.
  - Today the key of another maker's source is read once, when an account first gets the source. So a changed key would not reach an account that exists already. The way for FlatPort has to be another one.
  - The work can start with a made-up source and throwaway keys. The real keys go in once it is settled whether a third, offline one belongs to them.
- 2026-12-28T09:16Z priority: cleared
- 2026-12-28T09:17Z started
- 2026-12-28T09:18Z checked: The owner has said that this source is in the image, whether it is on for everyone from the start, and who holds its keys
- 2026-12-28T09:18Z The set of keys is settled: the two that sign the catalogue today, and no third one (the owner, as given by the lead coordinator). Their file was checked against the fingerprints.
  - The piece is being built now, tried with a made-up source and throwaway keys first.
  - The part that counts most is that a system update can replace both keys at once, also in accounts that exist already.
- 2026-12-28T09:29Z The order of the sources is one file in the image, and an account's keys of FlatPort are put right at each sign-in. Written, not yet pushed.
  - Tried with a made-up source and throwaway keys: both keys exchanged at once, also with the source switched off, one of two withdrawn, and all withdrawn.
  - The changed words of the interface are with the coordinator, for Apps and Kit.
  - Next: the service's tests, FlatPort's own keys, and the tests in the image.
- 2026-12-28T09:30Z The changed words of the apps service went to Apps and Kit before main; no field is added or removed.
  - The image will hold FlatPort to its own apps and the parts of them: no shared runtime or extension may come from it. FlatPort's coordinator agreed (09:30Z). Its list has none today.
  - Flathub's key gets the same treatment as a task of its own, T2343.
- 2026-12-28T09:50Z A source can be marked in the image as one that gives apps only: its own apps and what belongs to them, nothing that another source's apps would use. FlatPort is marked so.
  - The service holds to it at every install and update, and Flatpak looks for no runtime there.
  - All tests of the service pass, with throwaway keys.
  - Next: the tests in the image.
- 2026-12-28T09:52Z The rule for FlatPort is built and read: it gives its own apps and what belongs to them, and nothing that another source's apps would use.
  - An install or an update that would break it ends before anything is downloaded.
  - Next: the tests on an image, then both outside reviews.
- 2026-12-28T10:13Z The build now stops at a fault in the order file (14 broken files tried). A new image test, F30, with a made-up source in FlatPort's place: 13 of 13 checks on a local machine, among them both keys replaced while the person is signed out and while the source is off. Every test that keeps Flathub's server out keeps FlatPort's out too. The whole Flatpak part is running locally before the push.
- 2026-12-28T10:25Z Pushed base/flatport dba44d54d with [accounts] [lint] [integrity:DL1]. Before it, the whole Flatpak part on a local machine: F30 13 of 13, and every other test green but three that are this machine's: F14 (78 of 83 checks) fails the same five network checks as in every local run, since the machine has no default route, and two time limits were passed while the Mac was at a load of 15.
- 2026-12-28T10:47Z F14 now says itself which of its checks need a default route: on a machine without one they are not judged, and F14 stays red there, so that a runner without a route cannot pass unseen. Being tried in the local machine; it is pushed only after run 52275506802 has ended.
- 2026-12-28T11:00Z Run 52275506802 ended red in the image build, so no image test ran. One of the service's own tests called find, which the build does not have; the other 145 passed there, and the element with FlatPort's file and the order was built.
  - Repaired on the branch, not pushed: all 146 pass on a local machine with only the build's tools. A second push is asked of the coordinator.
- 2026-12-28T11:19Z Second push, 02d234b56, run 52283862030 with the same job words. In it: the repaired unit test, and F14 says which four of its checks need a default route. The whole Flatpak part ran again locally: F14 79 hold, 4 not judged, none failed; F30 passes.
- 2026-12-28T11:43Z Both outside readers have the code of the second source of apps; its image run is still going.
- 2026-12-28T11:56Z Both outside readings of the second source of apps are judged: the design stands, one round of repairs.
  - What a source that gives only apps may bring is held to in one more case.
  - A list of sources that cannot be read, or a source whose keys were all withdrawn, ends as no source.
  - The run on the image goes on undisturbed and is read first.
- 2026-12-28T12:02Z Both outside readings are in and the coordinator has ordered one round of repairs. Begun, locally: nothing is pushed while the run goes on.
- 2026-12-28T12:19Z Proposal, not built in this round: keep Flathub as FlatPort is kept, with its keys as a file of the image.
  - What it gives: a system update replaces or withdraws Flathub's keys in accounts that exist already; the sign-in has one way for all sources instead of two, and its one step that waits for the network goes.
  - What a person would lose: what they set for Flathub themselves. Its entry is written whole when it differs from the image's: another address (a mirror) and another title at the next sign-in; a filter, a subset, a priority and a default branch when the image changes the entry or the keys.
  - What stays: that they switched it off, and what is installed.
  - A middle way: carry the filter, the subset and the priority over, as the switch is today, and give up only the address and the title. This is what I would build.
- 2026-12-28T12:24Z Run 52283862030 on 02d234b56 is green, every job.
  - F30: 13 of 13 checks. F14: 83 of 83, all judged. DL1 to DL5 pass. The lint reads FlatPort's key: it has no end.
  - The time limits of the same part, read on the runner: an account's creation 3.7 s (limit 7), a sign-in 1.8 s at most (limit 5), a start 15.6 s (limit 30).
  - The repairs of the two readings are written; their unit tests pass (151). They are tried whole on this Mac before anything is pushed.
- 2026-12-28T12:32Z The full run at 02d234b56 is green on every job. The eight repairs from both readings are written and accepted: a fault in the image's order of sources means that no source of others' is used, and a source that gives apps only never gives an app the runtime it runs on. One more run on an image, then it goes into the eighteenth.
- 2026-12-28T12:48Z The repairs are accepted. One small addition is committed locally: the sign-in script holds a source's name to 255 characters, as the service does, with a test. Left before the push: the whole tests on it, the mutations 6 to 16, the test with only the build's tools, F30 on a local machine.
- 2026-12-28T12:48Z The whole tests pass on the last local commit: 152 passed, 0 failed. Left before the push: the mutations 6 to 16, the test with only the build's tools, F30 on a local machine.
- 2026-12-28T12:50Z FlatPort's own file now writes its name as Flatport. Keys, address and the source's name are as before. To look at before the push: whether our file shows the name the same way.
- 2026-12-28T13:09Z assigned: t1600-flatport
- 2026-12-28T13:44Z Mutations 6 to 16 all fail their test; bare and release passed; the title is written Flatport; joint-17 merged in locally. The last local runs wait in the lock's queue behind many other jobs (load over 70).
- 2026-12-28T14:12Z On the merged tree: 152 and 3 unit tests pass, F30 13 of 13 on a local machine, the interface test of Kit 26 of 26, check-sources clean. Two time-limit rows of the same local run failed with the Mac heavily loaded; the image run judges them. Not pushed: waits for the coordinator to read the title change and the merge.
- 2026-12-28T14:14Z Pushed base/flatport 5258fa579; its image run is 52312830879.
- 2026-12-28T15:20Z FlatPort's full run is green in every row (52312830879). It lands with tonight's last image.
- 2026-12-28T17:00Z Finished, and waits for the twentieth joint branch: its whole run is going (52339767119).
- 2026-12-28T18:40Z Nobody waits here but for the landing: the second source of apps is in the joint branch whose full run ends at about 19:20Z. It goes to main with it tonight.
- 2026-12-28T19:13Z checked: Its keys have a file of their own in the image, named for that source alone; a test shows that they cannot sign an app of ours, and that ours are not needed for theirs
- 2026-12-28T19:13Z checked: It cannot offer an app under our own ids, and it is settled what a person gets when Flathub has the same app
- 2026-12-28T19:13Z checked: A key of it can be changed and withdrawn with an OS update, and the check for keys near their end covers it
- 2026-12-28T19:13Z done

## Result

On main (c679471ad, run 52346729081): Flatport is in every account of the test and development images, preferred before Flathub (D459). F30 shows that a system update replaces its keys in accounts that exist.
