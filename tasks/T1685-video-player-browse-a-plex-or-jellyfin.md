---
id: T1685
title: Video player — Browse a Plex or Jellyfin library
status: in-progress
owner: Video library agent
area: apps
created: 2026-12-26
updated: 2026-12-29T00:05Z
blocked: Local playback comes first in T504 and T1749. The browsing example is available for design work. Both live libraries, account access and offline playback still need verification.
parent: T504
---

## Goal

Owner, 26 December 2026

“Ideas for apps: let the video app connect to a plex/jellyfin server to view a library.”

Explore browsing an existing Plex or Jellyfin library from the video player. Let a person connect to a server, choose a library and inspect a movie or an episode. Keep local playback available without a server.

Start with browsing. Decide separately how a selected title should play and whether playback progress should sync.

## Done when

- [ ] Show how someone connects, chooses a library and browses movies, shows, seasons and episodes. Review the design with the owner using sample libraries.
- [ ] Check both Plex and Jellyfin with test libraries. Show only libraries the signed-in account can access. Distinguish an empty library, an unavailable server and a sign-in that has expired.
- [ ] Disconnect and confirm that another account cannot see the previous account’s library. Check that local files still work offline.

## Log

- 2026-12-26T18:06Z Added the browsing example to the account proposal in spec 19. Two servers can each have a library called Movies. Keep the account, server and library distinct when switching between them. Where to sign in and whether to use a shared adapter remain open in Q208 and Q209.
- 2026-12-26T18:41Z started: Prepare a private example with generated libraries for two servers and accounts. Check that late results and identical names cannot mix libraries. No choice of sign-in flow, shared adapter or playback support is needed for this example.
- 2026-12-26T18:42Z Specs 17 and 19 leave sign-in location, shared adapters and playback open. The private trial will read generated sample lists only, including two servers with identical labels and IDs and two accounts with different libraries.
  - Checking whether a late answer or an old selection can replace the current movie or episode and whether a generated local file remains independently readable.
- 2026-12-26T18:43Z The generated run navigated Movies and Shows through two seasons, then repeated them on a second server with matching names and IDs. Their same-named movie had a different runtime and their episode a different description.
  - All 36 delayed episode outcomes and one old library list were discarded. An empty Shorts list, a server error and an expired sign-in remained distinct. A generated local document could be read in all seven states. No playback or service was involved.
- 2026-12-26T18:44Z Added a second delayed full library list after the limited account was already visible. It could not reintroduce Shows. Two final runs matched byte for byte. Across 330 generated reads, all 38 retired replies and 87 obsolete selections were refused. The separate local text marker read correctly 47 times.
  - Replay with bash build/t1685/replay. The example and notes are ready for the next design discussion. Owner review, actual Plex and Jellyfin access, local playback, sign-in and progress sync are unverified.
- 2026-12-26T18:45Z I replayed the sample and matched the recorded results exactly. Both servers call themselves Studio and report the same number. Choosing a film by those labels alone would confuse the 93-minute and 105-minute versions.
  - The example distinguishes them by separate in-memory references. Identifying each real source across launches still needs a check with both services.
- 2026-12-26T18:45Z blocked: Local playback comes first in T504 and T1749. The browsing example is available for design work. Both live libraries, account access and offline playback still need verification.
- 2026-12-29T00:05Z Image 22 gives networked apps and containers a shared localhost for each person (T2143). Check a known server address independently of finding servers automatically. Image 22 omits discovery traffic. T2333 covers the relay trial.
