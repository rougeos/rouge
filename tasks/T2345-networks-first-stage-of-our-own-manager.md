---
id: T2345
title: Networks, first stage of our own manager: the cable
status: in-progress
owner: os-coordinator
area: os
created: 2026-12-28
updated: 2026-12-30T06:38Z
parent: T1901
---

## Goal

The first stage of our own network manager (D461): the cable, on every computer. NetworkManager keeps Wi-Fi.

The owner on 2026-12-28, answering T1901: "option 1: Use systemd-networkd for the plumbing, and write the choosing ourselves".

For a person: on a network whose switch opens its port late, the computer is online a few seconds after it opens. Two cables, or a dock, are used in a sensible order.

One word on the computer says who is in charge of what, and there is a way back. A computer that can be reached only through its network goes back by itself when nobody confirms the change.

Whoever builds it has not read NetworkManager's code (D411).

## Done when

- [x] The design stands in specs/ as its own page, with the stages, the tests and what networkd cannot do
- [ ] The tests that the design asks for before this stage pass on an image, on both architectures
  - Still open among them: that the state file says the cables, seen on an image. It waits for the switch that lets both managers run
- [ ] The way back works after a start without a network, shown by a test
- [x] Both outside readers have read what runs with a right over the network, and their points are repaired
- [ ] The test PC has run on it, and came back by itself when the change was not confirmed

## Log

- 2026-12-28T09:49Z started
- 2026-12-28T09:56Z The design stands as a page, specs/42-networks.md, in one commit on base/networks-spec (7d6d67ba8, not pushed), for the coordinator to read.
  - check-sources: 34 passed, 0 failed, 3 not run on a Mac; tools/decisions: every record has its row.
  - Found on the way: the aarch64 image's kernel lacks the option for more than one route table over IPv4, which this stage needs. The x86_64 one has it. It belongs in the next kernel change (T1917).
  - The order of building for the first stage is written for the coordinator. No code yet.
- 2026-12-28T10:03Z The coordinator read the page and the order of building. Next: what apps are told about the network when only the cable is up under networkd; then the test's networks and networkd's files on base/networkd-cable.
- 2026-12-28T10:04Z The page is on main as specs/42-networks.md, and the order of building stage 1 is written.
  - Two short trials come first: what sandboxed apps are told when only the cable is up, and the route tables on aarch64, which need an option of the kernel (T1917).
  - The part in our network service waits for T2344, which changes the same files.
- 2026-12-28T10:24Z On base/networkd-cable (not pushed): networkd's files for a cable, the test's networks, and their checks are written. They run next in a container of the image; the first run waits for the shared lock.
- 2026-12-28T10:44Z At work again after a pause. First results in a container of the image: names, one family of addresses, an address that is taken, and 27 odd answers of an address server work with networkd's files. Three mistakes of the checks themselves are repaired, and they run again.
- 2026-12-28T11:14Z The checks of networkd's files wait for the shared lock: its one slot is held by a virtual machine's test, for up to two hours, and two jobs are before mine. The parts of under three minutes go through the lock for short jobs meanwhile.
  - What the source checks found is repaired: the new element is in the list of our own elements, and the image check knows its two files.
- 2026-12-28T11:26Z Trial 2a is answered: with a cable under networkd alone, a person's apps are told "online", as today. Measured with the portal of the finished image in a container, by our own program and by a program in a sandbox, in eight situations.
  - What decides it: the portal asks GLib, and GLib asks NetworkManager first. Our bus file closes NetworkManager to people, so GLib falls back to the kernel's routes, and any default route counts as online.
  - The control: root's portal, which may ask NetworkManager, says "offline" with the cable under networkd. So the bus must stay closed to people as long as both run.
  - Nothing to repair for stage 1. Seen beside it, and true today already: apps are never told that a connection costs money.
- 2026-12-28T12:03Z The checks found two faults in my own test network, and two things to know.
  - A cable that is put back became the first way out again for IPv4 and not for IPv6. The cause was a router that does not say its card's address: our kernel then never tries it while another way out works. Nearly every real router says it. The kernel option for preferred routers cures the rest; it goes to the coordinator for T1917.
  - networkd does not hear a refusal at its first renewal, because it listens at its own address alone. It has another address at seven eighths of the lent time, not within 10 s as specs/42-networks.md asks.
  - Compared with NetworkManager from outside, on the same 29 odd answers: the settings now follow the network's packet size and name endings, as today, and use one IPv6 address, as today.
