---
id: T897
title: Networks: NetworkManager in the image, with its saved networks in the machine's area
status: done
owner: os-coordinator
area: os
created: 2026-12-23
updated: 2026-12-27T14:12Z
parent: T197
---

## Goal

NetworkManager takes the place of systemd-networkd, and its saved networks are in the machine's encrypted area (D35, D411; T197, step 2).

It unblocks the whole network menu: until the next step, a developer joins with a network of their own.

The lab machine and every dev image are reached over the network, so a start without one must not be possible to publish.

## Done when

- [x] With two virtual radios in a VM: a network is joined, and after a restart it is joined again with nobody signed in
- [x] A cable works as today, from the first start, and SSH on the dev image with it
- [x] The image grows by no more than about 10 MB, and memory at rest is measured before and after
- [x] No bus or permission rule lets an account read a saved password

## Log

- 2026-12-23T15:46Z A correction by the coordinator: D411 in the goal is not a decision yet. The number is kept for the owner's answer to T197, which network software we ship.
  - Until that answer, this is prepared on a work branch and does not land.
- 2026-12-23T16:00Z started
- 2026-12-23T16:00Z Branch base/network-manager, from main, begun while T896 waits for its test disk. Reading first: what rests on systemd-networkd today, and what the lab machine and the dev images need from the first start.
- 2026-12-23T16:15Z Paused, by the coordinator: T899 comes first, since this cannot land before the answer to Q400.
  - What there is so far is committed on base/network-manager and not pushed. Nothing of it has been built or tried.
  - The configuration: NetworkManager in place of systemd-networkd, its saved networks in shared/networkmanager in the machine area, starting also when the area does not open.
  - The checks: NW1 to NW3 (a cable by itself, Wi-Fi over a restart with two virtual radios, no machine area) and G13 (a signed-in person cannot read a saved password).
  - To know before it lands: a router sees another client. networkd names itself by the machine ID, NetworkManager by the card. So the lab machine may get another address at the switch.
- 2026-12-23T17:02Z Still parked, for Q400. Local only: its test in G7's session is G16 (G13 was needed elsewhere), and NW1 to NW3 have their group (machine). Nothing pushed, built or tried.
- 2026-12-24T00:51Z Taken up again, while T899's full run goes. main is merged in, and the change was tried in a VM (aarch64), its files laid over a start of main's image. Not pushed.
  - A cable has its address 0.28 s after the service starts, with its way out and name server, and nothing saved.
  - A Wi-Fi network between two virtual radios is joined, is one file in the machine area, and is joined again by itself after the service, its memory and the radios were gone. A real restart is the run's to show.
  - With the machine area closed the cable works, and a network saved then stays in memory.
  - G16's checks pass. With a rule that lets everyone change the computer's networks they fail, as they should.
  - Added: the clock is set within about 10 s of the network, not 30 (the time client hears of a network from systemd-networkd only). It costs about 0.1 s of processor a minute while there is no network.
  - Added: a network service that hangs holds a sign-in for 30 s, not 10 minutes.
  - Two faults of the tests are repaired: the first look at the network would have waited for ever, and G16 asked in a way that no app does.
  - Size, for aarch64: 22 MB unpacked, of which 11 MB are translations, and about 5 MB packed. Memory at rest is left to the run, before and after.
- 2026-12-24T01:06Z The coordinator agrees to one narrowed run of this branch (the groups boot, machine, graphics and memory), after T899's run has ended and been read. It still does not land before the owner's answer to Q400.
  - The size limit means what an update downloads: about 5 MB, inside it. The translations of NetworkManager's own programs, 11 MB unpacked, are now left out when the image is composed.
  - The clock: with no network the time client would try again for as long as the computer runs, whatever the wait is set to. So its wait is now 5 minutes, and NetworkManager's event for going online starts its try. In a local commit; its trial in the VM waits for a free slot.
  - The run also records memory at rest on main's image and on this one, in the same machine (U3).
- 2026-12-24T01:30Z Pushed once, for the narrowed run the coordinator agreed to: 15f93b009, run 51482816710 (boot, machine, graphics and memory). main at 745cde586 is merged in, so G15 and G16 are in one tree. It does not land before the owner's answer to Q400.
  - The last trial in the VM (aarch64), with what changed since the first:
  - The clock is set 0.5 to 1.3 s after the network's service starts, by NetworkManager's event for going online. A network that comes and goes eight times leaves the time client running, and a clock that is set is left alone.
  - With no network the time client and the name service used about a thousandth of a second of processor in a minute, where a try every 5 seconds took a tenth.
  - When the network's service hangs, signing in goes on after 30 s, with no network. The service is started again by itself: with one start that hung, the cable was there after 30.7 s. When every start hangs, it is tried again every 30 s without end.
  - For this branch only, and to be taken out before a merge: its entry in base.yml, and memory at rest on main's image and on this one, recorded in U3.
