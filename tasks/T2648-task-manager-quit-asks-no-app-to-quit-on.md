---
id: T2648
title: Task Manager: Quit asks no app to quit on a real system
status: in-progress
owner: kit-coordinator
area: kit
created: 2026-12-29
updated: 2026-12-29T19:23Z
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

- [ ] Quit reaches an app of the image, a Flatpak app and one of two copies, on a session of a real service manager
- [ ] The test uses what the service manager writes, not a marker of its own

## Log

- 2026-12-29T19:23Z started
- 2026-12-29T19:23Z The compositor reads the link beside the session's units now, and nothing else. The test keeps the same link that the manager makes, in place of a marker of its own. Compiled and checked on hosted machines next; the trial on an image is the base's.
