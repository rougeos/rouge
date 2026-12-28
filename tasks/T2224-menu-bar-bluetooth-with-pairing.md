---
id: T2224
title: Menu bar: Bluetooth, with pairing
status: in-progress
owner: t2224-client
area: kit
created: 2026-12-27
updated: 2026-12-28T08:29Z
blocked: waiting for the owner's answer
waiting: the owner
parent: T193
preview: canvas kit/t2224-menu: Desktop/Bluetooth/Devices connected; Desktop/Bluetooth/Nothing connected; Desktop/Bluetooth/Connecting; Desktop/Bluetooth/Couldn't connect; Desktop/Bluetooth/A press that was refused; Desktop/Bluetooth/A long name; Desktop/Bluetooth/No paired devices; Desktop/Bluetooth/Off; Desktop/Bluetooth/Off by a switch; Desktop/Bluetooth/On for the keyboard; Desktop/Bluetooth/Switching off the only keyboard; Desktop/Bluetooth/Disconnecting the only keyboard; Desktop/Bluetooth/Switching off two keyboards; Desktop/Bluetooth/Switching off, another keyboard stays; Desktop/Bluetooth/Status not known, no item; Desktop/Bluetooth/No adapter, nothing
---

## Goal

There is no way to pair headphones, a mouse or a keyboard today, though the image has everything below it (BlueZ, and paired devices that survive a restart).

D210 gives Bluetooth a menu in the bar and a tile in the Control Center. The page is `kit/design/status-items.md`, section 4.4. Pairing shows a number to compare, or one to type, in the desktop's own dialog.

It begins with a study and a design page: the way to the service under it is the part to settle first.

## Choice

Bluetooth's menu is drawn like the network menu you approved, for the bar and for the Control Center. Two small questions come with it.

Open Preview shows it with devices connected, connecting, refused, off, and when you are about to switch off the only keyboard: then it says "Your keyboard will stop working." and asks once more. The icon in the bar shows on or off, and has no sign for "connected".

(1) Where do you add a new device?

- In a small window that opens from "Add Device…" in this menu (my pick). Then Bluetooth is complete before Settings exists.
- Only in Settings, later. Until then no new device can be added on the desktop.

(2) A paired device belongs to the whole computer. May somebody who is not an administrator forget a device that others use too?

- Yes, and it says so first: "Others who use this computer will lose it too." (my pick)
- No, only an administrator may.

1. Ship it, both as you picked
2. Ship it, but only an administrator may forget a device
3. Ship it, but adding a device waits for Settings
4. Not yet, see my note

Lean: 1

## Thread

- 2026-12-28T06:13Z agent, iteration 1: Bluetooth in the bar and the Control Center is drawn, like the network menu.
  - The bar's icon shows on or off, and no sign for "connected".
  - Two questions come with it.
  - 1. Pairing a new device: now, in a small window opened by "Add Device…" in this menu (my pick), or later, only in Settings?
  - 2. May someone who is not an administrator forget a device that others on this computer use too? Yes, and it says so first: "Others who use this computer will lose it too." (my pick). Or: only an administrator may.
  - your turn: the look, yes or what to change, and the two answers

## Done when

- [ ] A person switches Bluetooth on and off, pairs headphones, a mouse and a keyboard, and connects or forgets them, from the menu bar
- [ ] Which program asks the computer for a pairing, and what other programs may do with it, is agreed with the base's coordinator and read by both outside readers
- [ ] A name of a device is in no log
- [ ] The look is right by the owner's word; checks against the test image's virtual controller, then a real headset on a real machine

## Log

- 2026-12-27T23:39Z assigned: t2224-bluetooth
- 2026-12-27T23:39Z started
- 2026-12-27T23:43Z Agreed with the base's coordinator: the service between the desktop and the Bluetooth daemon is the base's to build, as with networks; the desktop's page says what it needs of it.
  - The base first lets the bus file name what the sound server needs (T2246).
  - Two questions for the owner come with the page: where pairing happens, and who may forget a device that others use too.
- 2026-12-27T23:45Z The proposal is written and read once against its sources: kit/docs/proposals/bluetooth.md on kit/t2224-bluetooth. No code and no trial. Waiting for kit-coordinator's reading.
- 2026-12-27T23:57Z The page is on main (e1937fc30): `kit/docs/proposals/bluetooth.md`. The base's coordinator has it for the interface file.
  - The two questions for the owner come with the look of the bar's menus, after the network menu's round (T1897).
- 2026-12-27T23:57Z blocked: Waits for the network menu's round (T1897), whose look the Bluetooth menu takes, and for the base's interface file
- 2026-12-28T02:00Z The base's interface file for Bluetooth is read against this task's page: the menu, the window and every question can be drawn from it. Four points sent back: switching off must say by itself whether the computer is left without a keyboard (with two Bluetooth keyboards no single one is the last); two devices with one name get a number, as disks do; searching again keeps the rows; which devices stay listed when more than 32 are near.
- 2026-12-28T02:56Z The base's interface for the Bluetooth service is on main (T2252): our client with a stand-in can begin.
- 2026-12-28T03:07Z unblocked
- 2026-12-28T03:07Z assigned: t2224-client
- 2026-12-28T03:07Z Our client begins: the state, the calls, adding a device and a stand-in, over the interface on main. Nothing is drawn before the look of the bar's menus is answered (T1897).
- 2026-12-28T03:07Z started
- 2026-12-28T03:08Z t2224-client read the interface, the page and what exists; a plan for the client went to kit-coordinator. No code yet.
- 2026-12-28T03:09Z The client's plan is read and answered: the state, the calls and adding a device come first; the names wait for the disks' landing (T2035).
- 2026-12-28T03:31Z t2224-client, on kit/t2224-client (749a6e18b, not landed):
  - the client (state, devices while read, four calls), adding a device with useAddDevice, a stand-in (in memory and behind a socket), the base's trial test/bluetoothTrial.mjs.
  - On the Mac: tsc, 25 tests of the two new files passed; 11 faults each seen red; the trial passed against the stand-in.
  - Hosted job gh-52217495974 under way. Names and catalogs wait for kit/t2035-disks on main.