- 2026-12-28T12:38Z Pieces 3 and 4 are committed on base/networkd-cable (7 files of settings, their element, the test's networks and three groups of tests), signed and not pushed: the coordinator reads them first.
  - Every part passes in a container of the test image on aarch64: late port, slow and odd servers, a taken address, renewal, kinds of address, a router that changes, name servers, two cables, and networkd killed 20 times beside 10,000 routes of others. The source checks pass.
  - Not run: a virtual machine, an image built with the element, x86_64.
- 2026-12-28T12:40Z The trial's open question is answered: with the cable under systemd-networkd, apps are told 'online' and 'offline' as today.
  - The settings for cables and three groups of tests are written and read; they run on an image next. The image does not start systemd-networkd yet.
  - When a cable has no address yet, it is asked for again every 4 seconds.
- 2026-12-28T12:47Z Pushed to base/networkd-cable: d5914d073, with main merged, the three points in specs/42-networks.md, and one list for the numbers of rules and tables. The run of base has the first virtual machine and x86_64 for the cable's tests; nobody has read it yet.
  - Still open: what networkd tells an address server of the computer's name, against today. The session ends here; the next step is to read that run.
- 2026-12-28T12:48Z The run's number is 52298120124.
- 2026-12-28T13:09Z assigned: t2345-cable
- 2026-12-28T13:10Z Piece 6's four questions are written for the coordinator. The unrun checks (late port, a router that hides its card's address, silence after a kill) and the name a computer says wait for the shared locks.
- 2026-12-28T13:27Z The cable on an image (run 52298120124): one check is false, a page within the limits on a network with both IPv4 and IPv6. The cause is being looked for.
- 2026-12-28T13:34Z Run 52298120124 is red in one check (both families): the pages were asked for about 1.4 s after the plug-in, before the IPv6 address was there; the test's far host closes such a connection at once. The check now waits for that address within the same 15 s. A measurement of the two addresses waits for the shared lock.
- 2026-12-28T14:10Z Measured in a container: IPv4 is there 1.0 to 1.5 s after the plug-in, IPv6 1.7 to 3.0 s. The repaired check passes; the commit is local.
- 2026-12-28T15:00Z A page asked for between the two addresses opens over IPv4 in about 0.2 s, with the far host behind the router. The computer's name is told to an address server as before: a chosen name, and nothing for an unnamed computer. The next run of the image checks this.
- 2026-12-28T15:10Z The next part, our network service's half, is written out on paper for the outside readers. A router that is swapped behind a switch for one with the same address: pages come back by themselves after 9 to 57 s.
- 2026-12-28T15:44Z Piece 6, first half, as a local commit: rouge-cable-write with its own user, bus and polkit rules, the folders it writes, the cable files and 12 tests of what it writes and refuses. check-sources passes. Not built in an image yet; the bench trials are running.
- 2026-12-28T16:16Z Run 52327263611 green; its four jobs read. A switch port that opens after 30 s: joined 20 of 20 times, each on four machines of their own: IPv4 2.5 to 3 s after the port opened, IPv6 3 to 4.5 s.
  - Bench, in a container of the image (aarch64): with the second rule a neighbour and a container are reached directly; without it IPv6 and containers went through the router. networkd reads files owned by the writer's user and answers it the four calls and no fifth. A Reload while another card waits for its address did not slow it.
  - The kernel's list of neighbours, read as the sign-in check would read it, goes on saying the router is complete for 50 to 60 s after it has gone silent.
