---
id: D473
title: A browser may lead back into an app by the app's own link
status: decided
date: 2026-12-28
decided_by: lead-coordinator
supersedes: []
superseded_by: []
refined_by: [D491]
refines: [D255]
specs:
  - specs/13-app-framework.md
---

# D473: A browser may lead back into an app by the app's own link

An app can have a kind of link of its own, such as `example://`. A browser may open such a link in the installed app that declares it, only right after a press, and the computer asks "Open Example?" the first time for each app. This holds for the browser that comes with the system and for every app that the person has chosen for web links. Every other sandboxed app is refused such links until that is decided separately.

**Status:** decided on 2026-12-28 by the lead coordinator, who has the owner's authority, on the recommendation of the base system's coordinator (task T2055). Nothing of it is built.

## Context

[D255](D255-web-pages-inside-apps.md) says that people sign in with an outside provider in their browser, and that every app may open a web link there right after a press. It left two things: links of other kinds were not covered, and "a way back to the app" was named as something that we build.

On 2026-12-28 a real app from a store was tried on a test computer. Its sign-in could not begin, since no sandboxed app can open a web link yet. Once that works, the next step fails in its place: after the sign-in, the page in the browser opens a link of the app's own to hand over that it worked. Without a way back, a person signs in and the app never hears of it.

## The options

1. **A browser may, after a press, and the person is asked once for each app** (chosen).
2. **Every sandboxed app may, under the same rule.** Links from a chat into a video call would work too. But any app could then start any other with a text of its choosing.
3. **The one default browser alone.** The narrowest. A person who uses two browsers for different things could sign in with only one of them.
4. **Nobody.** Signing in through the browser would then not work for apps that rely on such a link.

## Why

- Signing in is what needs it now, and signing in happens in a browser.
- The press and the question keep a page from starting programs by itself. A web page can hold any link, so the app that is opened gets a text that a stranger may have written.
- The question comes once for each app, so that signing in again is not one press more every time.
- The lead coordinator's words on browsers: "any installed browser the user uses, not hardcoded to one"; and on the others: "Other sandboxed apps stay refused for custom schemes until decided separately."

## What counts as a browser

**Added on 29 December 2026** by the lead coordinator, on the same recommendation. An app counts as a browser when it is the one that comes with the system, or when the person has chosen it for web links, in Settings or when they were asked which app opens a link.

Any app can declare that it opens web links, so the declaration alone is not enough. A choice is the person's own act: no app can make it for itself. It works at once for any browser, and no list of names has to be kept.

What was not taken:

- **A list in the system.** A new browser would have to wait for an update of the system.
- **A mark in our signed source of apps.** Somebody would have to look at each app, and a browser from another source could never have it.
- **A question at the app's first start.** Any app could raise it by declaring that it opens web links, and people tend to say yes.

## What counts as a press, and two apps with one kind of link

**Added on 29 December 2026.** The owner had read the decision and answered: "If user press also means keyboard then sure. Can we enforce inbound URI schemes at the flatpak level? Just like Apple does in the Store. That helps prevent other apps from trying to "steal" the scheme." The lead coordinator decided the points below on that answer.

- **A key counts like a click or a touch:** Enter, Space on a button, a shortcut. A letter that somebody types does not count, since an app could otherwise open a link while a person writes in it.
- **Our own store of apps refuses or marks an app that declares a kind of link which another app has already.**
- **The computer never lets an app take a kind of link silently.** When two installed apps declare the same kind, nothing is handed over before the person has chosen one of them. The choice stays, and an app that comes later does not change it.
- **Later:** web links that lead into an app because the owner of the website says so, in a file on that website.

The computer holds the rule too, and not the store alone, because apps also come from other sources. The link that ends a sign-in can carry a secret, and the wrong app must not get it.

## Costs and consequences accepted

- One question more at the first sign-in of each app.
- A browser that the person has installed and never chosen for web links cannot lead back into an app until they choose it.
- Links between other apps, such as from a chat into a call, do not work yet.
- An app has to be ready for any text in its own link. That is so on every system.

## Not decided here

- Mail addresses, telephone numbers and other common kinds of links.
- Where a person sees and takes back their earlier yes.

## Links

- [D255](D255-web-pages-inside-apps.md): web links from apps, and signing in through the browser
- [D234](D234-an-app-invites-to-a-page-of-settings.md): the same rule of a press, for pages of Settings
- [specs/13-app-framework.md](../specs/13-app-framework.md), section 14
- Tasks T2055 (the base), T625 (the desktop) and T2596 (two apps with one kind of link)
