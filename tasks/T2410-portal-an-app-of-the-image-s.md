---
id: T2410
title: Portal: an app of the image's installation has a known right to save
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-28
updated: 2026-12-28T20:27Z
parent: T2404
---

## Goal

The portal asks `flatpak info --file-access` whether an app can write in the person's folder without being given it (`desktop/portal/src/dialogs/entry.rs`).

That question does not look in the image's own installation, so for an app there the answer is unknown.

The smallest repair: for an app whose entry is in the image's installation, read `filesystems=` in the `[Context]` of its own metadata, at `/usr/share/rouge/flatpak/core/app/<id>/current/active/metadata`, in place of the question.

To weigh when doing it: what a person or the computer overrode for that app is not in that file.

## Done when

- [ ] For an app of the image's installation, the portal says whether it can write in the person's folder, not that it is unknown
- [ ] A unit test on a made-up installation: an app with the person's folder, and one without

## Log

- 2026-12-28T15:02Z Held, on the OS coordinator's word (2026-12-28T15:02Z): once the image names the folder in /etc/flatpak/installations.d/rouge.conf (on base/core-apps), `flatpak info` looks there too, so the repair may not be needed. OS adds `flatpak info com.rougeos.TestSample` to the image's check and will say how it went.
- 2026-12-28T20:27Z Measured on the image, as a signed-in person, for the sample app that comes with the image: flatpak info --file-access answers "hidden" with exit 0, for the person's folder and for one inside it. Not asked yet: a folder that the app's rights do open, and ARM.
- 2026-12-28T20:27Z Answered on the image (x86_64 TEST, run 52366986088): the sample from the image's installation, as the signed-in person: flatpak info --file-access says hidden, exit 0, for Home and a folder in it. Sent to Apps and Kit. Not asked: a folder the rights open (there is none), arm64, the dialog itself.
