---
id: T3098
title: Settings: host 1st-party app preferences in Settings -> Apps -> <App> via adapter protocol and deep links
status: done
owner: apps-coordinator
area: apps
created: 2027-01-01
updated: 2027-01-01T20:01Z
---

## Goal

Spec and design how 1st-party app settings live inside the main Settings app (extending specs/18-settings.md's typed-tree adapter protocol and D234 rouge-settings: deep links).

Owner direction (2027-01-01):
- "how settings for 1st party apps would take shape. One thing we could try is having these settings within the main settings app, with the same sort of protocol that we imagined for account adapters. And the ability for apps to directly open the right settings page in the main settings app through a deep link."
- Navigation placement: "Just Apps -> App for now." (inside Settings -> Apps -> <App> alongside Permissions, Storage, Defaults, and Environments, with Cmd+, and Settings search as fast paths).
- Rich/complex app-specific settings UI: "Let's wait for the need to come first." (start with the typed-row protocol from specs/18-settings.md without designing custom escape hatches prematurely).
- Window behavior on Cmd+,: "Yes." (focus/navigate the single shared Settings window to that app's page via a rouge-settings: deep link, returning smoothly when closed).

Coordinate across Apps, Kit, and OS:
- Protocol & manifest: reuse the sandboxed typed-tree protocol from specs/18-settings.md (static localized search manifest indexed at install/update without launching the app + sandboxed settings entry point over private pipes writing to the app's own SQLite DB in ~/apps/<id> so open app windows react live via spec 10).
- Deep links (Kit / D234): extend rouge-settings: URIs so an app's Cmd+, ('Settings…') opens Settings directly to its own Apps -> <App> page (with optional section/row focus, scoped safely so an app cannot spoof another app).
- First pilot app: identify the cleanest 1st-party pilot (e.g. Terminal, Files, or Notes) to prove the protocol end-to-end before rolling it out across the first-party app suite.

## Done when

- [x] Spec section extending specs/18-settings.md written and reviewed across Apps, Kit, and OS (protocol, static search manifest, live SQLite sync, Settings -> Apps -> <App> placement, and rouge-settings: deep-link contract)
- [x] Kit rouge-settings: deep-link + Cmd+, handoff contract agreed and filed (if framework changes are needed)
- [x] Pilot 1st-party app selected and implementation plan sequenced in specs/apps-plan.md

## Log

- 2027-01-01T19:20Z Taken by the apps coordinator. It is placed after Copy and Paste in the plan. First comes the spec, written in one piece and read by Kit and OS, before any code:
  - The owner’s three answers settle where the settings stand (Q208) and that the pilot has typed rows only; they go into the spec and the list of questions with it.
  - To settle with OS: who may ask for which page, so that no app can open the page of another or write another’s settings, and how the page’s process reaches the app’s own data while the app is open.
  - To settle with Kit: the link with a page and a row, and where the keyboard goes when Settings closes.
  - Pilot, first thought: Terminal, as it has few settings, has them already in its own data and is open while one changes them. Notes has too few, Files too many.
- 2027-01-01T19:20Z What Kit has already: links to a page of Settings with a closed list of pages (D234), and the standard command for settings, with Command-comma on a Mac and no key yet on our desktop.
  - Missing in Kit: a page for each app in that list, the key on our desktop, and that the link names an app by what the system says of the sender, never by what it writes itself. One task of area kit, once the spec says what it needs. Kit reads the spec before.
- 2027-01-01T19:57Z started
- 2027-01-01T19:57Z The spec is written: 18-settings.md, “Settings of our own apps”, with the owner’s decision recorded as D578. Kit and OS read it before any code.
  - Two things are corrected from the first thoughts:
  - An app’s database belongs to one process at a time, so the page cannot write to it while the app is open. Proposed is a small database of its own for settings, which both may open.
  - Terminal saves no setting today. It stays the proposed pilot, as it is sandboxed and open while one changes it; its first row is the text size (T507).
- 2027-01-01T19:59Z The base system's three answers are given to Apps. Settings starts an app's page through one small program of the image, which chooses the copy and drops all extra rights. An app asks for its own page by a call, not by a link, so that the system and not the app says who asks. The description is read at install by the service for apps.
- 2027-01-01T20:00Z Read by Kit and OS, and agreed between the three. Their answers are in the spec:
  - The saved settings use a journal without a shared memory file, so a full disk refuses one write and ends nothing (Kit, T3106).
  - An app asks for its own page with a call and not with a link, as only then the system knows who asks (Kit, T3107).
  - A small program of the image starts the page’s process in a sandbox and decides which copy of the app it takes (OS).
  - Nothing is built before a word on the proposal.
- 2027-01-01T20:01Z Approved architecture proposal in specs/18-settings.md (lead-coordinator, 2027-01-01): dedicated rollback-journal settings.sqlite with watchExternal (T3106), sandboxed settings-page launcher, authenticated caller-checked 'my settings' IPC call instead of spoofable links (T3107), and Terminal text-size pilot for Desktop 95+. Visual design of the page still goes to the owner as a preview.
- 2027-01-01T20:01Z Approved by the lead coordinator on 2027-01-01 (“Approved to proceed for Desktop 95+ with Terminal's text size as the pilot”). The order of the work is in the Apps plan.
- 2027-01-01T20:01Z checked: Spec section extending specs/18-settings.md written and reviewed across Apps, Kit, and OS (protocol, static search manifest, live SQLite sync, Settings -> Apps -> <App> placement, and rouge-settings: deep-link contract)
- 2027-01-01T20:01Z checked: Kit rouge-settings: deep-link + Cmd+, handoff contract agreed and filed (if framework changes are needed)
- 2027-01-01T20:01Z checked: Pilot 1st-party app selected and implementation plan sequenced in specs/apps-plan.md
- 2027-01-01T20:01Z done

## Result

The settings of our own apps stand inside Settings (D578). The spec is agreed between Apps, Kit and OS and approved by the lead coordinator. The pilot is Terminal (T3109); Kit's parts are T3106 and T3107.
