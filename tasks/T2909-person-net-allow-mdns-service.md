---
id: T2909
title: Person-net: allow mDNS service announcements for apps permitted to accept LAN connections (Spotifast Soloist)
status: in-progress
owner: os-coordinator
area: os
created: 2026-12-31
updated: 2027-01-02T11:14Z
parent: T2334
priority: high
---

## Goal

Spotify Soloist (Spotify Connect / Zeroconf) in Spotifast never appears as a local network device on other devices on the LAN.

Owner, 2026-12-31 (M1 Air on Image 34):

Other bug: In Spotifast, trying to use Spotify Soloist doesn't work. It never shows up as a local network device on other devices. We must be blocking something.

Root cause in os/person-net/README.md (D454 / T2333 / T2334):
1. rouge-apps-relay currently only relays outbound mDNS queries ('An app cannot announce anything'), so Spotifast cannot advertise _spotify-connect._tcp.local (with its Zeroconf port and TXT records) onto the LAN.
2. Incoming TCP connections to Spotifast's Zeroconf HTTP listener require the 'reached' permission (D454, off by default).

Design and build clean mDNS service advertisement support for apps that have the 'reached' (accept incoming LAN connections) permission — keeping announcements blocked by default for apps without 'reached', validating that announced ports actually belong to the permitted app, and verifying Spotify Soloist / Zeroconf discovery end-to-end from another LAN device (plus ensuring the user gets prompted / can grant 'reached' cleanly for Spotifast).

## Choice

Which of these two things should an app have to ask you for?

Where this comes from: you wanted to use Spotifast on your laptop as a speaker for Spotify on another device, and it never showed up there. The system blocks that today, and nothing on the screen lets you allow it.

An app can deal with the other devices on the same Wi-Fi or cable (a phone, a TV, a printer) in two ways:

- They come to the app: another device finds it and connects to it. Spotifast as a speaker needs this, and so does a game that friends join from their own computers. Today this is blocked for every app.
- The app goes to them: it looks for devices and connects to them. Playing a video on the TV and printing need this. Today every app that uses the internet can do it, and you are never asked. You asked about this yesterday, in the talk about the permissions page.

How a question would work, in every option that has one: it comes the first time the app needs it, once for that app. No, or closing it, is final, and the app does not ask again. Settings has a switch for each app: you can change your answer there at any time, also for an app that has not asked yet.

What you would see with Spotifast: it asks whether other devices may find it and connect to it. After a yes it shows up on your phone, without a restart. If it looks for other speakers too, that is a second question. Few apps would ask you: of 17 common ones that we tried, 3 were ready for other devices to connect right after their start.

What a yes means: it holds for any device on the network, not only your own, and on every network, so also in a hotel or a café. Someone there could then connect to that app, and what they can do is up to the app. Nobody can reach the app from the internet this way. A yes for your home network only would be possible later; you would then be asked at each new Wi-Fi whether it is your home.

When: "they come to the app" is planned for image 37, two after the one that is being tested now. "The app goes to them" is not begun: something has to be built that can stop a single app from reaching your devices. Until then it stays allowed.

This takes the place of the question from yesterday about finding devices on your network. You only need to answer here.

1. Ask for each of the two, separately. An app that only prints never has to let devices in. But an app that does both, such as Spotifast, may ask you twice.
2. Ask once, for both together, as Android does. One question an app at most. But an app that only wants to print then also lets other devices in, and Spotifast has to wait until both parts are built.
3. Ask only when the app goes to other devices. Letting them come to the app is a switch in Settings, without a question. Fewer questions, but when Spotifast does not show up, you have to know that the switch is there.
4. Ask only when other devices come to the app. Fewer questions, the least to build, and TVs and printers go on working as now. But an app can look at what is in your network and you are not told.

Lean: 1

## Answer

- 2027-01-02T11:13Z option 2: Ask once, for both together, as Android does. One question an app at most. But an app that only wants to print then also lets other devices in, and Spotifast has to wait until both parts are built.; I would like to keep the same system we've had for other permissions: Ask on first launch, and if denied ask one more time in a standalone dialog. I think we can have two separate permissions that the app requires, so that the OS can differentiate vs if they only need one, and then the first run dialog asks for both combined ("Can it listen and reach out on the network" or something). Also gives us more flexibility to separate into two in the future if needed.

## Done when

- [ ] Verify how Spotifast Soloist announces _spotify-connect._tcp (raw mDNS UDP 5353 vs Avahi D-Bus) and listens for Zeroconf TCP connections inside rouge-person-net.
- [ ] Design (with outside security review if touching privileged/network boundaries) and implement sanitized mDNS service announcements for 'reached'-permitted apps (pointing only to ports actually owned by the permitted app, zero announcements when 'reached' is off).
- [ ] Verify end-to-end that Spotifast Soloist appears on another LAN device and accepts Spotify Connect playback when 'reached' is granted, and stays invisible when 'reached' is denied.

## Log

- 2026-12-31T09:35Z Coordinator: read in the code, the cause is as written. Two things stand in the way, and both are needed.
  - An app can look for devices at home, but what it announces itself does not leave its own network.
  - Another device may connect to an app only after a yes for that app, and the desktop does not ask that question yet (T2334, with Kit).
  - The way to try first: we read what an allowed app announces, check it, and let the service of the system that answers for this computer at home (Avahi) publish it, for a port that the app really has open. Nothing of the app is sent as it is, and it is taken back when the app ends or the yes goes.
  - A design of one or two pages comes first, then the code.
