---
id: D191
title: Our core apps start in the image as Flatpaks; the newer of the image's copy and an account's own copy is the one that runs
status: decided
date: 2026-12-21
decided_by: owner
supersedes: []
superseded_by: []
refined_by: [D402, D403, D410]
refines: [D34, D203]
specs:
  - specs/03-app-model.md
---

# D191: Our core apps start in the image as Flatpaks

Our core apps are Flatpaks that ship inside the OS image, so that every machine and every new account has a known version of each without a network. An app may also be updated on its own, between OS releases, into the account; when it starts, the newer of the two copies runs. The store is to be one of these Flatpaks too, if giving one signed Flatpak more permissions than others proves easy.

**Status:** decided on 2026-12-21 by the owner, answering task T288, as a direction: the owner's first word is "Maybe", and two trials stand between it and anything built. It replaces the owner's sentence of earlier the same day that these Flatpaks ship with the installer and not in the image (recorded in [D203](D203-how-our-apps-are-built-and-delivered.md)).

## The decision, in the owner's words

> "Maybe we start as part of the image at first, on launch it picks the most recent (either from the flatpak store, or from the update), this way we can guarantee a baseline version after an OS update. It also simplifies new user creation (uses the flatpak version by default, until it gets out of band updates). We might need to increase the size of the default partition for more flexibility. The last remaining decision remains whether the store is a flatpak or not. Advantage is out of band updates without a restart, downside is that it will need more permissions. If it's easy to give a given flatpak (signed) more permissions, then I'd lean towards that."

## Context

The desktop's own pieces, Settings and Files are in the image as plain programs (D203). The question was where the other apps of ours live: the store, a browser, mail and calendar, messages, photos, notes, a video player, passwords. The owner's wishes, gathered over the day: present at first start without a network; a person cannot get stuck by removing one ("just hidable in the UI, like on iOS"); updates of an app not tied to OS updates; a new account gets them simply.

## Options considered

Five forms were compared on ten questions, with what iOS, macOS, Android, ChromeOS, Windows and nine Linux systems do (the comparison is working material of task T288). Four were put to the owner:

1. **A mix:** the store in the image as a plain program, the other apps ordinary Flatpaks installed into each account at first sign-in, from the network or from a copy the installer leaves on the disk. The coordinator's lean.
2. **All Flatpaks per account,** the store too.
3. **The iOS way:** every core app a plain program in the image.
4. **Read-only Flatpaks inside the image,** a newer copy in the account taking over. Android's form: a factory copy that cannot be removed, updates beside it, and "uninstall updates" returning to the factory copy.

The owner chose the fourth, with a rule of his own: the most recent copy runs.

## Why this option

The owner's reasons, from the answer: "we can guarantee a baseline version after an OS update", and "it also simplifies new user creation". For the store as a Flatpak: "out of band updates without a restart".

Two things the coordinator had held against this form, and what became of them:

- *It puts Flatpaks in OS updates and spends the free space that updates need.* The owner answers the second himself: "We might need to increase the size of the default partition". The first is accepted with the form.
- *A store must never be missing, so it belongs in the image as a plain program.* In this form the image's copy of every core app is always there, the store's included, whatever happens to the account's copy. The objection falls.

## What follows from it

- **The image carries a Flatpak installation that nobody can write to:** the runtime, its graphics extension, our framework and the core apps. It is part of the image, so it is verified like every other file of the OS (D102), it follows OS updates and rollbacks, and a new account uses it at once.
- **This refines D34,** which gave each account its own installation and shared nothing between accounts: accounts now share what the image carries. What an account installs or updates itself stays in the account.
- **"The most recent runs" is a rule we have to build.** Flatpak chooses by where a copy is installed, the account's first, and not by version; so after an OS update that brings a newer copy than the account's, the account's older copy would hide it. Something of ours must remove or skip the older copy.
- **"Not removable, only hidden"** is then true of the image's copy by construction: removing an app can only remove the account's update of it.
- **The room an update needs.** An update is refused unless the whole compressed image fits in free space, and with someone signed in the free space is the system's reserve: the smaller of 4 GiB and an eighth of the disk (D155), so 4 GiB on any disk of 32 GiB or more, whatever its size. The image is about 1.9 GiB compressed today; the runtime, its graphics extension and the framework add about 0.5 GB compressed by Flathub's published sizes (not measured in an image of ours). That still fits. The limit is the fixed reserve, not the size of the disk, and it is removed by having the update ask the account service for the room it needs (task T262), which is planned before this. The coordinator first told the owner that a 24 GiB disk "would no longer be enough": that was wrong. 24 GiB is only the size of the virtual disk in our tests, and by these numbers the update still fits there (2.87 GiB free against about 2.4 needed).
- **The installer grows by the same amount.** The installer disk of the TEST/dev image is 1.7 GB to download at the strongest compression (x86_64, measured) and is written to a stick of 16 GB. With the core apps' runtime and framework it would be about 2.2 GB (estimated), before the apps themselves, of which a browser is the only large one and is not designed.

## The store

