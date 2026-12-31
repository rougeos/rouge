---
id: T2252
title: Bluetooth: the service between the desktop and BlueZ
status: in-progress
owner: t2252-bluetooth
area: os
created: 2026-12-27
updated: 2026-12-30T02:57Z
blocked: Built and tested with made-up devices; on main. Left is a try with real headphones, a mouse and a keyboard beside a computer.
parent: T193
---

## Goal

A small service of ours stands between the desktop and BlueZ, in the manner of the network service (os/services/network). It holds the one pairing agent and answers a pairing only while the person at the screen has asked for one.

What the desktop needs of it is in Kit's page, kit/docs/proposals/bluetooth.md, sections 2 to 4 (T2224).

The interface file and its examples come first. Kit reads them before anything is built.

## Done when

- [x] The interface file with its file of examples is agreed with Kit
- [x] Tests with the virtual controllers: each call and each end, who is refused, a pairing nobody asked for is refused, a restart of either service
- [x] No name and no address of a device in the journal or in a file that everybody reads
- [x] Both outside readers have read it, and their points are repaired
- [ ] Headphones, a mouse and a keyboard on a real machine

## Log

- 2026-12-28T01:56Z started
- 2026-12-28T01:56Z Step 1 pushed to base/bluetooth-service: the interface file (varlinkctl 257 validate-idl passes), 65 examples, os/docs/bluetooth-service.md. Nothing is built. The two questions for the owner stay open in the text with their leans.
- 2026-12-28T02:01Z The interface and its examples are written (base/bluetooth-service), and both the coordinator and the desktop's side have read them. Eight small points go in, the ones a person would notice:
  - a device whose pairing failed stays in the list, so that the same row can be pressed again;
  - switching Bluetooth off says beforehand when the computer would be left with no keyboard, also with two of them;
  - two devices with one name are told apart by a number;
  - searching again keeps the list as it is.
  - Next: a trial of the four kinds of pairing question with virtual controllers, then the file goes on main by itself and the service is begun.
- 2026-12-28T02:36Z Step 1 with Kit's four points and the coordinator's four is pushed.
  - BS5 passes on two virtual controllers (run 52208772454): over Low Energy every kind of question; over classic only an old code and a 000000 comparison.
  - A classic keyboard's typed number needs a real device. Nothing of the trial changes the interface.
- 2026-12-28T02:39Z The interface, its examples and the page are read and go to main by themselves, so that the desktop's side can begin. The service is being written now.
  - The trial with two virtual devices: every question that a new device can put comes as expected; "no" pairs nothing, and a question left alone ends by itself.
  - Three cases take a real device: a number typed on an ordinary Bluetooth keyboard, the digits typed so far, and a code for an old keyboard.
- 2026-12-28T03:25Z The service is written and on base/bluetooth-service (f2f17a9bd): 15 unit tests and clippy green on a hosted x86_64 runner, source checks 33 passed.
  - The image build with the BS1 tests is run 52216724903. Still to do: the other BS tests and their faults, both outside readers.
- 2026-12-28T04:36Z Read whole by the coordinator at daea0f592: accepted but for one change (the service looks at things by itself only while somebody watches), which comes with the next build.
- 2026-12-28T04:45Z Both outside readings judged and the faults fixed; a regular look only while somebody watches. 22 unit tests green on a hosted x86_64 runner, source checks 33 passed.
  - The next image build is under way, with the BS tests.
- 2026-12-28T05:42Z First BS run (52226771636): BS1, BS5, BS12 pass; the rest failed on test faults and one fault of the service (it kept taking pairing back from root, which also broke BT1 and BT4). Repaired; base/joint-17 merged; the new build is for both architectures.
- 2026-12-28T07:05Z Run 52233609452, x86_64: BT1 to BT4, BS1, BS5, BS8 and BS12 pass. After the first pairing of BS3, BlueZ itself knows no device in any later search, so the rows that need a second pairing are red.
  - Finding out why with two virtual controllers in a VM, without a new image.
