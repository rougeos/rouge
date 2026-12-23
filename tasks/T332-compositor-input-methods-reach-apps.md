---
id: T332
title: Compositor: input methods reach apps through the text-input protocol (no IBus portal)
status: queued
owner: unassigned
area: kit
created: 2026-12-21
updated: 2026-12-23T15:17Z
blocked: waiting for the owner's answer
waiting: the owner
---

## Goal

Input methods (for Chinese, Japanese, Korean and other languages typed through a composing step) reach apps through our compositor, not through a portal.

The OS coordinator's ruling on the Flatpak permission ceiling (2026-12-21): the IBus portal stays off the list, because the image has no IBus and input methods should reach apps through the compositor's text-input protocol. Seen in its audit: GTK 4, Qt and Electron apps start fine without that portal.

So the compositor carries the text-input protocol toward apps and an input-method side toward the engine, and the framework's own text fields speak it too. Which engine ships, and how a layout or method is chosen, is a later question for the owner.

Not a first brick: nothing is blocked on it until a language that needs it is supported. It waits behind the session's bar, dock and settings.

## Choice

May every app be offered the standard way for the desktop to put text into its text field?

This is what lets the emoji picker work in other makers' apps, not only in ours. Later, typing in Japanese or Chinese and dictation use the same path. On Linux it is a standard (text-input-v3), which GTK, Qt and recent browsers are built to use.

What an app gets from it: the text you chose to insert, nothing else. It does not learn what you searched for or typed elsewhere.

What the desktop gets from an app: where its text cursor is, and what kind of field it is (a password field, for instance). Some apps also send the words around the cursor; the desktop throws those away as they arrive.

What it cannot do: an app cannot ask for text or open the picker. Password fields never receive anything.

Before it is switched on for every app, we test that ordinary typing (accents, held keys, shortcuts) stays the same in GTK, Qt, Chromium and Firefox. If it does not, I come back to you.

I recommend yes: without it, the picker would only work in our own apps.

1. Yes, every app, once ordinary typing is shown to be unchanged
2. Only our own apps for now
3. Not yet: I will say more in the thread

Lean: 1

## Done when

- [ ] A proposal: the protocols carried (text-input-v3 toward apps, an input-method protocol toward the engine), where the candidate window is drawn (ours, as a shell surface), what the framework's text fields need, the engines that exist with their licences, and what the image must carry; the choices for the owner listed
- [ ] The owner's choices recorded
- [ ] Built in stages, each with checks: a GTK app and one of ours composing text through a test engine

## Log

- 2026-12-22T04:58Z assigned: unassigned
- 2026-12-23T15:17Z asked: May every app be offered the standard way for the desktop to put text into its text field? This is what lets the emoji picker work in other makers' apps, not only in ours. Later, typing in Japanese or Chinese and dictation use the same path. On Linux it is a standard (text-input-v3), which GTK, Qt and recent browsers are built to use. What an app gets from it: the text you chose to insert, nothing else. It does not learn what you searched for or typed elsewhere. What the desktop gets from an app: where its text cursor is, and what kind of field it is (a password field, for instance). Some apps also send the words around the cursor; the desktop throws those away as they arrive. What it cannot do: an app cannot ask for text or open the picker. Password fields never receive anything. Before it is switched on for every app, we test that ordinary typing (accents, held keys, shortcuts) stays the same in GTK, Qt, Chromium and Firefox. If it does not, I come back to you. I recommend yes: without it, the picker would only work in our own apps. (1: Yes, every app, once ordinary typing is shown to be unchanged; 2: Only our own apps for now; 3: Not yet: I will say more in the thread)
