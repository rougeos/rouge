---
id: T893
title: Store — Loading screenshots from an app listing
status: done
owner: Apps coordinator
area: apps
created: 2026-12-23
updated: 2026-12-26T12:34Z
parent: T508
---

## Goal

Some listings point to screenshots on a publisher’s server. Loading one can tell that server which app someone viewed. The current design uses local examples.

Decide how to show screenshots before enabling any remote loading. The Store can still show catalog text and local artwork without fetching a screenshot.

## Choice

Should opening an app page contact that app’s screenshot host?

I recommend showing artwork that came with the catalog automatically. For other screenshots, show a Load Screenshots button with the host name. That keeps browsing private until the person chooses to load the pictures.

We could also serve copies from our own infrastructure, which takes hosting and update work.

1. Load third-party screenshots only on request.
2. Show only artwork already in the catalog.
3. Serve screenshots from our own infrastructure.
4. Load directly from the publisher when the app page opens.

Lean: 1

## Answer

- 2026-12-26T08:59Z option 3: Serve screenshots from our own infrastructure.; We will expose an endpoint as part of the rouge registry. We can figure that out later. For now, load 3rd party without confirmation. Make a note of the future work needed.

## Done when

- [x] Decide when screenshots may be requested and from whom. Record the implications for privacy, offline pages and the Store’s network access.

## Log

- 2026-12-23T15:37Z started
- 2026-12-23T15:37Z asked: Should opening an app page contact that app’s screenshot host? I recommend showing artwork that came with the catalog automatically. For other screenshots, show a Load Screenshots button with the host name. That keeps browsing private until the person chooses to load the pictures. We could also serve copies from our own infrastructure, which takes hosting and update work. (1: Load third-party screenshots only on request.; 2: Show only artwork already in the catalog.; 3: Serve screenshots from our own infrastructure.; 4: Load directly from the publisher when the app page opens.)
- 2026-12-26T08:59Z answered: option 3 (Serve screenshots from our own infrastructure.); We will expose an endpoint as part of the rouge registry. We can figure that out later. For now, load 3rd party without confirmation. Make a note of the future work needed.
- 2026-12-26T12:34Z D539 allows direct screenshot requests on a listing until the registry serves them. A host can learn which app was viewed. Keep local text and artwork offline.
  - The Flatpak coordinator confirmed direct screenshot links in the catalog. T516 still needs the sandboxed Store to demonstrate its access. No remote loading was enabled.
- 2026-12-26T12:34Z checked: Decide when screenshots may be requested and from whom. Record the implications for privacy, offline pages and the Store’s network access.
- 2026-12-26T12:34Z done

## Result

D539 permits direct screenshot loading on a listing until the registry can serve the images. The spec records what hosts learn, offline behavior and the remaining sandbox checks.
