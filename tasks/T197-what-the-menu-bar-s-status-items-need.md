---
id: T197
title: What the menu bar's status items need from the base system: network, Bluetooth, location, power mode, input methods, brightness
status: in-progress
owner: os coordinator
area: os
created: 2026-12-18
updated: 2026-12-23T15:18Z
---

## Goal

From the kit coordinator's inventory of the menu bar's status items (kit/design/status-items.md section 7, task T193; nothing decided, the owner has a question open on how the items work).

It lists what each panel would need from the base system, with four findings read from os/elements/rouge/system.bst and freedesktop-sdk's element list and not checked on a running image:
- the image runs systemd-networkd and wpa_supplicant while spec 04 designs on NetworkManager;
- BlueZ and geoclue exist in freedesktop-sdk but are not in our image;
- there is no power-mode service and no input-method daemon in either;
- nothing in freedesktop-sdk sets an external display's brightness.

## Done when

- [ ] Each of the four findings confirmed or corrected on a running image, and spec 04 brought in line with what the image runs or the image with the spec
- [ ] For each status panel, what the base system must provide, what exists upstream, and what would be an element of ours, with its size
- [ ] The choices that are the owner's (which network stack, which of these services ship first) put to the owner

## Log

- 2026-12-18T12:59Z Added from the kit coordinator's overlays for a system change (T194; the owner's choice of overlay is open): the shell will also need, from the base system, the sound server's volume, mute state and default output device with a notice when they change, and the microphone's mute;
  - the screen's and the keyboard's brightness levels with the right to set them from the session (logind's SetBrightness for the session's seat is the candidate: to check on our image);
  - and the image must ship what delivers the volume, mute, brightness, keyboard-light, microphone-mute and eject keys as key events (kernel and udev key maps: to check on the lab machine and a laptop).
  - The key events' delivery to the shell while a full-screen app has the focus, the caps lock state, and the shell layer above every window with an empty input region are the compositor's, not the base system's
- 2026-12-18T21:02Z For the shell, from T113: the who service's Holder keeps its shape (subject, how, pids) and 'how' gains one value, 'unexamined': a program that could not be examined (over its work budget, or holding something whose place cannot be established) and may hold the thing.
  - The shell shows it as such ('could not check X'), not as a holder for certain
- 2026-12-23T15:10Z started
- 2026-12-23T15:12Z The image has no NetworkManager, on main or on any branch: no element of ours names it, and the file list of an image built today holds none of its files. Wired runs on systemd-networkd, Wi-Fi has only wpa_supplicant.
  - The first finding of 2026-12-18 still stands.
- 2026-12-23T15:12Z BlueZ is in the image and its service is enabled. It comes in through PipeWire's daemon, so it is not in the list of system.bst.
  - The second finding of 2026-12-18 was wrong about Bluetooth. It is right about location: only geoclue's library is there, not its service.
- 2026-12-23T15:18Z Bluetooth pairings are lost at every restart today: BlueZ keeps them in /var, which is in memory, and nothing of ours binds that folder to the machine's encrypted area yet (spec 04 section 3.3 describes the bind, it is not built).
- 2026-12-23T15:18Z No signed-in person can join a Wi-Fi network today: wpa_supplicant's bus policy answers root alone, and nothing else in the image speaks to it (read in its source).
- 2026-12-23T15:18Z NetworkManager asks for the same right to add a shared network and to hand out its saved password (settings.modify.system), and tells the rule nothing about which of the two it is (read in 1.58.1).
  - So the polkit rule spec 04 plans, any signed-in person may add networks, would also let every program of that person read every saved Wi-Fi password. A small service of ours, or a small change to NetworkManager, is needed between the two.
- 2026-12-23T15:18Z BlueZ asks no permission at all: its bus policy lets any program on the system bus pair, forget and switch the radio, sandboxed apps apart (they have no system bus).
- 2026-12-23T15:18Z UPower sets the keyboard's light for whoever asks, with no check of who is in front. That is a second way beside the login service, which rouge-power (T601) counts on as the only one.
- 2026-12-23T15:18Z Any app that has the network can read the list of nearby Wi-Fi networks from the kernel, without a permission, which gives away the place. The permission ceiling does not stop it; a network of the app's own would (read in the kernel's and Flatpak's source, not tried).