- 2026-12-28T03:35Z Hosted gh-52217495974 on 749a6e18b: tsc ok; the package's tests 370 pass, 0 fail, 1 skipped; the Bluetooth tests 25 of 25 in each of five rounds. Reported to kit-coordinator. Not landed. Names (step 5) wait for kit/t2035-disks on main.
- 2026-12-28T04:19Z t2224-client: main merged (disks on it), the names of Bluetooth devices added in the eight languages, disks' call ending moved to serviceEnd.ts; head 4cd9700a2. Hosted gh-52223278296 under way.
- 2026-12-28T04:21Z Hosted gh-52223278296 on 4cd9700a2: tsc ok; the package's tests 402 pass, 0 fail, 1 skipped; intl check clean in the seven catalogs (15 drafts each); the desktop's languages test passed. Reported to kit-coordinator. Not landed.
- 2026-12-28T04:24Z The client is accepted and joined onto the next build's tree (the fiftieth). Left: the trial for a built system as one file, then the menu's half after the owner's answer on the network menu.
- 2026-12-28T04:29Z t2224-client: the base's trial is one file (87,335 bytes, sha256 cf8f2bbc33c6400ddacc61b5d8466e7b3f2cda8e9296d55ea173e76d5136120d). Hosted gh-52224159050: three runs without --pair and three with it against the stand-in, each PASS: 0 failed; no local path in the file. Sent to kit-coordinator. Not run on an image.
- 2026-12-28T04:57Z On main with the fiftieth (fe2995bd9): the client, its stand-in and the shared parts. Left here: the menu, after the owner's answer on the network menu.
- 2026-12-28T06:02Z The owner, in the network menu's thread (2026-12-28T06:01Z), after "Yes that's good. Ship it!": "(Same for bluetooth of course)." So the Bluetooth menu has the same look, with the same switch at its top. Its build begins from the network menu's branch.
  - The two questions (where pairing happens, who may forget a device that others use too) are still the owner's: they come with the menu's preview, and nothing of the two is built before.
- 2026-12-28T06:02Z started
- 2026-12-28T06:03Z t2224-client: the menu's half begins on kit/t2224-menu, after the owner approved the network menu. Plan sent to kit-coordinator.
- 2026-12-28T06:07Z t2224-client: Bluetooth's item, menu and tile are drawn on kit/t2224-menu, with 15 canvas entries in English and German.
  - No checks and no whole run yet: they wait for the owner's word on the look.
- 2026-12-28T06:13Z preview: canvas kit/t2224-menu: Desktop/Bluetooth/Devices connected; Desktop/Bluetooth/Nothing connected; Desktop/Bluetooth/Connecting; Desktop/Bluetooth/Couldn't connect; Desktop/Bluetooth/A press that was refused; Desktop/Bluetooth/A long name; Desktop/Bluetooth/No paired devices; Desktop/Bluetooth/Off; Desktop/Bluetooth/Off by a switch; Desktop/Bluetooth/On for the keyboard; Desktop/Bluetooth/Switching off the only keyboard; Desktop/Bluetooth/Disconnecting the only keyboard; Desktop/Bluetooth/Switching off two keyboards; Desktop/Bluetooth/Switching off, another keyboard stays; Desktop/Bluetooth/Status not known, no item; Desktop/Bluetooth/No adapter, nothing
- 2026-12-28T06:13Z t2224-client: iteration 1 of the menu is posted for the owner (kit/t2224-menu 17c51abd5), with the two questions. Waiting on the thread; no checks before the owner's word on the look.
- 2026-12-28T06:23Z asked: Bluetooth's menu is drawn like the network menu you approved, for the bar and for the Control Center. Two small questions come with it. Open Preview shows it with devices connected, connecting, refused, off, and when you are about to switch off the only keyboard: then it says "Your keyboard will stop working." and asks once more. The icon in the bar shows on or off, and has no sign for "connected". (1) Where do you add a new device? - In a small window that opens from "Add Device…" in this menu (my pick). Then Bluetooth is complete before Settings exists. - Only in Settings, later. Until then no new device can be added on the desktop. (2) A paired device belongs to the whole computer. May somebody who is not an administrator forget a device that others use too? - Yes, and it says so first: "Others who use this computer will lose it too." (my pick) - No, only an administrator may. (1: Ship it, both as you picked; 2: Ship it, but only an administrator may forget a device; 3: Ship it, but adding a device waits for Settings; 4: Not yet, see my note)
- 2026-12-28T08:29Z Our client was tried against the base's real Bluetooth service, in a virtual machine with made-up controllers: 0 failures, also with pairing (the base's coordinator, 2026-12-28).
  - One try of the pairing found no device and passed with fresh controllers; why is not proven.
  - The service comes with the eighteenth image. The menu waits for the owner's answer.
