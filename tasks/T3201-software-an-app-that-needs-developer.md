---
id: T3201
title: Software: an app that needs Developer Mode is grayed out and says why
status: queued
owner: apps-coordinator
area: apps
created: 2027-01-02
updated: 2027-01-02T07:49Z
blocked: Waiting to be drawn for the owner; then for the image with OS's half (T3202)
parent: T2980
---

## Goal

Show in Software which apps cannot be used without Developer Mode, and why.

Some apps ask to run commands on the computer itself. Rouge refuses that, and with Developer Mode an app's commands run in a dev environment instead. About 25 apps are useless without it.

The owner, 2027-01-02, on T2980: "option 2: Block the 25 that are useless without it until they are linked, explain for the rest; I think we should add a flatpak attribute that flatport can add to mark as app as \"I know it requires spawn, but it can still work without\". In that case, we allow install. In the other case, we grey out the app in the store, and in explain that it cannot be installed without dev mode."

What it waits for:

- The apps service says it with its answer about an install, as a reason of its own (T2980, OS). Software shows that answer and never decides it.
- Flatport's mark, in the app's metadata and in the catalog.

It is drawn for the owner first. The page of an app is being rethought (T3124), so this is a state of that page and of the lists, not a card of its own.

## Done when

- [ ] The owner has seen an app that needs Developer Mode in a list, in a search and on its page, and said that the design is right
- [ ] Such an app is grayed out and cannot be installed while Developer Mode is off, and the page says why and who can turn it on
- [ ] An app marked as working without it can be installed, and its page says that some features may not work
- [ ] Turning Developer Mode on brings Install back with Software open
- [ ] Seen on an installed image on both processors

## Log

- 2027-01-02T07:41Z blocked: Waiting for OS's rule and its answer about an install (T2980)
- 2027-01-02T07:43Z OS has settled the rule (D585) and builds the system's half (T3202).
  - The service refuses such an install with a reason of its own, NeedsDevMode, and says for every app that asks whether running commands is "needed" or "optional". Software has both sentences from that.
  - With Developer Mode on, such an app can be installed, and opens only once it is linked to an environment.
  - Flatport's apps carry the mark host-commands-optional=true in their metadata. For every other source the image has a list of those that need the mode; the others are explained and not blocked.
  - An app that is installed when the mode is turned off, or whose update begins to ask, stays with its data and does not open. Its page has to say that too.
  - The exact fields come from OS before it builds. Then this can be drawn.
- 2027-01-02T07:43Z blocked: Waiting for the exact fields from OS (T3202)
- 2027-01-02T07:49Z OS's exact form is here (T3202), and fits. Look and Install say NeedsDevMode, an installed app says why it does not open (no Developer Mode, or not linked), a list knows which apps to gray, and a mark tells when Developer Mode or a link has changed, so that Install comes back with Software open.
  - Next: it is drawn for the owner, in a list, in a search and on the app's page.
- 2027-01-02T07:49Z blocked: Waiting to be drawn for the owner; then for the image with OS's half (T3202)
