---
id: T2910
title: Question: may other devices at home find this app and connect to it
status: in-progress
owner: home-devices-question
area: kit
created: 2026-12-31
updated: 2026-12-31T11:29Z
blocked: Waits for the owner's answer in T2909 on what other devices at home may do. The drawing and the held branch are ready to go on from there.
parent: T2334
preview: canvas kit/home-devices-question: Devices on your network
---

## Goal

An app that waits for other devices at home, such as a music app that a phone can play through, is refused until the person allows it. Today nothing asks, so nobody can say yes.

Owner, 2026-12-31, on the M1 laptop with image 34: "Other bug: In Spotifast, trying to use Spotify Soloist doesn't work. It never shows up as a local network device on other devices. We must be blocking something."

This is the desktop's half of T2334: a small question like the one for the microphone, asked once for an app, the first time it waits for other devices. T2909 is the system's half, which lets an allowed app be found. The switch in Settings is a task of the apps area.

## Done when

- [ ] The owner has seen the question in its preview and settled its words
- [ ] The question is drawn for the word reached as for the microphone: asked once, a no unless the person allows it, a press counts only after half a second in sight
- [ ] A desktop that does not know the word, and one that does with an older system, both leave the app refused and nothing hanging, shown in a check
- [ ] Allowed on a real image, an app is reached from a second device; refused, it is not

## Log

- 2026-12-31T09:48Z started
- 2026-12-31T09:48Z preview: canvas kit/home-devices-question: Devices on your network
- 2026-12-31T09:48Z A first sketch of the one question is drawn on kit/home-devices-question (ab15db4a8e), with a canvas entry and pictures, light and dark.
  - The flow does not draw it yet: what is asked, and when, is being settled first.
  - A proposed contract is in desktop/apps/shell-questions/README.md: nothing tells the system today which words a desktop can draw.
- 2026-12-31T09:49Z A first sketch of the question is drawn (kit/home-devices-question, ab15db4a8e). It is held until the owner has said what it should cover (T2909); it is not shown to them before that.
- 2026-12-31T11:29Z blocked: Waits for the owner's answer in T2909 on what other devices at home may do. The drawing and the held branch are ready to go on from there.