- 2026-12-28T16:18Z rouge-cable-write takes user number 862, not 861: 861 is taken by another branch that lands first, which this one does not show.
- 2026-12-28T16:44Z A router replaced by one with another range, the cable left in (in a container): neither NetworkManager nor networkd takes a new IPv4 address within 100 s. When networkd reads the card's file again it asks, gets the new address within 12 s, and keeps the old one while nobody answers. An earlier trial with no page after 90 s was not seen again: in three more tries pages were back after 14 to 51 s.
- 2026-12-28T17:00Z Run 52339909571, on the image of run 52335608666 (x86_64): NC1, NC4 to NC9, NC10 and NC11 pass. NC10b is recorded and not judged: IPv6 does not go back to the first cable where the router does not say its card's address. No Done-when box is ticked: the one on tests asks for both architectures, and these ran on x86_64 only.
- 2026-12-28T17:04Z The service's branch begins on the twentieth: its first step is read and approved. The writer of the cable's settings loses a command that nothing needs any more.
- 2026-12-28T17:50Z The service's half, first part, as a local commit: where the cables are networkd's, rouge-network gives each wired card a place, asks for an address again while there is none, and frees the place of a card that is gone. Tried in a container with the service and the writer built from the branch: two cables got their places and rules. Not built in an image; the watch on a router that stopped answering is not written yet.
- 2026-12-28T17:51Z The first part of the service's half is read: which card has which place, and when an address is asked for again. Five points go back, the first: a slow answer must never count as a card that is gone. The watch on the router comes next; it only reads what the computer knows already and sends nothing of its own.
- 2026-12-28T18:16Z Service half: the first range repaired after its reading, and the second written: the watch on the routers (local commits, not pushed).
  - A TCP connection goes on through a new writing of the card's file, IPv4 and IPv6, with the lease kept (container).
  - A silent router was said so after 9 s of traffic, the card asked again once after 87 s, and kept its address.
  - The two empty rounds of the earlier 90 s trial stay unexplained.
- 2026-12-28T19:56Z Service half: review points repaired. First part committed locally (9 files, its tests pass: 112).
  - Second part written, tests pass (114), a last timing trial in a container under way; not committed yet, nothing pushed.
- 2026-12-28T20:12Z Pushed base/networkd-service (run 52376380312) with the image and the cable and network-service tests, not yet judged. C15 has no test code yet. The service's watch has so far run only in containers.
  - Local after it: the state file says the cables (117 tests pass).