- 2026-12-28T07:11Z The second virtual device: the test's own fault. A virtual controller that is powered off and on while it advertises refuses to be connectable again and is not heard again; seen in a VM with BlueZ alone, without the service.
  - The tests now switch advertising off when they are done with it; BS1's group runs again on the same image.
- 2026-12-28T07:31Z Second run of BS1's group on the same image (52245616661): all rows green but three checks, two more faults of the tests (an ending read past; a link left up over BlueZ's kill, reproduced with BlueZ alone). Repaired; third run 52248506368.
- 2026-12-28T08:10Z All 36 checks of the Bluetooth group are green on an image (run 52251166156). Next is the trial with the desktop's own client, then one more run with the changes since the coordinator's reading.
- 2026-12-28T08:28Z BS1's group is green on the x86_64 image (run 52251166156, 36 checks). Kit's client trial, by hand in an aarch64 VM with the service installed into main's image: 0 failed, with and without --pair.
  - base/joint-17 merged and pushed for the x86_64 build with the BT and BS tests.
- 2026-12-28T09:43Z Run 52256778738 green on 2d6f9a5ba (base/joint-17 merged): BT1 to BT4, BS1, BS3 to BS5, BS7 to BS12 pass.
  - Left for the coordinator: landing it (the eighteenth), and the items of the task that need real devices.
- 2026-12-28T09:48Z The service's last changes are read and accepted. Before it goes into the eighteenth: two more checks on an image (a pairing that nobody asked for; off stays off), and three faults shown red.
- 2026-12-28T10:19Z The owner's rule for forgetting a device (2026-12-28, in T2224; D465): the service remembers who paired it. That person may forget it, an administrator any, everybody else with an administrator's password.
  - It comes as a second step on this branch, after the run that is being prepared.
- 2026-12-28T11:11Z Tests and page before the merge: BS2 and BS6 are image rows now and the sleep case is part of BS7.
  - On a local VM, BS2, BS6 and BS12 were each seen red with their fault; the other rows have not been.
  - Waiting on the Mac's build lock (over 15 minutes) to rebuild the unaltered service for a last full run.
- 2026-12-28T11:22Z Pushed 3bcd23a01 with [image] [integrity:BS1]: run 52284418750.
  - The VM is stopped and deleted.
- 2026-12-28T11:54Z Run 52284418750 at 3bcd23a01 is green: BS1-BS4 and BS6-BS12, the sleep case included.
  - Ready for the coordinator to merge. Who may forget a device is being written on top, not pushed yet.
- 2026-12-28T11:56Z The service is read with its image run (eleven rows, all as wanted) and goes into the eighteenth joint branch at 3bcd23a01. Next on top: who paired a device, and who may remove it (D465).
- 2026-12-28T12:21Z Who may forget a device is coded and committed locally (33 unit tests and clippy pass), with image row BS13.
  - Waiting for the coordinator to read the diff before the push.
- 2026-12-28T12:31Z Who paired a device is kept, and only that person or an administrator may forget it (D465). Read and accepted; its image run is under way. The new lines of the interface are with Kit.
- 2026-12-28T12:50Z Pushed fc2d85800 (the element now brings the shared file): run 52298445629.
  - The session restarts; the next steps are in build/t2246/handoff.md.
