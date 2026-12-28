---
id: D196
title: "App permissions, the second rulings: a short list of bus names that we serve, one X server per X11 app, the per-app secret store, the appearance settings given, and switches that start by where the app comes from"
status: decided
date: 2026-12-21
decided_by: owner
supersedes: []
superseded_by: []
refined_by: [D414, D418, D443, D451]
refines: [D190, D143]
specs:
  - specs/03-app-model.md
  - specs/00-vision.md
---

# D196: App permissions, the owner's second rulings

The five points that the first rulings left ([D190](D190-app-permissions-first-rulings.md)) are answered: apps reach a short list of session services that we serve ourselves and nothing else; each X11 app gets an X server of its own; an app keeps its secrets in a store of its own, with smart cards and a synchronized keychain to come; apps may read the appearance settings; and the switches of the first-launch dialog start on or off by where the app comes from and how dangerous the permission is.

**Status:** decided on 2026-12-21 by the owner, answering task T277. Two reviews are the owner's and still to come, and one point is the coordinator's reading; each is marked.

## The decision, in the owner's words

The five points were put with the coordinator's lean for each. The owner's answer, whole:

> "P1: Yes, short list that we accept. Have me review that full list at some point. P2: One per app. P3: Per app sounds good. But yes, smart card will be needed at some point, and also we'll have an equivalent of iCloud Keychain, so we'll need to allow apps to store data there if they want. P4: Yes, let's provide apps with the info they need. I'll let you review exactly what's in it, and if anything needs further review. P5: What the switch start on will partly depend on app provenance (store, signed by us as verified, that kind of things). Dangerous permissions could start off by default."

## The rulings, point by point

Counts are of Flathub's apps as the audit counted them (3,434 apps).

| Point | What was asked | Ruling | What is left |
| --- | --- | --- | --- |
| P1 | Other bus names (D190's G2): an app talking to another program of the session. The lean: a short list that we serve ourselves (the app menu, the tray, media keys, "do not sleep", "show this file in the file manager", the portals) and nothing else. | **A short list that we accept.** An app that names anything else starts and loses that one feature. | **The owner reviews the full list** ("Have me review that full list at some point."): [Q179](../specs/open-questions.md). Until then no list is final. |
| P2 | X11 apps (G3): one X server shared by all of them, or one each. | **One per app.** By the first release, as D190 has it. | The work is in our compositor (the desktop's) and an element of ours for the X server. Not built. |
| P3 | Keys and cards (G6): keep the per-app secret store; treat smart cards as a device, later. | **The per-app secret store is kept** ("Per app sounds good."). **Smart cards will be needed** "at some point". **New: a synchronized keychain**, "an equivalent of iCloud Keychain", in which apps may store data "if they want". | What the keychain is and how an app reaches its own items in it: [Q180](../specs/open-questions.md). Smart cards have no date. |
| P4 | Portals (G11): the settings portal, which lets an app read the appearance (light or dark, the accent colour, fonts), and moving a file the app already has to the trash. | **The appearance settings are given:** "let's provide apps with the info they need". | **The coordinator reviews exactly what that portal hands out**, and brings to the owner anything that needs a ruling ("I'll let you review exactly what's in it, and if anything needs further review."): Q179. The trash: see below. |
| P5 | The first-launch dialog ([D143](D143-one-permission-dialog-at-first-launch.md)): whether each switch starts on, now that the default is "block everything". The lean: on for what the dialog shows, except sound recording. | **It depends on where the app comes from** ("store, signed by us as verified, that kind of things"), **and dangerous permissions could start off.** | Which sources there are and how each starts its switches (tracker Q142), and which permissions count as dangerous (Q141). The lean was not taken as the rule. |

**The trash (part of P4) is the coordinator's reading.** The point put two leans, both "given"; the owner's "Yes" answers the point, and the sentence that follows speaks only of information for apps. The coordinator reads the trash as given: an app can move to the trash only a file it already has. It is on the list the owner reviews (Q179), so that the reading is confirmed or corrected there.

## What it changes in earlier decisions

- **D190** left these five points open ("Asked again"); they are closed here but for the two reviews.
- **D143** said of the dialog's switches: "everything defaults to yes for now". That sentence no longer holds as a rule: a switch's starting position depends on the app's source and on the permission. Nothing was built on it. The rest of D143 stands.
- **D118** (X11 apps through an optional Xwayland that runs as a separate process) is made precise: one such process per app.

## Why

The owner gave the rulings with few reasons, and none is added. The ones in the answer: apps are given "the info they need"; a switch's start depends on provenance because sources differ in how far they are trusted (the coordinator's reading of "store, signed by us as verified"). For P2 the reason was in the question as put: X11 apps that share a server can read each other's keys and windows; one server each closes that.

## What it costs

- **About 600 of Flathub's apps name a bus outside any short list** (the audit's count) and lose that feature: settings of other desktops (about 930 manifests name them; they do nothing here), network folders through another desktop's file service (140), and a long tail of one desktop's own services.
- **Each name on the list is a service we must run and keep compatible**: the app menu (about 1,060 apps), the tray (about 490), media keys, "do not sleep", "show in the file manager". Most are the desktop's to build.
- **One X server per X11 app** costs a process for each and work in the compositor that a shared server would not need; 710 apps speak only X11.
- **A keychain that apps can write to** is a new service with a privileged store behind it; it is not designed.
- **The first-launch dialog cannot be finished** before the sources of apps and the list of dangerous permissions are defined.

## Links

- The first rulings: [D190](D190-app-permissions-first-rulings.md). The principle: [D184](D184-app-permissions-start-from-block-everything.md). The dialog: [D143](D143-one-permission-dialog-at-first-launch.md). X11: D118 in the tracker.
- The detail: [specs/03-app-model.md](../specs/03-app-model.md), section 5.
- The full short list and the trash: answered by [D451](D451-the-list-of-what-a-sandboxed-app-may-reach.md) (it was Q179).
- Open: tracker Q180 (the keychain), Q141 and Q142 (the dialog and the sources of apps). Board task T277.
