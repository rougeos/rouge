---
id: D234
title: Any installed app may open Settings at a page, on a press by the person, and changes nothing itself
status: decided
date: 2026-12-23
decided_by: owner
supersedes: []
superseded_by: []
refined_by: [D255]
refines: [D184, D506]
specs:
  - kit/docs/proposals/settings-links.md
  - kit/docs/proposals/default-apps.md
---

# D234: An app invites the person to a page of Settings

An app may show a button that opens Settings at the page for a setting, such as the default app for PDF files. Every installed app may do it, with no question first, and only on a press by the person. It opens the page and nothing more: the change is the person's own press inside Settings.

**Status:** decided on 2026-12-23 by the owner. The way it is done, a link that Settings declares, was recommended with it and goes ahead (task T646). An app can ask for a page since 2026-12-23; the Settings app that answers is not built yet.

## Context

The owner asked for it while default apps were being designed: "We will need to make sure that settings can be deeplinked by apps that want to invite the user to change a default app." A PDF reader, for example, has a button that leads to the PDF choice.

An app cannot change a default itself (D506). Without an invitation it could only describe where the setting is.

Most apps that are not ours run in a sandbox and reach the system only through the desktop's portals.

## Options considered

**Who may do it:**

1. Every installed app, with no question first, and only on a press by the person.
2. Every installed app, with a question the first time each one does it.
3. Only the apps we ship.

**How it is asked:**

1. An action of Settings, called on the session's bus. Our own apps could use it at once. A sandboxed app could not without a portal of our own.
2. A link with a scheme that Settings declares. A sandboxed app sends it through the portal's standard request to open a link, which every toolkit already knows.
3. A standard that exists. There is none that asks the person. The commands `xdg-settings` and `xdg-mime`, and the library call that some browsers use, write the choice at once with no question. Flatpak leaves both commands out, and a portal for it was proposed and closed. This was read in public sources, not tried.

## The decision

The first of each question and the second of the way: every installed app, on a press, with a link.

- **The link names a page** from a short public list, and for some pages one thing on it. The first is `apps.defaults`, with a kind of file, the browser or mail.
- **It carries no value and no app to choose,** and changes nothing.
- **Settings treats it as untrusted text.** It shows none of it, and does not say who asked, since it cannot know.
- **The app learns whether the link was delivered,** and nothing else: not whether the page exists, which app is the default, or what the person did.
- **The scheme is Settings' alone.** Another app that declares it is not used.

## Why

The owner chose the recommended answer and gave no reason of their own. The recommendation rested on this:

- **It can only navigate.** The person sees the page and decides there, so a question before it would protect nothing.
- **A link works for every app** through a request that exists. An action would have needed a second portal, for the same thing.
- **The press keeps it from being a nuisance.** In the discussion of the portal that was proposed and closed, one reply said that apps get pushy about being the default.

## What it costs, and what is accepted

- **A web page or a message can hold such a link too.** Pressed, it opens a page of Settings, and no more.
- **Holding to the press needs the token** that the compositor gives for one (T511). Until a sandboxed app's request carries it, apps that are not ours do not have this.
- **Sandboxed apps also wait for the portal's request to open a link,** which has not been ruled on. (Ruled on since for web links, on a press: [D255](D255-web-pages-inside-apps.md).)
- **A public list of names to keep.** Once an app uses one, it has to go on working when Settings is laid out anew.

## Still open

- May an app ask whether it is the default, to hide its button? Until the owner says so, it may not.

## Links

- `kit/docs/proposals/settings-links.md` (the contract and its rules), `kit/docs/proposals/default-apps.md`.
- Tasks T646 (the invitation), T572 (default apps), T645 (the page in Settings). Decisions D184, D506.
