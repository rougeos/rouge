---
id: T3201
title: Software: an app that needs Developer Mode is grayed out and says why
status: in-progress
owner: apps-coordinator
area: apps
created: 2027-01-02
updated: 2027-01-02T09:57Z
blocked: Waiting for the owner's word on the design, then for image 49 with OS's half (T3202)
waiting: the owner
parent: T2980
preview: canvas kit/t3201-needs-developer-mode: Apps/Software/Developer Mode/From a search to the page; Apps/Software/Developer Mode/An app that needs it, mode off; Apps/Software/Developer Mode/The same app, mode on; Apps/Software/Developer Mode/An app that works without it
---

## Goal

Show in Software which apps cannot be used without Developer Mode, and why.

Some apps ask to run commands on the computer itself. Rouge refuses that, and with Developer Mode an app's commands run in a dev environment instead. About 25 apps are useless without it.

The owner, 2027-01-02, on T2980: "option 2: Block the 25 that are useless without it until they are linked, explain for the rest; I think we should add a flatpak attribute that flatport can add to mark as app as \"I know it requires spawn, but it can still work without\". In that case, we allow install. In the other case, we grey out the app in the store, and in explain that it cannot be installed without dev mode."

What it waits for:

- The apps service says it with its answer about an install, as a reason of its own (T2980, OS). Software shows that answer and never decides it.
- Flatport's mark, in the app's metadata and in the catalog.

It is drawn for the owner first. The page of an app is being rethought (T3124), so this is a state of that page and of the lists, not a card of its own.

## Thread

- 2027-01-02T07:55Z agent, iteration 1: Apps that need Developer Mode are gray in Software, and their page says why.
  - Search shows Shellfold, a made-up terminal, in gray with the words Needs Developer Mode. Press it: its page says why, and has Open Settings in place of Install.
  - Turn on developerMode in the row of controls above the window: the gray goes and Install is back.
  - Turn off administrator to see what another person reads: that an administrator can turn it on.
  - Set shellfold to installed, with the mode on and off, to see what the page of an installed app says.
  - The last entry, Lathe, is an app that works without: it can be installed, with one sentence that some features may not work.
  - The apps are samples, and Open Settings does nothing here yet. The page around it is the one of today; its larger rethink is apart from this.
  - Are the gray and the sentences right?
- 2027-01-02T09:57Z agent: This preview would have opened empty, because of a wrong name I had given it. It is repaired; nothing in the design changed.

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
- 2027-01-02T07:51Z started
- 2027-01-02T07:51Z OS took both points (T3202).
  - The system's app list will say whether Developer Mode is on. So Software can gray an app and say why also with no connection, when it cannot ask about the app itself.
  - Where several reasons hold, the order is fixed: reserved, already installed, from another source, needs Developer Mode, no runtime.
- 2027-01-02T07:54Z First design drawn over sample data on branch kit/t3201-needs-developer-mode, four canvas entries under Apps/Software/Developer Mode.
  - Looked at as stills in light, dark and the smallest window. Types pass, Software's tests 375 of 375, component checks 17 of 17. Nothing is wired to the service; no preview posted yet, the coordinator looks first.
  - Found: Settings has no page link for Account, so Open Settings cannot go to Developer Mode yet; Software also needs to be told whether the account is an administrator.
- 2027-01-02T07:55Z preview: canvas kit/t3201-needs-developer-mode: Apps/Software/Developer Mode
- 2027-01-02T07:55Z blocked: Waiting for the owner's word on the design, then for the image with OS's half (T3202)
- 2027-01-02T07:55Z The first design is with the owner: kit/t3201-needs-developer-mode at 221ba5f98d, over sample apps. Nothing is wired.
  - The coordinator looked at the search, the Library and every state of the page, in light and dark between them, and repaired one sentence that contradicted itself.
  - Types pass. Software's 375 tests passed before that one sentence was changed.
  - For the wiring: a link to the Account page of Settings is missing in the framework. Whether the person is an administrator comes from the account service, as in Settings.
  - Not tried: a colorful icon in gray (it is drawn paler, not without color), a real pointer, a screen reader. Discover's tiles are not grayed yet.
- 2027-01-02T07:58Z The link to the Account page of Settings is being added by Kit with T3203, and Settings follows it in the same change. So Open Settings will lead to the switch of Developer Mode.
- 2027-01-02T08:46Z OS's half is written and comes with image 49 (T3202), which waits until Flatport has published its marks.
  - "Optional" is also said for an app of another source that asks and is not on the image's list, not only for one that is marked. So the sentence that some features may not work stands on those pages too.
  - For the wiring: an app that works without can be linked to an environment as well, and its commands then run there. The sentence should go away then; whether Software can tell is to be asked when OS's commit is here.
- 2027-01-02T08:46Z blocked: Waiting for the owner's word on the design, then for image 49 with OS's half (T3202)
- 2027-01-02T08:47Z Settled with OS: whether an app that works without is linked already is not told in image 49. It comes just after, as linked on App (left out: not known). Until then the sentence that some features may not work stands for those apps too.
- 2027-01-02T09:57Z preview: canvas kit/t3201-needs-developer-mode: Apps/Software/Developer Mode/From a search to the page; Apps/Software/Developer Mode/An app that needs it, mode off; Apps/Software/Developer Mode/The same app, mode on; Apps/Software/Developer Mode/An app that works without it
- 2027-01-02T09:57Z The preview named its group and no entry, and would have opened empty. It names the four entries now; each is found and drawn off-screen.
