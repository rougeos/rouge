---
id: T340
title: Session: our own portal backend, the system appearance (Settings) first
status: in-progress
owner: t378-toolkit-look
area: kit
created: 2026-12-21
updated: 2026-12-23T14:02Z
---

## Goal

The image has no system appearance: its desktop portal has no backend, so nothing answers 'light or dark', an accent or reduced motion (found on the play image, T330).

Agreed with the OS coordinator, 2026-12-21: one backend of ours for every portal that shows or holds something of the desktop's, as interfaces of one session service (org.freedesktop.impl.portal.*), in desktop/ beside the compositor, in its own Cargo workspace. No GNOME, KDE or GTK backend in the image. Settings is the first interface: read-only and small. The file chooser, notifications, screenshots and the rest follow as the desktop reaches them.

The element, the portals.conf that names it for each interface it implements (and nothing for the others, so an app gets a clean 'not available'), and the unit in the session's slice are the OS side's, in a task of its own against this one.

Every sandboxed app reaches it through the portal: the rules for session services apply (os/docs/service.md), and it gets both outside readings before it merges.

Placed behind the session's bar, dock and Settings app.

## Done when

- [ ] A session service of ours implements org.freedesktop.impl.portal.Settings: color-scheme, accent-color, contrast, and reduced motion where toolkits read it, with change signals
- [ ] Our apps and shell surfaces, a GTK app and a Qt app on the image all follow one setting, changed while they run; checked in the headless session and on the image
- [ ] Both outside readings done and their findings fixed test-first, before it merges
- [ ] Where the setting is stored and who may change it is decided with the Settings app's design

## Log

- 2026-12-22T04:58Z assigned: unassigned
- 2026-12-23T13:54Z assigned: t378-toolkit-look
- 2026-12-23T13:54Z Given out by the kit coordinator, 2026-12-23. It moves up: Open and Save in sandboxed apps (D521), light and dark, notifications and opening a link in another app all wait for this service.
  - First step: the Settings interface alone, read-only and small, so that the image's side (T341) and the first outside readings are done early.
  - Second step, once Files' dialog (T659) and the parent window (T664) are ready: the file chooser.
- 2026-12-23T13:55Z started
- 2026-12-23T13:58Z Read first: the service rules, specs 04 and 34, D196 and D223, and the portal front end's source at the image's version (1.22.1).
  - The front end calls the backend synchronously, once as it starts and again for each read by an app, and passes on an app's list of namespaces with no limit. So answers come from memory, and the list is cut at a fixed size.
  - Spec 04 section 9.3 already gives our own settings named folders in the person's config folder, 'desktop' among them.
  - The design in ten lines is with the coordinator. Two points wait for a ruling: the file's place, and that Settings writes it through the framework's helper so that this service writes nothing.
  - T383 is an older task for the same backend.
- 2026-12-23T14:02Z The coordinator agreed the design (13:59 and 14:00Z).
  - The setting is one small file, ~/config/desktop/appearance.json. Settings writes it through the framework's helper; this service only reads it.
  - The base system makes the folder at each sign-in, and starts its own part (T341) now.
  - A GTK 4 app must not look worse the day this lands. If its font changes without the font keys, they are served in this step and not in T482.
  - The first version of the crate builds on kit/t340-portal (not pushed yet): 9 unit tests and clippy pass. It adds no crate that the framework's helper does not already have.
  - Next: the check on a private bus with the real front end.
