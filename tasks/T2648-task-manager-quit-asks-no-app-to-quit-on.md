---
id: T2648
title: Task Manager: Quit asks no app to quit on a real system
status: done
owner: kit-coordinator
area: kit
created: 2026-12-29
updated: 2026-12-29T22:09Z
---

## Goal

Quit in Task Manager should ask an app to close, with the app's own question about unsaved work. On image 28 it answers "Couldn't ask … to quit." for every app, and the app stays open. Force Quit works.

The cause, measured on the image and on the test PC:

- The compositor knows an app's start by the marker `user.invocation_id` on the folder of its control group (`start_of` in `desktop/compositor/src/awake.rs`).
- The service manager of the system writes that marker. The one of a person's session writes it on none of its units: 25 of 25 had none.
- The compositor's own test sets the marker itself, so it passes.

The same number is there in another place: the session's manager keeps a link `$XDG_RUNTIME_DIR/systemd/units/invocation:UNIT`, whose target is the start's 32 digits. It was seen for services and for the scopes of Flatpak apps.

What a repair does to the image is tried by the base system's side again, with the trial of T853.

## Done when

- [x] Quit reaches an app of the image, a Flatpak app and one of two copies, on a session of a real service manager
- [x] The test uses what the service manager writes, not a marker of its own

## Log

- 2026-12-29T19:23Z started
- 2026-12-29T19:23Z The compositor reads the link beside the session's units now, and nothing else. The test keeps the same link that the manager makes, in place of a marker of its own. Compiled and checked on hosted machines next; the trial on an image is the base's.
- 2026-12-29T19:46Z Proved on hosted runners, both processors (gh-52595861085, gh-52595887104): the step for closing apps is green on both renderers with the link that the service manager keeps (82 checks), and 12 of its checks are red when the compositor looks for another name. Left: the trial on an image, by the base.
- 2026-12-29T19:46Z checked: The test uses what the service manager writes, not a marker of its own
- 2026-12-29T20:44Z Seen working on a real session of the system (arm64 virtual machine): Quit closes an app of the image, a Flatpak app and one of two copies; an app with unsaved words asks first. An app that does not respond stays until Force Quit. X11 apps and x86_64 are not tried yet.
- 2026-12-29T20:45Z checked: Quit reaches an app of the image, a Flatpak app and one of two copies, on a session of a real service manager
- 2026-12-29T20:45Z Seen on an arm64 test machine with this compositor (74b536e688) put on a session of the image, no image built. The old fault first: "Couldn't ask Settings to quit." Then Settings, Calculator (a Flatpak app) and one of two Calculators closed, the other stayed. Text Editor with unsaved words asked "Save Changes?"; Cancel kept them, Discard closed it. Once more with image 31.
- 2026-12-29T22:09Z done

## Result

On main with the 76th (cbe2a7b0b6). Quit in Task Manager reaches an app of the image, a Flatpak app and one of two copies; tried on a real arm64 session.
