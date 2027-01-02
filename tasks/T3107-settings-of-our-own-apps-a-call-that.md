---
id: T3107
title: Settings of our own apps: a call that opens the asking app's page, and Command-comma
status: in-progress
owner: kit-coordinator
area: kit
created: 2027-01-01
updated: 2027-01-02T03:45Z
parent: T3098
---

## Goal

An app's Settings command brings Settings forward at the app's own page (T3098, spec 18).

The app does not say who it is. A service of the desktop takes the call, reads from the system which app is asking, asks the compositor for the person's press as links do, and opens Settings there.

It waits for the owner's word on the proposal in spec 18.

## Done when

- [x] An app in a sandbox opens its own settings, and no other app's, for the person's press; a name that the app writes is not taken
- [x] A link from a sandbox, a browser's too, to an app's settings is refused
- [ ] Command-comma in an app of ours with settings opens them on our desktop; an app without settings has no such command

## Log

- 2027-01-01T20:02Z The plan is approved (T3098). It starts once desktop 94 is closed
- 2027-01-01T21:58Z started
- 2027-01-01T22:03Z Plan: the desktop's portal program takes a call on the session bus; who asks is read from the system, and a sandboxed app's own word about its name is not used. The press is asked of the compositor as for links. Settings gets a link to a new 'apps' page (App Permissions until T3109's page is there). An app says kit.hasSettings to have the command.
- 2027-01-01T22:33Z Pushed 14dd8db1e0 to kit/t3107-own-settings: the call, the link refusal, kit.hasSettings with Command-comma. Kit's TS tests and type check pass on the Mac; portal unit tests pass in the build machine. Hosted runs started.
- 2027-01-01T22:33Z Pushed at 14dd8db1e0, runs going. OS and Apps know the two lines of Terminal's rights and the declaration that go in with Terminal's settings page. Before it lands: both outside readers
- 2027-01-01T23:14Z Added the three conditions: only an app that SettingsPages lists with a description is answered (refused while it cannot be asked), the name is not replaceable and nothing starts it, unknown rows are left out. The proof with real Flatpak proxies passed on both processors. Now waiting, about 20 minutes, for a free build slot to see each new check red.
- 2027-01-01T23:57Z Pushed 9d454f8520. In the build machine the check with real Flatpak sandboxes passes (27 of 27) and each protection, taken out one at a time, makes its check fail. The first push's hosted runs passed but for one CLI test that listed the declaration's fields, fixed here. Hosted runs of this commit under way.
- 2027-01-02T00:40Z Ready for review: 9d454f8520 on kit/t3107-own-settings. The kit run and the desktop run are green (desktop on its second attempt: one frame-timing check of the compositor, which this branch does not touch, failed once). The call and the refused link are checked with real Flatpak apps on both processors. Command-comma is checked by tests only, not on an image.
- 2027-01-02T00:40Z checked: An app in a sandbox opens its own settings, and no other app's, for the person's press; a name that the app writes is not taken
- 2027-01-02T00:40Z checked: A link from a sandbox, a browser's too, to an app's settings is refused
- 2027-01-02T00:52Z Two outside readings of it are in, one of them without the security half, which that reader declined. Found right: how it is told who asks, the link that is made, the ownership of the name. Eleven points are being repaired, each with a test where it can have one; then Kit reads it, and OS the whole
- 2027-01-02T01:13Z Outside readers' points taken up. Their tests were seen to fail on the old code (rouge-base and the Mac); the fixes are in and being checked.
- 2027-01-02T01:40Z Fixes for the outside readings pushed to kit/t3107-own-settings (36e1e368ce), with [x86_64-now]. Waiting for the hosted runs.
- 2027-01-02T02:27Z Ready for review: 36e1e368ce on base 2a0b0d05dc. Hosted kit run 53230793729 and desktop run 53230793689 passed, the app settings check on both processors.
- 2027-01-02T02:27Z The repaired whole is read by the coordinator (36e1e368ce): yes. Both runs are green, and the base system's coordinator reads it next. Control-comma as its key waits for the owner's answer in T3165; Command-comma and the Settings command in the menu do not
- 2027-01-02T02:29Z Read whole by the base system's coordinator and accepted for Desktop 97. Image 47 tries it against the real list of apps with settings, with the two lines of rights in the base
- 2027-01-02T02:40Z Two small commits pushed, head d539e26232: the Settings key is only where Command is the shortcut key, until T3165 is answered; a doc comment moved. Unit tests and a clippy of the backend crate pass; no hosted run.
- 2027-01-02T03:45Z On main with desktop 97 (6dded88ba7), for image 47. Left: seen on a real computer with that image