- 2026-12-31T09:35Z started
- 2026-12-31T09:35Z Design first: how these programs announce, who may be published, and what another device then does.
- 2026-12-31T09:36Z Owner direction (2026-12-31): after researching how mDNS announcements interact with incoming/outgoing LAN permissions and UX, put a cold-read decision question in the owner's inbox (tools/task ask) to settle the needed permissions and UX before building. Owner's words: "And for mdns, let's have a task in my inbox after some research to decide needed permissions/UX."
- 2026-12-31T09:36Z Coordinator: the owner decides how this permission works and what a person sees, before anything is built (passed on by the lead coordinator).
  - The design is being written now, with the ways other systems do it. The question to the owner follows from it.
  - It covers three things together: an app that looks for devices (T2820), one that is found by them, and one that they connect to.
- 2026-12-31T09:41Z Design written: a part for the owner's choice of permission, then how it would be built and who asks. No code; waiting for the coordinator's answer.
- 2026-12-31T09:42Z Design read; a throwaway trial in a local virtual machine begins, to replace what is only from memory. No product code.
- 2026-12-31T09:42Z asked: Which of these two things should an app have to ask you for? Where this comes from: you wanted to use Spotifast on your laptop as a speaker for Spotify on another device, and it never showed up there. The system blocks that today, and nothing on the screen lets you allow it. An app can deal with the other devices on the same Wi-Fi or cable (a phone, a TV, a printer) in two ways: - They come to the app: another device finds it and connects to it. Spotifast as a speaker needs this, and so does a game that friends join from their own computers. Today this is blocked for every app. - The app goes to them: it looks for devices and connects to them. Playing a video on the TV and printing need this. Today every app that uses the internet can do it, and you are never asked. You asked about this yesterday, in the talk about the permissions page. How a question would work, in every option that has one: it comes the first time the app needs it, once for that app. No, or closing it, is final, and the app does not ask again. Settings has a switch for each app: you can change your answer there at any time, also for an app that has not asked yet. What you would see with Spotifast: it asks whether other devices may find it and connect to it. After a yes it shows up on your phone, without a restart. If it looks for other speakers too, that is a second question. Few apps would ask you: of 17 common ones that we tried, 3 were ready for other devices to connect right after their start. What a yes means: it holds for any device on the network, not only your own, and on every network, so also in a hotel or a café. Someone there could then connect to that app, and what they can do is up to the app. Nobody can reach the app from the internet this way. A yes for your home network only would be possible later; you would then be asked at each new Wi-Fi whether it is your home. When: "they come to the app" is planned for image 37, two after the one that is being tested now. "The app goes to them" is not begun: something has to be built that can stop a single app from reaching your devices. Until then it stays allowed. This takes the place of the question from yesterday about finding devices on your network. You only need to answer here. (1: Ask for each of the two, separately. An app that only prints never has to let devices in. But an app that does both, such as Spotifast, may ask you twice.; 2: Ask once, for both together, as Android does. One question an app at most. But an app that only wants to print then also lets other devices in, and Spotifast has to wait until both parts are built.; 3: Ask only when the app goes to other devices. Letting them come to the app is a switch in Settings, without a question. Fewer questions, but when Spotifast does not show up, you have to know that the switch is there.; 4: Ask only when other devices come to the app. Fewer questions, the least to build, and TVs and printers go on working as now. But an app can look at what is in your network and you are not told.)
- 2026-12-31T10:11Z priority: high
- 2026-12-31T10:20Z Throwaway trial in a local virtual machine: an announcement from a sandboxed stand-in, published by the system's name service, is found and reached by a second device after a yes; goodbye, restart and a taken name behave. Suspend not tried. Waits for the owner's choice; no product code.
- 2026-12-31T10:22Z Coordinator: a trial of the way, with no product code: an app in its sandbox announced itself as such apps do; the system published it for the home network; a second device found it and, once allowed, reached it.
  - When the app says goodbye or is ended by the system the device hears it. An app that is killed says nothing, so the system has to take its announcement back when its port closes.
  - A name that another device already has gets a number after it. It came back after a restart of the announcing service and after the network was lost and found.
  - Not tried: sleep, the newer kind of addresses (IPv6), a hostile app, a real music app.
  - It waits for the owner's choice of the question and the permission.
- 2027-01-02T11:13Z answered: option 2 (Ask once, for both together, as Android does. One question an app at most. But an app that only wants to print then also lets other devices in, and Spotifast has to wait until both parts are built.); I would like to keep the same system we've had for other permissions: Ask on first launch, and if denied ask one more time in a standalone dialog. I think we can have two separate permissions that the app requires, so that the OS can differentiate vs if they only need one, and then the first run dialog asks for both combined ("Can it listen and reach out on the network" or something). Also gives us more flexibility to separate into two in the future if needed.
- 2027-01-02T11:14Z The owner has decided (D587): two permissions underneath, one line for both in the first dialog, and after a no one more question by itself when the app needs it. The design is brought up to it now: how a package says which it needs, and how a single app is kept from devices at home while the internet works. The music app is found once both are there.
