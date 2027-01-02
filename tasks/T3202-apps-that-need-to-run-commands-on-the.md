---
id: T3202
title: Apps that need to run commands on the computer: refused without Developer Mode, opened only when linked
status: in-progress
owner: os-coordinator
area: os
created: 2027-01-02
updated: 2027-01-02T07:51Z
parent: T2980
---

## Goal

The system's half of D585. The owner, 2027-01-02: "I think we should add a flatpak attribute that flatport can add to mark as app as "I know it requires spawn, but it can still work without". In that case, we allow install. In the other case, we grey out the app in the store, and in explain that it cannot be installed without dev mode."

- The apps service reads the mark `host-commands-optional=true` in `[X-Sandbox-Permissions]`, and a list in the image for sources whose packages do not carry it. It begins with the 25 apps that T2980 found.
- `Offer` gives a reason of its own, and `Install` is refused, while the account has no Developer Mode.
- Our Flatpak does not start such an app that is not linked, whatever starts it. The desktop can tell this from other faults and asks for the link.
- An app that is installed already stays, with its data.

## Done when

- [ ] On an image: an unmarked Flatport app that asks is refused without Developer Mode with its own reason, and a marked one is installed and opens
- [ ] With Developer Mode on, one that needs it is installed, does not open before it is linked, and opens after, from the Dock, a file and the command line
- [ ] The 25 of Flathub are refused and every other app of Flathub is not
- [ ] An app that comes under the rule later keeps its data and says why it does not open
- [ ] Read by both outside readers, and the specs say what is built

## Log

- 2027-01-02T07:51Z The form is settled with Apps, the desktop and Flatport: a start that needs a link waits for the person's answer and then goes on by itself, as at an app's first start. Building has begun.
- 2027-01-02T07:51Z started
- 2027-01-02T07:51Z System half started on base/host-commands: the image's list, the apps and permissions services, and our Flatpak.