- 2026-12-24T02:14Z The narrowed run 51482816710 at 15f93b009 has ended red: MS1, MS2 and NW2 fail, everything else in the four groups passes, G15 and G16 among it.
  - MS1 and MS2: the tests close the machine area while the system runs, and the network's service now keeps its files there. It must be stopped first. No start or shutdown in the other tests failed to close the area.
  - NW2: before the restart the network is joined. After it, the test's own base station was down, so there was nothing to join. So a real restart is still not shown.
  - Shown on x86_64: a cable works from a new disk's first start and without the machine area (NW1, NW3), the time client tries when the computer goes online, and a saved password stays closed to the person (G16).
  - Memory at rest, main's image and this one in the same machine (U3): about 1 MB more in use by programs (AnonPages 40.0 and 41.0 MB); what is available differs by less than the readings do. The service itself counts 10.4 MB with its shared parts, networkd 3.9 MB.
  - Size: 11 MB more in /usr, unpacked.
  - The start: ordinary starts take as long as before (3.73 s and 3.71 s). The first start of a new disk took 5.6 s and 5.0 s, one reading each; making the area took 0.3 s of the difference, and signing in now waits for the network's service, 0.2 s.
  - The repairs of the three tests are in local commit 0980b787c, not pushed and not tried.
- 2026-12-24T02:18Z Pushed once more, as agreed with the coordinator: c79519388, run 51490033752, for MS1, MS2 and NW1 (which also records NW2 and NW3) only.
  - MS1 and MS2 now print who holds the machine area before the test stops the two services, and again after: name, unit, open files and mounts of its own. Another holder would be seen.
  - On a person's machine the area is closed only at shutdown, after the services that keep files in it. Each has After=rouge-machine-area.service, which systemd reverses when it stops. The logs of run 51482816710 show that order at each shutdown with the area open. It is written in os/docs/sealing.md.
  - NW2 prints the network service's journal on the radio when it fails.
  - After this run the branch rests until the owner has answered Q400.
- 2026-12-24T02:49Z checked: With two virtual radios in a VM: a network is joined, and after a restart it is joined again with nobody signed in
- 2026-12-24T02:49Z checked: A cable works as today, from the first start, and SSH on the dev image with it
- 2026-12-24T02:49Z checked: The image grows by no more than about 10 MB, and memory at rest is measured before and after
- 2026-12-24T02:49Z checked: No bus or permission rule lets an account read a saved password
- 2026-12-24T02:49Z Run 51490033752 at c79519388 is green, 30.9 minutes: MS1, MS2, NW1, NW2 and NW3 pass.
  - Who holds the machine area with every service running: NetworkManager alone, with no open file and one mount of its own, in both tests. With it and the account service stopped, nobody holds it, each time it was closed.
  - A Wi-Fi network joined once is joined again after a real restart, with nobody signed in (NW2, x86_64). The base station's radio was left alone from the start and stayed up.
  - With the run before (51482816710: the groups boot, graphics and memory, and U3, MS3 and BT1 of machine) each test named for this branch has passed at least once. D1 reaches the dev image over SSH from its first start.
  - The size item: about 4 MB packed, measured on the aarch64 files and not on a download; 11 MB unpacked in the x86_64 image.
  - Before it lands: the owner's answer to Q400; main merged in; U3's memory readings and the branch's entry in base.yml taken out; a full run, which has not been made. A correction to os/docs/sealing.md is in local commit 900059780, not pushed.
- 2026-12-24T02:49Z blocked: The owner's answer to Q400: which network software we ship. The work is ready on base/network-manager and rests until then.
- 2026-12-24T02:49Z The second narrowed run is read by the coordinator: green, the two tests of the machine area among them. It rests until the owner's answer on the network software; then main is merged in and one full run goes, since there has been none on the final head.
- 2026-12-27T01:46Z unblocked
- 2026-12-27T01:46Z Taken up again: the owner has answered Q400 (D411). The branch lands after base/joint-8, which is merged in first. No push before the coordinator's word.
- 2026-12-27T01:59Z Merged base/joint-8 into the branch, both sides kept; not pushed (27f3bb40d).
  - What was for the branch's own runs only is out: its entry in base.yml and U3's memory readings.
  - Main had moved in five places that this touches, now followed: a size limit for the saved networks' folder (1 MiB), the start after the computer's name is checked, S1's list of what listens, the tests that close the machine area by hand, and the word on license texts.
- 2026-12-27T01:59Z Local checks pass: the elements' list and graph (no networkd element left), the units, the test groups, the installer's and the locks check's own tests, the harness, and the computer's answers on Linux.
  - G16 also asks wpa_supplicant as the person, and G22 compares the locks of both network services with their processes.
  - Not run on an image yet: the full run waits for the coordinator's word.
- 2026-12-27T02:28Z Only the system changes the networks until the service is there: done on the branch, commit 57c71a34c, signed, not pushed.
  - On the bus: one file of ours in the place of the two that came with NetworkManager and wpa_supplicant. Root alone calls them and hears them.
  - In polkit: one rule that refuses each of NetworkManager's 17 rights to everyone, with no question. Root is not asked.
  - Who used them as a person: only readers, the portal and the apps' service. Both go on as on today's image, and the apps' service is refused in 7 ms.
  - Tried in containers with a real NetworkManager and polkit, and with our image's own polkit and portal; no virtual machine, no build.
  - With our files the person and an administrator are refused at once; with the shipped files G16 fails, as it should.
  - The portal says 'online' while there is a way out, with the bus closed.
  - G16 is written anew for this, and asks the portal from a sandboxed app too. It has not run on an image yet: that comes with the full run.
