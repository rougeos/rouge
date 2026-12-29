---
id: T2596
title: Desktop: an app's own links open in the app the person knows, and no other app can take them over
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-29
updated: 2026-12-29T18:47Z
parent: T2055
---

## Goal

An app can have a kind of link of its own, such as `example://`. Signing in through the browser needs it: the page leads back into the app (D473). Nothing of that way back is built yet.

The owner, 2026-12-29, in T2548: "If user press also means keyboard then sure. Can we enforce inbound URI schemes at the flatpak level? Just like Apple does in the Store. That helps prevent other apps from trying to "steal" the scheme."

The lead coordinator's plan has three layers. The store refuses or marks a second app that claims a kind of link another app has. The computer itself asks before a link goes to an app the person did not choose; that is this task, with the base. Links tied to a maker's own website come later.

Why the computer has to hold it too: apps also come from other sources than our store. A link that ends a sign-in can carry a secret, so the wrong app must never get it.

## Done when

- [ ] A browser opens an app's own link only right after a press (mouse, touch or key), and the desktop asks "Open Example?" the first time for each app
- [ ] When two installed apps claim the same kind of link, no link is handed over before the person has chosen one of them; the choice stays, and a later app never takes it over
- [ ] An app that is installed later and claims a kind another app already has changes nothing by itself: the first link after that asks, and names both apps
- [ ] An app that is removed gives its kind back, and an app cannot take a kind of the system's own, web links or mail by this way
- [ ] Settings shows which app opens a kind of link where a choice was made, and can change it
- [ ] Both outside harnesses have read it before it merges, and it is tried on an image with two test apps

## Log

- 2026-12-29T11:22Z Approved by the lead coordinator (2026-12-29): only keys that are no typing count as the press for a link, so Enter, Space on a button and shortcuts, but no typed letter.
  - Today every key counts, for web links too. This is the first step of this task, a small change of the compositor with its check (press_asked.py): a letter while typing gives 'not', and Enter, Space after a Tab and a shortcut give 'pressed'.
- 2026-12-29T11:22Z The halves, agreed with the base's coordinator.
  - The base: the portal's front end lets an app's own link through and judges nothing else; rouge-apps says which installed apps declare a kind of link, and who each is from. It starts after image 26.
  - Ours: whether the caller is a browser, the press, 'Open Example?', the question which app when two declare the same kind, and the kept choice.
  - A condition for the kept choice: no app may write it, also not one that may read and change the person's files.
- 2026-12-29T11:24Z Where a choice is kept, from the base's coordinator: the default apps are in a file that no sandboxed app can reach, read in the list of what an app may ever get.
  - For links that can carry a sign-in the choice goes to rouge-answers, with the install it was made for. An app that was removed and came back from another source is then asked about anew.
- 2026-12-29T18:47Z The first step is on main (6e252fc20d): a link opens after a press that asks for something, and Space on a control is such a press. Left: the guard and the question.
