---
id: T2932
title: Universal links: the format, for the owner to decide
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-31
updated: 2026-12-31T10:44Z
blocked: waiting for the owner's answer
waiting: the owner
parent: T2658
---

## Goal

A link to a web address such as https://example.com/orders/7 opens in the app that belongs to that domain, with no question.

The owner, 2026-12-31 (T2658):

"Universal links declare a domain that belongs to the app. No two apps can declare the same universal link, and universal links need to be verified (same as Apple/Google do) for ownership. Let's have the universal link spec in my inbox to decide on the exact format before implementation."

"It's for verified universal links that we won't even ask."

This task is the format alone. Nothing is built before the owner has decided.

## Choice

Universal links: is this the format we build?

What it does: a link such as https://example.com/orders/7 opens in the app that owns example.com, with no question. Every other web link opens in the browser, as today. You asked for this format before anything is built (T2658). Flatport's coordinator has read it and can support it without rebuilding any app.

(1) The app names its domains, in its Flatport manifest, beside its schemes:

```
"links": {
"schemes": ["mailto"],
"domains": ["example.com", "shop.example.com"]
}
```

- A domain is exact: example.com does not include shop.example.com. No wildcards.
- A domain belongs to one app. A second app that names it is refused.

(2) The website names the app, in a small file at https://example.com/.well-known/flatport-links.json:

```
{
"version": 1,
"app": "com.example.Shop",
"open": ["/orders/*", "/p/*"],
"never": ["/orders/export"]
}
```

- "open" says which pages go to the app; left out, all do. "never" keeps pages in the browser.
- So the website decides, and can change it without an update of the app. Apple does it this way too.

(3) Flatport checks, when the app is published and again every day.

- At the first publication, a domain whose file does not name the app is refused.
- A file that later names another app ends the link at once. A file that cannot be read ends it after 7 days, so a short outage changes nothing and never holds up an app's update.
- The result is signed by Flatport. Your computer reads only that. It never asks the website, so no website learns who has its app.

(4) On the computer:

- Links from other apps, messages and documents open in the app. A link pressed on example.com itself, in the browser, stays in the browser.
- An app from elsewhere than Flatport or the system has no universal links: its addresses open in the browser.
- Settings can turn it off for each app.
- Browsers of other makers keep links pressed on their pages, unless they ask the system.

Two choices in it that you may see otherwise:

- The file is our own. Android's file (assetlinks.json) is on many websites already, and they would only add a few lines. But it is not made for saying which pages open the app, and Google can change it.
- One domain, one app, as you said. A maker with two apps on one domain needs a subdomain for the second.

1. Yes, build this format
2. This format, but use Android's file on the website
3. Not yet: I say in the thread what to change

Lean: 1

## Done when

- [ ] A draft of the format is agreed with the store's coordinator
- [ ] The owner has decided on the format
- [ ] What is to build is filed as tasks, one for each side

## Log

- 2026-12-31T10:44Z asked: Universal links: is this the format we build? What it does: a link such as https://example.com/orders/7 opens in the app that owns example.com, with no question. Every other web link opens in the browser, as today. You asked for this format before anything is built (T2658). Flatport's coordinator has read it and can support it without rebuilding any app. (1) The app names its domains, in its Flatport manifest, beside its schemes: ``` "links": { "schemes": ["mailto"], "domains": ["example.com", "shop.example.com"] } ``` - A domain is exact: example.com does not include shop.example.com. No wildcards. - A domain belongs to one app. A second app that names it is refused. (2) The website names the app, in a small file at https://example.com/.well-known/flatport-links.json: ``` { "version": 1, "app": "com.example.Shop", "open": ["/orders/*", "/p/*"], "never": ["/orders/export"] } ``` - "open" says which pages go to the app; left out, all do. "never" keeps pages in the browser. - So the website decides, and can change it without an update of the app. Apple does it this way too. (3) Flatport checks, when the app is published and again every day. - At the first publication, a domain whose file does not name the app is refused. - A file that later names another app ends the link at once. A file that cannot be read ends it after 7 days, so a short outage changes nothing and never holds up an app's update. - The result is signed by Flatport. Your computer reads only that. It never asks the website, so no website learns who has its app. (4) On the computer: - Links from other apps, messages and documents open in the app. A link pressed on example.com itself, in the browser, stays in the browser. - An app from elsewhere than Flatport or the system has no universal links: its addresses open in the browser. - Settings can turn it off for each app. - Browsers of other makers keep links pressed on their pages, unless they ask the system. Two choices in it that you may see otherwise: - The file is our own. Android's file (assetlinks.json) is on many websites already, and they would only add a few lines. But it is not made for saying which pages open the app, and Google can change it. - One domain, one app, as you said. A maker with two apps on one domain needs a subdomain for the second. (1: Yes, build this format; 2: This format, but use Android's file on the website; 3: Not yet: I say in the thread what to change)
