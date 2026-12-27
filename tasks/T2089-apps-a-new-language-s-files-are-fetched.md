---
id: T2089
title: Apps: a new language's files are fetched when the person changes the language
status: in-progress
owner: t172-languages
area: os
created: 2026-12-27
updated: 2026-12-27T14:37Z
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
