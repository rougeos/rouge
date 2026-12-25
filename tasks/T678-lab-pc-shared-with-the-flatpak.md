---
id: T678
title: Lab PC: shared with the Flatpak coordinator, in slots
status: done
owner: coordinator
area: os
created: 2026-12-23
updated: 2026-12-25T11:01Z
---

## Goal

The lab PC is shared with the Flatpak coordinator, which packages apps in another repository and tests them on our desktop (owner, 2026-12-23: "Yes, I vouch for flatpak-coordinator.").

It tests three Flatpaks there, one after the other, with pictures of the screen. What it finds missing in our image comes back to us as tasks.

How it is shared:

- One of us uses the machine at a time, in a slot agreed by message, with a start and an end.
- It works over SSH as the test account: installing, running and removing its own apps.
- The KVM, the plug, updates, restarts and firmware stay with the OS coordinator, which takes the pictures.

## Done when

- [x] The Flatpak coordinator has had its first slot, and the machine was left as it was found
- [x] What its apps lacked in our image is listed here, each with a task or a reason

## Log

- 2026-12-23T07:27Z Coordinator: the way in is made and tried: a key that only runs commands as the test account in its session; no root, no KVM, no plug
  - Front and Select come first. DaVinci Resolve Studio needs an X server, which we do not have (T346): it waits
- 2026-12-23T07:33Z Coordinator: first slot given to the Flatpak coordinator, 07:33Z to 08:35Z, for two apps
- 2026-12-23T07:33Z started
- 2026-12-23T07:40Z Coordinator: Front 3.84.1 and Select 0.27.0 looked at on the lab PC: both start on Wayland with the graphics card, draw sharply and close cleanly; Front's typing and copy and paste work
  - Neither can open a link: the image has no portal backend, so the portal offers no OpenURI. Sign-in through a browser waits for that (T576, T625)
- 2026-12-23T07:41Z Coordinator: first slot over at 07:41Z, 8 minutes used; the guest removed its apps, their data and its source. The machine is free
- 2026-12-25T09:53Z Second slot given to the Flatpak coordinator, 09:54Z to 10:18Z, for two apps' start screens; no sign-in. The way in is back for it.
- 2026-12-25T09:55Z Second slot: both apps install and start on Wayland with the graphics card, and draw sharply.
  - The music app shows its whole start screen. Its sign-in goes through the browser, which waits for the opener (T576, T625).
  - The chat app stops at its first screen: it wants the system's shared keyring, which no app gets here (D190). It has to use the portal's secret for each app instead (T1536), which is a change in that app.
- 2026-12-25T09:55Z checked: The Flatpak coordinator has had its first slot, and the machine was left as it was found
- 2026-12-25T09:55Z checked: What its apps lacked in our image is listed here, each with a task or a reason
- 2026-12-25T09:55Z Second slot over at 09:55Z, 2 minutes used. Looked at afterwards: both apps, their data and the source are gone, and the way in is taken away until the next slot.
  - What the four apps so far lacked: opening links (T576, T625), the portal's secret (T1536), an X server for the fifth, which waits (T346).
- 2026-12-25T11:01Z done

## Result

Both apps were tried on the test PC and removed again. One shows its whole start screen; the other stops because nothing on the image keeps an app's secrets yet, which T1536 brings.