- 2026-12-28T20:34Z New test NC12 (router away 3 min beside a second computer, the service's real units, the word coming and going): all 7 checks pass in a container, not yet on an image. Local commits with it and state.cable; not pushed.
- 2026-12-28T20:34Z reworded item 2 of 'Done when'; it was: The tests that the design asks for before this stage pass on an image, on both architectures
- 2026-12-28T21:03Z Run 52376380312 (x86_64) green. Rows read: NC1, NC2, NC4-NC11 (NC10b recorded), NW4-NW7, NW19-NW23, NW25, NW26, G7-G19, G21, G22 pass. C1A-D and NC12 were not in it. No item ticked: aarch64 is not run.
- 2026-12-28T21:37Z Pushed base/networkd-service at 2ec86312dc, run 52390783920 with the lint and NC12, for the twenty-third. Not judged yet; the next session reads it.
- 2026-12-28T22:15Z The decisions check of the last push was red for D472's missing row in the index; repaired in a local commit, not pushed. accounts-root was red only in the one test that is red on every branch.
- 2026-12-28T23:18Z Run 52390783920: the image and both lints pass. NC12 is red in one of 7 checks, a fault of the test: it looked for the cable's place in the first of eight, which the test machine's own card holds there. The place was written within 0.4 s of the service's start; the other six pass. NC1 to NC11 were not in this run.
  - The repair is a local commit, to be run on this run's image; nothing ticked.
- 2026-12-28T23:19Z NC12's one red check was the test's own: it looked for the cable's file in the first place, and on an image the machine's own card has that one.
  - Repaired (dcf65daaa0) and running by hand on the same image: 52407055428.
- 2026-12-28T23:36Z NC12 is green on the image with the repaired test (52407055428, by hand): all seven checks.
- 2026-12-28T23:36Z aarch64: the stage does depend on the processor in one place, the kernel: its general aarch64 kernel still lacks the option for a route table per link (and the one for router preference), which comes with T1917's change.
  - After that, NC1, NC2 and NC4 to NC12 run by hand on a Mac on an aarch64 image would show it (specs/42-networks.md, section 6). Nothing ticked.
- 2026-12-28T23:37Z checked: The design stands in specs/ as its own page, with the stages, the tests and what networkd cannot do
- 2026-12-28T23:37Z The first item is ticked: the design page is specs/42-networks.md on main, with the stages (5), the tests (6) and what networkd cannot do (7).
- 2026-12-29T00:18Z checked: Both outside readers have read what runs with a right over the network, and their points are repaired
- 2026-12-29T01:58Z The first stage is in the twenty-third joint branch. Its first full run had one red row of this task, NC12, whose repair was already green by hand (52407055428) and is in the second full run (52427324947). The next stage waits for that branch to land.
- 2026-12-29T05:03Z assigned: os-coordinator
- 2026-12-29T05:03Z The work is done and in the twenty-third joint branch, whose full run is 52448023589. The coordinator reads it and lands it.
- 2026-12-29T05:19Z On main with the twenty-third joint branch (145881156f), after its full run 52448023589. The points still open above stay open.
- 2026-12-29T06:59Z The cable's stage is on main. The kernel's options that its next checks need, a table of routes for each link, are in a full run now (52464569007, T1917). The test PC gets this version once main's own run is over.
- 2026-12-29T08:39Z The new kernel's image is built, and its tests run now, those of the cable among them (run 52464569007).
- 2026-12-29T09:02Z The kernel that this stage needs is on main (95a99f198c). All tests of the cable pass with it on x86_64 (run 52464569007), those of a router that is away, of a slow switch and of odd answers among them. It stays off in every image.
  - Left: the same tests on the other processor, the way back after a start without a network, and a day on the test computer.
- 2026-12-29T17:46Z Before our own network service may start by default: at a wake systemd's service can lose a wired address (T1547). Either a systemd with the repair that is proposed there, or a rule that keeps the wake signal from it, with a test that sleeps in the middle of the address check.
- 2026-12-29T19:11Z arm64 rows begin on a Mac virtual machine, with the TEST image of base run 52568480452.
- 2026-12-29T19:55Z aarch64, on a Mac virtual machine with the TEST image of run 52568480452: NC1, NC2 and NC4 to NC12 pass, NC10b too, as on x86_64. The item on tests stays open for the state file and the rows that have no test yet.
- 2026-12-29T19:56Z Coordinator: the cable network's rows pass on arm64 too (image 28): NC1, NC2, NC4 to NC12, on a virtual machine on the Mac. No difference from x86_64.
- 2026-12-29T21:37Z Piece 5 begun on base/network-word: the word that says who holds the cable, and the way back.
- 2026-12-29T21:48Z Piece 5 on base/network-word: the command, its two units and timer, unit tests, and rows NC14 and NC15. First image trial running (gh-52620998732).
- 2026-12-29T22:49Z NC14 and NC15 pass on x86_64 (gh-52627779881); each was seen red with its part broken (gh-52625436395). Two faults found and repaired: a reload left NetworkManager holding cards, and systemd's start limit. arm64 rows are running.
- 2026-12-29T23:11Z Piece 5 is on base/network-word: NC14 and NC15 pass on x86_64 (gh-52631869008) and on arm64 (Mac virtual machine). Left: the two outside readings, a built image with lint, the test computer.
- 2026-12-29T23:31Z The word that says who holds the cables: both outside readings are read, and the review points are being repaired. Nothing on a computer changes meanwhile: the word is `present` everywhere.
- 2026-12-29T23:45Z The network word: review points repaired on base/network-word; trials on x86_64 and arm64 running
- 2026-12-30T00:08Z The network word: the first x86_64 trial with faults at each step found one more fault of the way back; repaired, trials run again
- 2026-12-30T01:06Z The network word: the trials with faults at each step pass on x86_64 and arm64; section 5 of spec 42 proposed on the branch, for the coordinator to read
- 2026-12-30T01:07Z The switch between the two network managers and its way back are repaired and accepted, for image 32.
  - An administrator's command gives the cables to the new manager. Unless it is confirmed within ten minutes, or if the new one does not hold a cable, the computer goes back by itself.
  - Tried with restarts, power cuts and killed programs on both processors: 66 checks each, all pass.
  - Every image keeps today's manager as its default.
  - Left: a run on an image that was built with it, then the test PC, sleep during the ten minutes, and USB modems.
- 2026-12-30T02:47Z The first stage is written and reviewed, and waits for image 32, whose run holds its tests on an image. Nobody is at work on it until then.
- 2026-12-30T03:19Z Built and accepted; it waits for image 32, the one after next.
- 2026-12-30T04:58Z assigned: os-coordinator
- 2026-12-30T04:58Z Finished as far as it goes now. Nobody works on it; it waits for the image after the M1 laptop's needs (specs/os-plan.md).
- 2026-12-30T06:38Z The branch is finished and waits for the thirty-third image, behind the work for the first M1 laptop. Nobody works on it meanwhile.
