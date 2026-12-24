---
id: T1396
title: Compositor: an app opened from the launcher takes the keyboard, also when it knows nothing of the desktop's token
status: done
owner: t1396-named-app
area: kit
created: 2026-12-24
updated: 2026-12-24T20:02Z
parent: T820
---

## Goal

When a person opens an app from the launcher, the launcher hands the app a token. The app's first window shows it, comes forward and has the keyboard.

An app that does not use the token opens under the window in front. Nobody has the keyboard for up to 5 seconds, then the window before has it back. The person sees an app they opened themselves stay behind, and types into nothing.

There is a rule for programs without a token: the first window of a program that the pressed app started itself comes forward. An installed app is started by the system's service manager and not by the launcher, so that rule does not see it.

The compositor knows two things for certain. The launcher's token names the app it was made for, and an app in a sandbox is known by its sandbox's word. When the two are the same app, its first window after the press is the one that the person asked for.

Seen by the OS side in the image's test with a small client that uses no token (T1321).

## Done when

- [ ] First what it is worth: which toolkits and kinds of app from Flathub use the token on their own and which do not (SDL, GLFW, Java, an older Electron), each tried under the compositor
- [x] The first window of an app in a sandbox that the launcher has just started takes the keyboard and comes forward, though the app uses no token; its other windows and any other app's do not
- [x] It counts only for the press that started it, once, within the time that a token has, and not after another press or key
- [x] An app that was not started by the person gains nothing by it, also one of the same maker, and one that runs already is judged as today
- [x] Checks for each case on both processor types, and the page docs/activation.md says it

## Log

- 2026-12-24T18:08Z assigned: t1396-named-app
- 2026-12-24T18:08Z started
- 2026-12-24T18:09Z What it is worth, by source: SDL 2 and 3 use the token they are started with; GLFW (3.3.10, 3.4, master) never reads XDG_ACTIVATION_TOKEN, so no GLFW app uses it; winit leaves it to the app. So the rule is worth building. Java's own windows are X11 and there is no Xwayland. Next: check the launcher's name against the sandbox's id.
- 2026-12-24T18:09Z The launcher names an app by its desktop entry's id (core/src/apps.rs ask_press(&entry.id)). A Flatpak may export more entries than its own, named <app id>.<more>.desktop (LibreOffice: org.libreoffice.LibreOffice.writer), while its sandbox says the bare app id. Told kit-coordinator and waiting before building.
- 2026-12-24T18:13Z Built at e0ffba360: the rule in activation.rs (judged by the same spend as a shown token), step named_app, docs/activation.md. Hosted jobs gh-51641566368 (arm64) and gh-51641582616 (x86_64): the step, unit tests, clippy, the steps beside it, a GLFW trial, nine faults.
- 2026-12-24T18:35Z Hosted jobs passed on both processor types (arm64 gh-51642174544, x86_64 gh-51642198894):
  - named_app with both renderers, 0 failed; 349 unit tests; clippy; activation, opening, opening_edges, app_states, sandboxed 0 failed
  - nine faults put in, each seen to fail the step
  - GLFW: outside a sandbox it opens behind with the mark; in the named app's sandbox it has the keyboard
  - Now the whole desktop workflow at ab8c905af.
- 2026-12-24T18:51Z Kit coordinator: accepted, and taken into the thirteenth build. The full desktop run 51645027627 on ab8c905af is read job by job: no failure on either processor type, 62 checks more than main's.
  - No outside reading for this one: it gives an app nothing but the keyboard for its one first window, after the person's own press in the launcher, and the name is the sandbox's word, not the app's.
- 2026-12-24T18:51Z Whole desktop workflow 51645027627 on ab8c905af (both processor types) passed:
  - each of the two sets of four compositor parts ran 176 of 176 steps, 0 failed; named_app 0 failed with both renderers
  - 349 unit tests, clippy, touchpad and portal jobs green
  - Ready for the coordinator. Not done: of the toolkits only GLFW was tried under the compositor; SDL by source; Java's X11 windows cannot run (no Xwayland); Electron not looked at.
- 2026-12-24T18:51Z checked: The first window of an app in a sandbox that the launcher has just started takes the keyboard and comes forward, though the app uses no token; its other windows and any other app's do not
- 2026-12-24T18:51Z checked: It counts only for the press that started it, once, within the time that a token has, and not after another press or key
- 2026-12-24T18:51Z checked: An app that was not started by the person gains nothing by it, also one of the same maker, and one that runs already is judged as today
- 2026-12-24T18:51Z checked: Checks for each case on both processor types, and the page docs/activation.md says it
- 2026-12-24T18:51Z checked: The first window of an app in a sandbox that the launcher has just started takes the keyboard and comes forward, though the app uses no token; its other windows and any other app's do not
- 2026-12-24T18:51Z checked: It counts only for the press that started it, once, within the time that a token has, and not after another press or key
- 2026-12-24T18:51Z checked: An app that was not started by the person gains nothing by it, also one of the same maker, and one that runs already is judged as today
- 2026-12-24T18:51Z checked: Checks for each case on both processor types, and the page docs/activation.md says it
- 2026-12-24T18:51Z Kit coordinator, on what the report leaves to me: a program outside every sandbox could give itself an app's id and take the keyboard once, for that app's launch. Accepted: such a program can do more than that already, and none but the system's own runs outside the sandbox (D413).
  - Item 1 was answered in part. GLFW was tried under the desktop and does not use the token; SDL uses it, by its source; Electron's use is in docs/activation.md already. It is enough to say what the rule is worth: apps built on GLFW or winit. Java was not looked at.
  - An app opened from a second entry of its package (its id and one word more) gets nothing by its name; the page says so.
- 2026-12-24T20:02Z done

## Result

On main in 3171acb62: the first window of a sandboxed app that the launcher has just started has the keyboard and comes forward, though the app uses no token; kit run 51653501697 on arm64 and macOS, and desktop run 51653505813 on both processor types, read job by job.
In the desktop run two lines of another check failed once on arm64: it looked at a file while that was being written (T426 repairs the check).
Which toolkits use the token by themselves was not tried one by one (item 1): the rule does not ask for it. It is seen on the test PC with an image that has this build.
