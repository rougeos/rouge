---
id: T3105
title: Dev image: stop auto-launching Demo and Tasks on sign-in
status: done
owner: os-coordinator
area: os
created: 2027-01-01
updated: 2027-01-02T03:28Z
---

## Goal

Stop automatically launching the Demo and Tasks apps on sign-in in TEST/dev images (currently started by os/files/kit-play/rouge-dev-apps.service via graphical-session.target.wants in os/elements/kit/play.bst).

Keep the dev apps installed and launchable manually on dev images (e.g. via rouge-dev-app / dev strip) if still needed, unless anything else should also be cleaned up, and update OS image checks and integrity tests (base.yml, integrity_play.py, integrity_session.py, etc.) that currently assert or mask rouge-dev-apps.service.

The owner, 2027-01-01: "Can we stop launching the demo app automatically on dev images?" "(And task)"

## Done when

- [x] Signing into a TEST/dev image no longer auto-launches Demo or Tasks (rouge-dev-apps.service removed or not enabled in graphical-session.target.wants)
- [x] Demo and Tasks remain manually launchable on dev images via rouge-dev-app / dev strip
- [x] OS build checks (.github/workflows/base.yml) and integrity/guest tests (integrity_play.py, integrity_session.py, etc.) are updated and green on both architectures

## Log

- 2027-01-01T19:58Z assigned: agent-no-dev-apps
- 2027-01-01T19:58Z Goes into image 44. An agent takes the start out of the image; the tests that use the two windows open them by themselves.
- 2027-01-01T20:00Z started
- 2027-01-01T20:00Z Removing the dev image's unit that opened Tasks and the demo; tests that use those windows will open them themselves.
- 2027-01-01T20:05Z Change committed on base/no-dev-apps (c8f525d642), not pushed. check-sources: 55 passed, 0 failed, 4 not run on the Mac. Nothing run on an image yet.
- 2027-01-01T20:08Z Read and accepted. The start is out of the image, both apps still open from the launcher, and a test looks for 30 seconds after a sign-in that neither is there by itself. Its tests run on an image now; it is in image 44.
- 2027-01-01T21:45Z The change's own run is read: the image is built and every check of a signed-in desktop passes on x86_64 without Demo and Tasks opening by themselves. One job is red, by a test's own fault that is repaired already in image 44. That job ended before it looked at the built image, so image 44's full run does that, on both kinds of processor.
- 2027-01-01T23:25Z assigned: os-coordinator
- 2027-01-01T23:25Z The building agent has finished; the change is in image 44, whose full run is going. The coordinator holds the task until that image is out.
- 2027-01-02T03:28Z checked: Signing into a TEST/dev image no longer auto-launches Demo or Tasks (rouge-dev-apps.service removed or not enabled in graphical-session.target.wants)
- 2027-01-02T03:28Z checked: Demo and Tasks remain manually launchable on dev images via rouge-dev-app / dev strip
- 2027-01-02T03:28Z checked: OS build checks (.github/workflows/base.yml) and integrity/guest tests (integrity_play.py, integrity_session.py, etc.) are updated and green on both architectures
- 2027-01-02T03:28Z done

## Result

On main with image 45. Demo and Tasks no longer open at sign-in on a dev image; both can still be opened by hand.
- A test looks for 30 seconds after a sign-in on x86_64. On the virtual Mac (arm64) neither opened.