The owner leans to a Flatpak "if it's easy to give a given flatpak (signed) more permissions". The coordinator's answer, before any trial: the mechanism that will hold "blocked unless allowed" ([D184](D184-app-permissions-start-from-block-everything.md), in work) is a list in the image of the most each app may get, so one more entry for one app is easy, and for an app that ships in the image the entry and the app are sealed together. Two cautions:

- What a store needs is the largest permission there is: writing where apps are installed. A sandbox around it protects little; what protects is that only the copy signed by us has the permission.
- An update of the store that arrives on its own lands in the account, where the person's own programs can write. The permission must follow only a copy that still verifies against our key.

Whether that holds is the second trial. Until it does, the store's form is not decided.

## What it costs

- Every image and every OS update carries the core apps and their runtime: a larger image, and a runtime update of some hundreds of megabytes fetched whole where Flatpak would have fetched a difference.
- A larger installer to download, by about 0.5 GB before the apps themselves.
- A rule and a mechanism of our own for "the most recent runs", on top of Flatpak.
- Two copies of Node for as long as the image's own pieces are written in TSX (D203): one for them, one in the framework. That identical files are stored once is believed of the image's store and not checked.

## Trials before anything is built

1. An image with a read-only installation holding the runtime, its graphics extension, the framework and a stand-in app: its compressed size and size on disk, and the installer's; free space before an update; that a new account runs the app with no network; that a newer copy in the account takes over; that an older copy in the account is set aside after an OS update; that removing the account's copy brings the image's back; an OS rollback.
2. The store as a Flatpak: that one signed app can be given the installation's write access and no other app can, that it installs, updates and removes another app from inside its sandbox, and what happens to the permission when its own copy in the account is changed by hand.

## Trial 1, done on 2026-12-22 (task T288)

Run in an aarch64 VM of the dev image, with a read-only file system standing in for "inside the image", holding the Freedesktop 26.08 runtime, its graphics extension and three apps, and with the network off.

- **The read-only installation works** at our Flatpak version: apps are listed and start as a person with no network, nothing is written to the installation, and a person cannot remove or change what it holds.
- **A new account, offline, has the apps at once.** The first start of a text editor took 263 ms.
- **"The newer copy runs" does not come by itself.** Flatpak runs the account's copy whenever there is one, newer or older, and decides the same way, separately, for the app's runtime and for its graphics extension (read in the source at 1.18.6 and seen in every case tried). So an account can hold back an app, and the runtime under an image's app. An account's app built on a runtime the image no longer carries stops starting.
- **Updating and removing:** an update of an image's app goes into the account and reuses the image's runtime. Removing the account's copy brings the image's back, data kept. Flatpak's plain update command fails on an image's app unless the image installation's remotes are switched off, which they would be.
- **An OS update and a rollback** (a swap of the read-only set under signed-in accounts): apps follow the image both ways and their data is untouched.
- **Graphics:** an app drew with the image's Mesa from the read-only installation under our compositor. Nvidia was read, not tried: the image would carry the matching extension, about 1 GB installed by Flathub's build.
- **Permissions:** the ceiling ([D190](D190-app-permissions-first-rulings.md)) caps an image's app exactly as an account's.

**Sizes, measured.** The Flathub runtime and its graphics extension are 99.8 % and 100 % identical, byte for byte, to files already in our image, because both are built from the same freedesktop-sdk release. The image keeps one copy of identical files. So the image would grow by about 50 MiB on disk, not by the 1.4 GB estimated above, as long as the runtime and the base are the same release (a runtime of another release shares 15 % and costs about 950 MiB). That argues for building the runtime from our own pin of freedesktop-sdk, which keeps the two identical by construction. Estimated from it, not built: the installer grows by 20 to 50 MiB; an OS update carries nothing more when the runtime has not changed, about 380 MiB when it has.

**What "the newer copy runs" needs from us** (not built; the owner chose the first on 2026-12-22, recorded in [D403](D403-older-account-copy-deleted-at-sign-in.md)):

1. A sweep at sign-in that sets aside an account's copy of an app, a runtime or an extension when it is not newer than the image's, with a rule in the store that it installs only into the account and only something newer than the image's. No change to Flatpak. The coordinator's lean.
2. A fourth patch to Flatpak that picks the newest copy at every start. Nothing stored and every way of starting covered, at the cost of a change of meaning carried against every Flatpak release.

**Not tried:** a real update between two images that contain the installation (a mount was swapped instead), a first start from a login screen, Nvidia, and the content store's sharing on a built image (its structure was read; no image was built with the installation). Trial 2, the store's permission, is not started.

## Links

- The apps and their framework: [D203](D203-how-our-apps-are-built-and-delivered.md). Per-account installations: D34 in the tracker. Verified system files: D102. The reserve: D155.
- Permissions: [D184](D184-app-permissions-start-from-block-everything.md), [D190](D190-app-permissions-first-rulings.md).
- The detail: [specs/03-app-model.md](../specs/03-app-model.md), section 4. Open: tracker Q176. Board task T288.
