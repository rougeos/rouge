---
id: T332
title: Compositor: input methods reach apps through the text-input protocol (no IBus portal)
status: queued
owner: unassigned
area: kit
created: 2026-12-21
updated: 2026-12-23T16:34Z
blocked: waiting for the owner's answer
waiting: the owner
---

## Goal

Input methods (for Chinese, Japanese, Korean and other languages typed through a composing step) reach apps through our compositor, not through a portal.

The OS coordinator's ruling on the Flatpak permission ceiling (2026-12-21): the IBus portal stays off the list, because the image has no IBus and input methods should reach apps through the compositor's text-input protocol. Seen in its audit: GTK 4, Qt and Electron apps start fine without that portal.

So the compositor carries the text-input protocol toward apps and an input-method side toward the engine, and the framework's own text fields speak it too. Which engine ships, and how a layout or method is chosen, is a later question for the owner.

Not a first brick: nothing is blocked on it until a language that needs it is supported. It waits behind the session's bar, dock and settings.

## Choice

May the emoji picker put its emoji straight into other makers' apps?

This question replaces an earlier one, because we have now tried it with real apps.

It works in GTK 3, Qt, Firefox and Chromium. The desktop speaks to an app's text field only while the picker is open, so ordinary typing in these apps did not change.

It does not work well in GTK 4 apps, which GNOME's newer apps are. As soon as the desktop offers it to them, typing an accent gives the bare letter. So they would not be offered it. There the picker copies the emoji, and you paste it.

An app gets the one emoji you chose, nothing else. It can tell that the picker was opened over it, but not what you searched for. Password fields never receive anything.

Typing in Japanese or Chinese needs more than this. It stays a question for later.

I recommend yes. With no, the picker inserts only in our own apps and copies everywhere else.

1. Yes: straight into every app that can take it, and a copy in GTK 4 apps
2. Only into our own apps, and a copy in all others
3. Not yet: I will say more in the thread

Lean: 1

## Done when

- [ ] A proposal: the protocols carried (text-input-v3 toward apps, an input-method protocol toward the engine), where the candidate window is drawn (ours, as a shell surface), what the framework's text fields need, the engines that exist with their licences, and what the image must carry; the choices for the owner listed
- [ ] The owner's choices recorded
- [ ] Built in stages, each with checks: a GTK app and one of ours composing text through a test engine

## Log

- 2026-12-22T04:58Z assigned: unassigned
- 2026-12-23T15:17Z asked: May every app be offered the standard way for the desktop to put text into its text field? This is what lets the emoji picker work in other makers' apps, not only in ours. Later, typing in Japanese or Chinese and dictation use the same path. On Linux it is a standard (text-input-v3), which GTK, Qt and recent browsers are built to use. What an app gets from it: the text you chose to insert, nothing else. It does not learn what you searched for or typed elsewhere. What the desktop gets from an app: where its text cursor is, and what kind of field it is (a password field, for instance). Some apps also send the words around the cursor; the desktop throws those away as they arrive. What it cannot do: an app cannot ask for text or open the picker. Password fields never receive anything. Before it is switched on for every app, we test that ordinary typing (accents, held keys, shortcuts) stays the same in GTK, Qt, Chromium and Firefox. If it does not, I come back to you. I recommend yes: without it, the picker would only work in our own apps. (1: Yes, every app, once ordinary typing is shown to be unchanged; 2: Only our own apps for now; 3: Not yet: I will say more in the thread)
- 2026-12-23T15:56Z Found by T876's trial (run 51373092804), before the answer to the question here: offering the protocol to every app changes ordinary typing in GTK 4 apps. An accent made with a dead key and the Compose key stop working (dead key, then e, gives e). GTK 3, Qt 6, Firefox and Chromium type as before in all ten cases.
  - GTK 4 leaves accents to the desktop as soon as the protocol is offered (read in its source). So the condition in option 1, ordinary typing shown to be unchanged, does not hold yet. Tried now: the desktop makes the accents itself for the field in use.
  - Nothing is offered to any app before both are settled: the owner's answer and this.
- 2026-12-23T16:18Z For whoever builds input methods, from T876's trials (desktop/compositor/docs/proposals/text-insert.md, section 10, on kit/t876-text-insert).
  - An input method needs text input to be used all the time. In Qt 6 that makes letters change places when keys come all at once: 6 of 8 tries with accents among the letters, against 2 of 8 with nothing offered. From 5 ms between keys on, none did.
  - GTK 3, Firefox and Chromium kept the order: 0 of 8.
  - GTK 4 loses dead keys and Compose as soon as text input is offered. It leaves them to the desktop, so an input method for GTK 4 apps has to do them.
- 2026-12-23T16:34Z reworded: May the emoji picker put its emoji straight into other makers' apps? This question replaces an earlier one, because we have now tried it with real apps. It works in GTK 3, Qt, Firefox and Chromium. The desktop speaks to an app's text field only while the picker is open, so ordinary typing in these apps did not change. It does not work well in GTK 4 apps, which GNOME's newer apps are. As soon as the desktop offers it to them, typing an accent gives the bare letter. So they would not be offered it. There the picker copies the emoji, and you paste it. An app gets the one emoji you chose, nothing else. It can tell that the picker was opened over it, but not what you searched for. Password fields never receive anything. Typing in Japanese or Chinese needs more than this. It stays a question for later. I recommend yes. With no, the picker inserts only in our own apps and copies everywhere else. (1: Yes: straight into every app that can take it, and a copy in GTK 4 apps; 2: Only into our own apps, and a copy in all others; 3: Not yet: I will say more in the thread)
- 2026-12-23T16:34Z The question was reworded after T876's trials with real apps: used only while the picker is open, and not offered to GTK 4 apps, whose accents it breaks.
