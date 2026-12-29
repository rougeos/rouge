---
id: T197
title: What the menu bar's status items need from the base system: network, Bluetooth, location, power mode, input methods, brightness
status: done
owner: os coordinator
area: os
created: 2026-12-18
updated: 2026-12-29T19:09Z
---

## Goal

From the kit coordinator's inventory of the menu bar's status items (kit/design/status-items.md section 7, task T193; nothing decided, the owner has a question open on how the items work).

It lists what each panel would need from the base system, with four findings read from os/elements/rouge/system.bst and freedesktop-sdk's element list and not checked on a running image:
- the image runs systemd-networkd and wpa_supplicant while spec 04 designs on NetworkManager;
- BlueZ and geoclue exist in freedesktop-sdk but are not in our image;
- there is no power-mode service and no input-method daemon in either;
- nothing in freedesktop-sdk sets an external display's brightness.

## Choice

Which network software do we ship? Asked again, with your question answered.

Do we get a lot from NetworkManager? Less than I told you. VPNs were my main reason, and yours will be sandboxed apps that use an interface of ours.

Network software has three parts:

- Joining a Wi-Fi network. A standard program does this, and it is already in our image. I would not write that again: Chrome OS uses the same one.
- Getting an address. Also in the image already.
- Managing: which network to join, saved networks, work and school networks, a phone's hotspot, noticing a hotel's sign-in page. This is NetworkManager, or our own. Google wrote its own for Chrome OS.

So "our own" means the third part, and it is realistic. We need a small service for the passwords anyway, and it would grow. Home networks are the easy half. The hard half is the odd networks that we cannot test here, and NetworkManager has years of experience with those.

NetworkManager costs about 4 MB of download and 1 MB of memory. It works in our tests, on a branch.

I recommend NetworkManager now, hidden behind our own service. The desktop, Settings and the first setup talk only to ours. If we later want to do the managing ourselves, we take NetworkManager out and nothing above it changes.

1. NetworkManager now, hidden behind our own service, so that we can replace it later (Recommended)
2. Write our own now: the network menu comes later, and work networks later still

Lean: 1

## Answer

- 2026-12-27T01:41Z option 1: NetworkManager now, hidden behind our own service, so that we can replace it later (Recommended); Let's do networkmanager to unblock, but let's start another track to do our own. We'll want to support things like cloud syncing, auto hotspot connect, more seamless hotel wifi connect, auto enterprise provisioning, and having full control will pay off down the road. Are we allowed to look at the networkmanagaer code to crack the harder situations?

## Done when

- [x] Each of the four findings confirmed or corrected on a running image, and spec 04 brought in line with what the image runs or the image with the spec
- [x] For each status panel, what the base system must provide, what exists upstream, and what would be an element of ours, with its size
- [x] The choices that are the owner's (which network stack, which of these services ship first) put to the owner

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
- 2026-12-23T15:31Z Read on the lab machine by the coordinator with a read-only script: an ordinary account can join no Wi-Fi network. Every networkd action asks for an administrator, wpa_supplicant answers 'access denied', and there is no NetworkManager.
  - Pairings are confirmed lost at a restart: BlueZ's folder is in memory, and the area's shared folder is empty.
  - The person at the screen may write the radio switch (/dev/rfkill): systemd's own rule gives it to the front session.
- 2026-12-23T15:31Z iwd, the other Wi-Fi daemon, never hands a password back over its bus and needs only a bus rule for 'anyone may join'. It has no VPNs, no sign-in page check and no way to add an enterprise network but a file written by root (read in 3.12).
- 2026-12-23T15:39Z The page is drafted. One short trial in a container (who can read a saved Wi-Fi password) has waited 15 minutes for the shared slot for light jobs; the queue holds four.
- 2026-12-23T15:44Z Tried in a container with Fedora's NetworkManager 1.56.1: with the polkit rule spec 04 plans, an ordinary account read a Wi-Fi password that root had saved. Without the rule it was refused.
  - So the rule must not be built as written; the page proposes a small service of ours that alone holds the right and never returns a password.
