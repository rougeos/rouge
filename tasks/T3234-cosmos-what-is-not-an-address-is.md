---
id: T3234
title: Cosmos: what is not an address is searched for
status: in-progress
owner: apps-coordinator
area: apps
created: 2027-01-02
updated: 2027-01-02T11:07Z
parent: T2058
---

## Goal

What a person types in Cosmos's address field opens as an address when it is one, and is searched for when it is not.

The owner, 2027-01-02: “we need a url resolver so that typing google.com is enough to go to https://google.com, and also default to a search engine when it's not a domain (let's do Google for now).”

The first half is on main with desktop 99 (T3211). Today anything else is refused with a message.

## Done when

- [x] Words that are no address open a search with Google, in the same tab and profile
- [x] A typed password, a file's path or another scheme is never sent to the search engine
- [ ] Tested on both processors, and seen on an installed image

## Log

- 2027-01-02T10:22Z started
- 2027-01-02T10:24Z Built on kit/t3234-cosmos-search (5603820edc): resolveTyped (address, search or refusal), tests, placeholder, de and ko drafts. Types and app tests pass on the Mac. Hosted window check started: gh-53284297856 (arm64), gh-53284303961 (x86_64).
- 2027-01-02T10:40Z Done on kit/t3234-cosmos-search (5603820edc, 2d95b5fb9c), not landed.
  - Hosted gh-53285524538 (arm64) and gh-53285529924 (x86_64) passed: app tests 6 of 6, types, window check 20 PASS, none unjudged.
  - Not checked: an installed image, the real engine, the look of the longer refusal text.
- 2027-01-02T10:40Z checked: Words that are no address open a search with Google, in the same tab and profile
- 2027-01-02T10:40Z checked: A typed password, a file's path or another scheme is never sent to the search engine
- 2027-01-02T10:40Z Read by the coordinator at 2d95b5fb9c; green on both processors (gh-53285524538 arm64, gh-53285529924 x86_64). Sent back for two things.
  - The name of a computer on the person's own network, with a port or a slash (intranet:8080, router/), opens, and is not sent to the search engine.
  - The sentence of a refusal is shorter.
- 2027-01-02T10:54Z Both corrections are on kit/t3234-cosmos-search (ff59c9efab, 067e519f28), not landed.
  - Names on the person's own network open over http; a port that is none is refused; the refusal is shorter.
  - Hosted gh-53286099507 (arm64) and gh-53286104664 (x86_64) passed at ff59c9efab: app tests 6 of 6, types, window check 20 PASS.
  - Pictures at 480x280, light, en and de: the message is whole. 067e519f28 changes only the German wording; picture from gh-53287078650.
  - Seen there: at that width the address field is about 50 px wide. The toolbar was so before this task.
- 2027-01-02T10:55Z Accepted by the apps coordinator, at 067e519f28. I read the code and looked at the message's picture.
  - A name with a port or a slash (intranet:8080, router/) opens over http and is never sent to the search. A wrong port is refused.
  - Accepted side effects: and/or, km/h and TCP/IP open as an address; a ? in front searches for them.
  - 20 window checks pass on each processor at ff59c9efab; after it only the German wording changed.
  - Given to Kit for desktop 101. Not tried with the real web engine or on an image.
  - In the narrowest window the address field is about 50 pixels wide. The new design (T2058) replaces that bar, so it gets no repair of its own.
- 2027-01-02T11:07Z unit-first on kit/t3234-cosmos-search (067e519f28), hosted arm64 gh-53287608876: passed. Nothing to repair.
