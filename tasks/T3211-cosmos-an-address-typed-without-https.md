---
id: T3211
title: Cosmos: an address typed without https:// opens
status: in-progress
owner: apps-coordinator
area: apps
created: 2027-01-02
updated: 2027-01-02T10:21Z
blocked: On a branch for desktop 99, then a look at it on an installed image
---

## Goal

Cosmos opens an address typed without https:// in front.

On installed images 46 and 47, example.com and example.org were refused with "Enter an HTTP or HTTPS address". The code takes only what begins with http:// or https://.

Searching the web for plain words is not part of this: which service to ask is the owner's to choose, with the layout of the browser (T2058).

## Done when

- [x] example.com, with a path, a port or a query too, opens as https
- [x] localhost and addresses of this computer open as http
- [x] Another scheme, a name with a password in it and plain words are refused as today, and nothing typed is sent anywhere
- [ ] Tested, and seen on an installed image

## Log

- 2027-01-02T08:28Z started
- 2027-01-02T08:30Z Typed addresses without a scheme now open (hosts as https, this computer as http); table and field tests fail without the change, pass with it. Branch kit/t3211-cosmos-address pushed; running Cosmos checks on hosted arm64 and x86_64.
- 2027-01-02T08:34Z Hosted checks passed on arm64 (gh-53272545906) and x86_64 (gh-53272552361): 5 app tests, types, cosmos-window part. Commit 5b13981447 on kit/t3211-cosmos-address, ready for review. Not yet seen on an installed image.
- 2027-01-02T08:34Z checked: example.com, with a path, a port or a query too, opens as https
- 2027-01-02T08:34Z checked: localhost and addresses of this computer open as http
- 2027-01-02T08:34Z checked: Another scheme, a name with a password in it and plain words are refused as today, and nothing typed is sent anywhere
- 2027-01-02T08:34Z Read by the coordinator and taken for desktop 99: kit/t3211-cosmos-address at 5b13981447. Only what is typed in the field is read this way; a page's own address stays strict. Any name with a dot counts as a host, so file.txt is tried as one, and a single word with a port is refused.
  - Left: a look at it on an installed image.
- 2027-01-02T08:34Z blocked: On a branch for desktop 99, then a look at it on an installed image
- 2027-01-02T10:21Z On main with desktop 99, 8cc0762e0b. Left: seen on an installed image that has it.