- 2026-12-23T15:44Z Sizes: NetworkManager with its two libraries adds 10 MB (freedesktop-sdk's own build), iwd 2 MB, a power-mode service 0.2 MB, geoclue 0.5 MB without its modem parts and 16 MB with them (the last three from Fedora's packages).
- 2026-12-23T15:44Z The design page is written and ready for the coordinator's review: one line per item, the network stacks compared, the order of work with a test for each step, four questions for the owner.
- 2026-12-23T15:46Z asked: Which network software do we ship? Today nobody can join a Wi-Fi network on our image: only an administrator may, and there is nothing to ask them with. A cable works. The network menu, Settings and the first run all wait for this. NetworkManager is what most Linux desktops use. VPNs that belong to one person, work and school networks, and the sign-in pages of hotels come with it. It adds about 10 MB. One thing has to be ours: a small service that saves networks, because NetworkManager would otherwise show a saved Wi-Fi password to anyone who may add a network. iwd is a smaller Wi-Fi service, about 2 MB, beside what we already have. It never shows a password. Home networks would work, but we would write VPNs, work networks and sign-in pages ourselves. I recommend NetworkManager, since you asked for sign-in pages like on macOS. Until you answer I prepare it on a branch and land nothing. (1: NetworkManager, with a small service of ours for the passwords (Recommended); 2: iwd beside what we have: smaller, and VPNs, work networks and sign-in pages come much later)
- 2026-12-24T02:15Z Figures for the question on the network software, from run 51482816710 (x86_64), today's image against the one with NetworkManager.
  - Memory of the programs at rest: 40.0 MB against 41.0. An ordinary start: 3.71 s against 3.73. The image: about 4 MB more to download.
  - The first start of a new disk: 5.0 s against 5.6, one reading each.
- 2026-12-26T09:06Z answered: Do we really get a lot from Network Manager or should we write our own? To be clear, we won't support root/system VPNs anyway, since they'll have to be shipped as a flatpak and work through flatpak-compatible APIs.
- 2026-12-26T09:08Z The owner asks whether NetworkManager gives us much, or whether we should write our own, and says that no VPN will be the system's own: each is a sandboxed app (D412). So the choice is weighed again without VPNs.
  - Left of what spoke for NetworkManager: work and school networks, a phone's hotspot, fixed addresses, noticing a sign-in page, sharing the computer's connection. The build we would take has no part for mobile broadband (its options in freedesktop-sdk).
  - Whichever is chosen, a program that exists joins the Wi-Fi network (wpa_supplicant or iwd), and an address is had by one that is in the image today (systemd-networkd). What we could write is the part that manages.
  - Chrome OS has a manager of its own on top of wpa_supplicant (its Shill page).
  - iwd is less of a choice than it was: SteamOS had it by default and moved new installs to wpa_supplicant in October, for "compatibility with various networks" as Valve writes. Both use NetworkManager above it.
  - A service of ours for the passwords is needed with NetworkManager too.
- 2026-12-26T09:08Z asked: Which network software do we ship? Asked again, with your question answered. Do we get a lot from NetworkManager? Less than I told you. VPNs were my main reason, and yours will be sandboxed apps that use an interface of ours. Network software has three parts: - Joining a Wi-Fi network. A standard program does this, and it is already in our image. I would not write that again: Chrome OS uses the same one. - Getting an address. Also in the image already. - Managing: which network to join, saved networks, work and school networks, a phone's hotspot, noticing a hotel's sign-in page. This is NetworkManager, or our own. Google wrote its own for Chrome OS. So "our own" means the third part, and it is realistic. We need a small service for the passwords anyway, and it would grow. Home networks are the easy half. The hard half is the odd networks that we cannot test here, and NetworkManager has years of experience with those. NetworkManager costs about 4 MB of download and 1 MB of memory. It works in our tests, on a branch. I recommend NetworkManager now, hidden behind our own service. The desktop, Settings and the first setup talk only to ours. If we later want to do the managing ourselves, we take NetworkManager out and nothing above it changes. (1: NetworkManager now, hidden behind our own service, so that we can replace it later (Recommended); 2: Write our own now: the network menu comes later, and work networks later still)
- 2026-12-27T01:41Z answered: option 1 (NetworkManager now, hidden behind our own service, so that we can replace it later (Recommended)); Let's do networkmanager to unblock, but let's start another track to do our own. We'll want to support things like cloud syncing, auto hotspot connect, more seamless hotel wifi connect, auto enterprise provisioning, and having full control will pay off down the road. Are we allowed to look at the networkmanagaer code to crack the harder situations?
- 2026-12-27T01:46Z The answer is recorded as D411: NetworkManager now, hidden behind a service of ours, and a manager of our own on a second track (T1901).
  - May its code be read? Yes: its license limits copying, not reading. Our repository is MIT, so nothing of it may be copied, translated or rebuilt under other names.
  - So one reader writes down which difficult networks exist and what works in them. Whoever writes ours does not read the code.
  - Next: the branch with NetworkManager comes up to main and gets its full run (T897). The service and its interface are designed (T898); the desktop and the apps have sent what they need.
- 2026-12-29T19:09Z checked: Each of the four findings confirmed or corrected on a running image, and spec 04 brought in line with what the image runs or the image with the spec
- 2026-12-29T19:09Z checked: For each status panel, what the base system must provide, what exists upstream, and what would be an element of ours, with its size
- 2026-12-29T19:09Z checked: The choices that are the owner's (which network stack, which of these services ship first) put to the owner
- 2026-12-29T19:09Z Closed: what the menu bar needs is in spec 04, and the owner's choices are recorded (D411, D462, D465, D467).
- 2026-12-29T19:09Z done
