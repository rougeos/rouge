---
id: T3234
title: Cosmos: what is not an address is searched for
status: in-progress
owner: apps-coordinator
area: apps
created: 2027-01-02
updated: 2027-01-02T10:24Z
parent: T2058
---

## Goal

What a person types in Cosmos's address field opens as an address when it is one, and is searched for when it is not.

The owner, 2027-01-02: “we need a url resolver so that typing google.com is enough to go to https://google.com, and also default to a search engine when it's not a domain (let's do Google for now).”

The first half is on main with desktop 99 (T3211). Today anything else is refused with a message.

## Done when

- [ ] Words that are no address open a search with Google, in the same tab and profile
- [ ] A typed password, a file's path or another scheme is never sent to the search engine
- [ ] Tested on both processors, and seen on an installed image

## Log

- 2027-01-02T10:22Z started
- 2027-01-02T10:24Z Built on kit/t3234-cosmos-search (5603820edc): resolveTyped (address, search or refusal), tests, placeholder, de and ko drafts. Types and app tests pass on the Mac. Hosted window check started: gh-53284297856 (arm64), gh-53284303961 (x86_64).