- 2026-12-27T02:29Z Read by the coordinator: only the system changes the networks until the service is there, by one rule and one bus file.
  - Pushed for its full run when the eighth joint branch is on main and its images are stored.
- 2026-12-27T02:44Z A question from the network service's work, settled: while only the system may ask about networks, the apps service does not hear that data costs money.
  - That is as today: no image knows it now, and without the service nobody can join a Wi-Fi network or a phone's hotspot either.
  - The service tells it in its file, and the apps service reads it there (T898). The service goes into the images for people before any Wi-Fi does.
- 2026-12-27T05:21Z Pushed for the full run, commit dbb78e72d, with main merged in (the eighth joint branch is in it; the ninth is not).
  - One comment corrected: only the system reads and changes the networks until the service is there.
  - The first job's checks pass locally on the merged tree, and the build graph loads.
  - Next: the run's own results of G16 and NW1 to NW3, and anything red.
- 2026-12-27T06:12Z The full run 52061972046 has four red tests, read by the coordinator:
  - SV13: the test does not fill the network's new folder in the machine area. The test's gap.
  - G16: every check about the networks passed; the test compares with a right that the login service gives to whoever sits at the computer. The test's gap.
  - F23 (an app's own secret, two people): not understood yet.
  - M1 (answers under memory pressure): one delay of 518 ms with a limit of 500, 14 to 140 in seven earlier runs. It is run again; the limit stays.
  - It does not land before the last two are understood.
- 2026-12-27T06:19Z Run 52061972046, the four red tests: three are understood, all three the tests' own.
  - SV13: the list of folders to fill comes from the limits themselves now.
  - G16: another right is asked for as the control, one that no other right brings with it. Every check about the networks had passed.
  - F23: the apps test before it takes the default routes away and puts them back as "ip" printed them. A route with a time left is printed in words that "ip" does not take back.
  - So on main the machine had no way out from there on, and the look for Flathub's name failed at once. With NetworkManager the route went back, and the look waited 60 s, four times.
  - The second person's session, which stays for 60 s, was gone by then. The routes are now put back and checked, and F23 installs with Flathub off.
  - M1: runs again on the same commit, the first of three (run 52067344992).
- 2026-12-27T06:30Z M1, the memory group again on the same commit and image: 16 ms in the first of three (run 52067344992), all its tests pass.
  - The second is running (52069162386).
  - F23's cause, tried with the real NetworkManager beside a router: its route is printed with no time left, stays away when it is taken away, and goes back as printed. One with a time left is refused by "ip".
  - The tests' repairs are committed and wait for the repeats, which need the branch where it is.
- 2026-12-27T06:47Z Pushed 5d1956ffe, the repairs of the four tests' own code, with the words for G7's machine (G16) and the accounts tests: run 52070926658.
  - No full run: that is decided when the results are read.
  - M1, the second of three on the same commit and image as the red run: 15 ms (run 52069162386). The third is running (52070857919).
- 2026-12-27T06:54Z Asked by the coordinator: M1's evidence now says what the probe's worst wake was made of. Pushed with no run of its own.
  - In it: how late the wake was, how long its read took, the time stolen from the machine, the time a task waited for a processor, the time the probe itself waited, and the serial shell's nearest answer.
  - No limit and no verdict is changed. One reading takes 3 microseconds.
  - Tried in a container on one processor: alone, beside busy loops and beside a filler; the fields that machine does not have were tried on files.
  - Not tried yet: in the test's own machine. The next image build has it.
- 2026-12-27T07:26Z Run 52070926658 on 5d1956ffe: SV13, G16 and F23 pass, and all accounts parts but one.
  - F14 (the apps service) is red with all its checks held: the new check that the routes are back made them 74, and its verdict compares with 73. The slip is in the test's repair. Corrected in d53a5e474, which is committed and not pushed.
  - On top of the tenth joint branch the number is 79, since that has 78.
  - M1, the third of three on the red run's commit and image: 12 ms (run 52070857919). So 16, 15 and 12 after the 518, which stays open.
- 2026-12-27T07:28Z The run of the repairs is read: 201 pass, 2 recorded, 1 red. The red one is F14, whose 74 checks all held while its verdict still counted 73; the number is corrected.
  - Committed as one change on the eleventh joint branch, with specs 04, 24 and the plan brought up to it.
- 2026-12-27T11:34Z The eleventh joint branch's full run started at 11:34Z on 022977caf (run 52102315716).
- 2026-12-27T14:12Z done

## Result

NetworkManager is in the image, behind our own service, on main since 2026-12-27 (90c7e62ba). A network is joined again after a restart with nobody signed in, and no account can read a saved password.