- 2026-12-28T13:09Z assigned: t2252-bluetooth
- 2026-12-28T13:26Z Run 52298445629 (fc2d85800) read: BS1-BS4 and BS6-BS13 all ran and passed, 56 checks, none NOT OK; BS13 ran for the first time (10 checks). BS5 is not part of this group.
- 2026-12-28T13:27Z BS1 is green on an image (run 52298445629). Next: its rows are read, and the test is seen red once with a deliberate fault.
- 2026-12-28T13:57Z Review points of the change on who may forget a device are repaired and committed locally; waiting for the coordinator's reading before the push.
- 2026-12-28T14:06Z Review points repaired (4b753e8ba): 37 unit tests and clippy green on a hosted x86_64 runner. BlueZ 5.88 loads the paired devices in the same step that registers an adapter. A test line in BS13 (531ae34af) waits for the coordinator's reading; it has not run on an image.
- 2026-12-28T14:06Z Review points repaired (4b753e8ba); unit tests and clippy are green on a hosted runner. It joins the next landing. A run of the Bluetooth tests on an image with the repairs comes first.
- 2026-12-28T14:10Z The repairs' tests were seen red against the old code on a hosted runner: the 4 new ones and the 2 changed ones fail, 31 pass. The fault for BS8 and BS13 compiles on top of the repairs (hosted), not pushed. Image run of the repaired service: 52311436235.
- 2026-12-28T14:42Z Run 52311436235 read: BS7, BS9 and BS13 red by the new test line itself. It restarts bluetoothd while the second virtual controller advertises, and that controller is not heard again. Not the service: BS3 pairs after BS2's restart of bluetoothd in the same run. Corrected line drafted, not run.
- 2026-12-28T14:45Z Corrected BS13 line pushed (1e310f533); image run 52318297503. The fault for BS8 and BS13 is ready on a local copy and runs after it.
- 2026-12-28T15:20Z The corrected test is green on the image (52318297503). It lands with tonight's last image.
- 2026-12-28T15:20Z Run 52318297503 (1e310f533) green: BS1-BS4, BS6-BS13 and PT-machine; it goes into the twentieth. The fault for BS8 and BS13 is on base/bluetooth-fault: run 52324635688.
- 2026-12-28T16:42Z Fault run 52324635688 read: BS8 red on its two checks (sandboxed app, system service), BS13 red on five (a person who may not is shown forget and does forget, the rest follows from that); every other BS row green. Both are red for the faults put in.
- 2026-12-28T17:09Z Shutdown asked: no journal in the run's reports has bluetoothd running at a shutdown. Trial in a systemd container with stand-ins: after a plain stop of bluetoothd a call starts it again; during a power-off the call is refused at once, nothing is started and the shutdown ends. No change to the service.
- 2026-12-28T17:10Z The branch with the fault put in on purpose is deleted, on the lead coordinator's word (28 December); its red rows are logged above. The page's words on which tests were seen red come with the next joint branch.
- 2026-12-28T18:50Z In tonight's landing. Its full run is in its tests since 18:37Z; it goes to main once the red rows, all of them faults of tests, are green with their repairs on the same image.
- 2026-12-28T19:13Z The service is in the development image, on main with the eighteenth joint branch (run 52346729081).
- 2026-12-28T19:13Z The points of the readings are repaired on main (c679471ad, run 52346729081), and the rights to a paired device outlast a new start of the Bluetooth service, shown on the image. Left: headphones, a mouse and a keyboard on a real computer.
- 2026-12-28T20:58Z On the test PC with its real adapter: the Bluetooth menu opens and says on, no paired devices. A pairing waits for a real device near the computer.
- 2026-12-28T22:38Z checked: The interface file with its file of examples is agreed with Kit
- 2026-12-28T22:38Z checked: No name and no address of a device in the journal or in a file that everybody reads
- 2026-12-28T22:38Z checked: Both outside readers have read it, and their points are repaired
- 2026-12-28T22:38Z Checked against the evidence, three items ticked: the interface went to main with Kit's points in it, row BS10 finds no name and no address in the log or the file, and both readings' points are on main.
  - What is left needs a real device beside a computer: headphones, a mouse and a keyboard. Nobody works on it until one is there.
- 2026-12-28T22:38Z checked: Tests with the virtual controllers: each call and each end, who is refused, a pairing nobody asked for is refused, a restart of either service
- 2026-12-29T00:18Z blocked: Built and tested with made-up devices; on main. Left is a try with real headphones, a mouse and a keyboard beside a computer.
- 2026-12-30T02:57Z Image 30: two red Bluetooth rows did not come back in repeats; the test now says more when they fail
