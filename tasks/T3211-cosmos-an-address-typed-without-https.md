---
id: T3211
title: Cosmos: an address typed without https:// opens
status: queued
owner: apps-coordinator
area: apps
created: 2027-01-02
updated: 2027-01-02T08:27Z
---

## Goal

Cosmos opens an address typed without https:// in front.

On installed images 46 and 47, example.com and example.org were refused with "Enter an HTTP or HTTPS address". The code takes only what begins with http:// or https://.

Searching the web for plain words is not part of this: which service to ask is the owner's to choose, with the layout of the browser (T2058).

## Done when

- [ ] example.com, with a path, a port or a query too, opens as https
- [ ] localhost and addresses of this computer open as http
- [ ] Another scheme, a name with a password in it and plain words are refused as today, and nothing typed is sent anywhere
- [ ] Tested, and seen on an installed image
