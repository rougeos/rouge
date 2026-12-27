---
id: T2089
title: Apps: a new language's files are fetched when the person changes the language
status: in-progress
owner: t172-languages
area: os
created: 2026-12-27
updated: 2026-12-27T15:19Z
parent: T172
---

## Goal

When a person changes their language, or later their list of languages or their region (T172), the installed apps get that language's files at once and not only with their next daily update.

Without it an app can fall back to plain English as a whole after the next sign-in. That was seen with GNOME's Calculator: words in German, formats of French Switzerland, French never fetched, and the whole app was in English.

The apps service does it: it notices the change in the person's own account list, adds the languages to Flatpak's setting and fetches them. A connection that costs money waits, as the updates do.

It lands before the region setting or together with it.

## Done when

- [ ] After a change of the language in the account's record, an installed app gets that language's files without waiting for the daily update; a test on an image shows it, red without the change
- [ ] On a connection that costs money, and without a network, it waits and is done later; nothing else of the app service waits for it
- [ ] What it costs in disk and time for ten apps is measured and written down

## Log

- 2026-12-27T14:30Z assigned: t172-languages
- 2026-12-27T14:30Z started
- 2026-12-27T14:37Z Design, and the code is written (not yet compiled: the build waits for the shared lock).
  - The service watches the person's own row in the accounts' list (inotify, no polling).
  - A new language is added to Flatpak's own setting for extra languages; what the person set there themselves stays.
  - The daily round is made due at once, by its own rules. Where they say no it stays due, over a restart too.
- 2026-12-27T14:55Z The service's own tests are green (121), the new ones among them, run in a test machine on the image's own Flatpak library.
  - F28 is written into F14's guest script. It runs now against the image's unchanged service, where it must be red.
- 2026-12-27T15:06Z Committed and pushed to base/languages-fetch; the full run has begun.
  - F28 in a test machine: red with the image's service (nothing after 60 s), green with the change (1.7 s, a small made-up source).
  - Four other checks of F14 fail in that machine, with the unchanged service too: its network answers at once where the test needs a silent one. The run on GitHub judges them.
  - Next: what ten real apps cost.
- 2026-12-27T15:11Z Correction on the four other checks of F14: they failed because a first, broken start of the test had left Flathub's name turned away in that machine, not because of its network.
  - Repeated without that: 81 checks. Two fail because the machine has a real network behind Flathub, one because I had stopped the service.
  - One is a race in the test itself, once in four runs of mine: a call made right after the kill can still reach the dying process (connection reset).
- 2026-12-27T15:19Z Ten real apps (6.2 GB with their runtimes), written into os/docs/apps-service.md:
  - French added to English: 18 s, 9 MB downloaded, 27 MB on the disk.
  - Chinese on top: 16 s, 14 MB, 43 MB.
  - All 15 translations had the new language after it. After the next start of the machine the session was in Chinese, with the files there already.
  - The test machine is stopped and removed.
