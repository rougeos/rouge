---
id: T288
title: Flatpaks bundled in the image: present at first start, not removable, across update and rollback
status: done
owner: coordinator
area: os
created: 2026-12-21
updated: 2026-12-22T14:03Z
---

## Goal

Some Flatpaks come with the installer and are installed as a step after the OS is installed; they are not part of the image and not part of OS updates.

The owner, 2026-12-21, correcting the form first written here (a read-only set inside the image): "For flatpaks: I don't think we should ship them as part of OS updates.

What I meant is more that some could ship with the base installer. (So that they can be installed as a post-install step)".

The idea it serves, as relayed by the desktop coordinator (their T244, Q212): "Could we make some flatpaks non removable maybe? (Just hidable in the UI, like on iOS), so that users can't get stuck."

To propose, with trials in a VM at our Flatpak version:
- where the installer carries them (beside the image on the installer disk, not in it) and how they are installed with no network;
- into what they are installed, given that apps are installed per account (D34) and no account exists when the installer runs;
- what an install from the registry alone (no stick) does;
- how they update afterwards (as any installed app);
- what "not removable, only hidden" can mean once they are ordinary installed apps and no longer read-only files of the image, and what the least mechanism is that keeps a person from getting stuck (for example a copy kept on the disk to install again from);
- what D184's default block means for them;
- the size added to the installer disk.

## Choice

Core apps in the image: when the image's copy of an app is as new as, or newer than, the copy in a person's account, how does the image's copy come to run?

You asked: 'Not really sure what you mean by "set aside"? Can't we just delete it? And then how would flatpak automatically launch the image version instead?'

Yes: just delete it. 'Set aside' was my poor wording for 'uninstall the account's copy and keep the app's data'. Nothing more is meant.

How Flatpak then starts the image's copy, with no change of ours: it looks for an app in the account's installation first, then in the image's. The first place that holds the app wins; no version is compared (read in its source and measured). So once the account's copy is gone, the next start is the image's copy. Measured in the trial: removing the account's copy brought the image's back, with the app's data kept.

So the two ways are:

(1) Delete at sign-in. At each sign-in, an account's copy that is not newer than the image's is uninstalled, data kept. An OS update takes a restart and a sign-in, so this always runs before an app can start. The store installs into the account only, and only something newer than the image's. No change to Flatpak.

(2) Change Flatpak so that it compares the two copies at every start and runs the newer. Nothing to delete, but it is a fourth patch of ours that changes what Flatpak means, carried against every release.

One consequence of (1): after going back to an older OS image, the copy that was deleted is not restored. The person runs the older image's copy until the store installs the newer one into the account again.

Not tried yet either way: a real update between two images with different app versions.

1. Delete the account's copy at sign-in (Recommended)
2. Change Flatpak to pick the newer copy

## Answer

- 2026-12-22T14:02Z option 1: Delete the account's copy at sign-in (Recommended)

## Done when

- [x] A VM trial at our Flatpak version: an app and its runtime carried by the installer are installed with no network and start at first sign-in
- [x] Proposed, with what was tried: where they are installed (per account or for the machine) and what that costs in disk and in D34
- [x] Proposed, with what was tried: what keeps a person from getting stuck when such an app is removed or broken
- [x] The proposal put to the desktop coordinator and, where it is a product choice, to the owner

## Log

- 2026-12-21T03:27Z Coordinator: a first answer sent to the desktop coordinator, marked as not measured: a read-only installation in the image gives 'present offline' and 'not removable' without a new mechanism;
  - open until tried: Flatpak on a read-only installation, a per-user copy older than a later image's bundled one (precedence is by installation, not version), the graphics driver extension, size against the update's free space (T262), and D184's default for bundled apps.
  - Queued for the T277 agent after the audit
- 2026-12-21T03:30Z Coordinator: the form changed by the owner the same hour: Flatpaks are not shipped in the image or with OS updates; some come with the installer and are installed as a post-install step.
  - The goal above is rewritten to that; my first answer to the desktop coordinator (a read-only installation in /usr) is withdrawn.
  - What it changes: an OS update or rollback no longer touches these apps; 'not removable' is no longer free and needs its own answer; one copy of Node is no longer given by the image's store
- 2026-12-21T03:30Z Coordinator: the owner, 2026-12-21, on the point this task must settle: 'The one thing we need to figure out is how things work when a new user is added. Where do we get these base flatpaks from.
  - Maybe we just copy from the current user.'
  - Added to what is tried: (a) from the current user:
  - only as an install that checks the publisher's signature (a pull from that user's Flatpak store used as an offline source), never a copy of files, because a person can change the files in their own folder and a plain copy would let one account plant a changed app in another;
  - (b) from a copy kept on the machine, written by the installer, which the first account needs anyway since no user exists yet, and which also serves installing again after a removal;
  - (c) from the network;
  - (d) one installation for the whole machine for these apps only, which answers new users, removal and disk at once but departs from D34 and needs a privileged updater.
  - For each: does it work offline, is it tamper-proof across accounts, how stale is what the new user gets, disk used.
  - Coordinator's lean before any trial: (b), with (a) as a later way to hand over a fresher version
- 2026-12-21T03:31Z Coordinator: the owner, 2026-12-21, widening the choice: 'The other option is to do it the iOS way and just ship all core apps as part of the system.
  - Weigh the pros and cons, get an agent to do some research, and present the decision in a task.'
  - So this task now ends in a question to the owner on this task, with the options compared: core apps as part of the system (as plain programs of the image, or as a read-only Flatpak set inside it), with the installer and installed per account, one installation for the machine, or from the network.
  - A research agent starts now; it is not the permission audit's agent, which stays on T277
- 2026-12-21T03:31Z started
- 2026-12-21T03:32Z Research agent: started; reading the vision, spec 03, os-plan, D34, D143, D155, D183, D184, D203, D204 (D203/D204 read from origin/main: the local main checkout is behind)
- 2026-12-21T03:35Z Research agent: read in the source (Flatpak 1.18.6 at our pin, ostree v2026.7 at freedesktop-sdk 26.08.6's pin), not run: Flatpak's sideload pull into a user installation passes a file:// URL to ostree with neither gpg-verify nor the untrusted flag;
  - ostree then reads no GPG setting for a file:// source and imports objects as trusted (no checksum check).
  - So 'install from the current user's store, signature checked' is NOT what stock sideloading does; it needs our own pull (ostree's --untrusted with GPG on) or a source that is already verified.
  - To confirm with a trial. Also read: 'flatpak preinstall' (preinstall.d) is in 1.18.6 and works per installation, --user included, with --sideload-repo
- 2026-12-21T03:38Z Research agent: measured from Flathub's API: Freedesktop Platform 26.08 is 283 MB to download, 724 MB installed; its GL.default extension 151 MB / 470 MB.
  - A store shipped as a Flatpak (Bazaar on Flathub) asks for org.freedesktop.Flatpak and /var/lib/flatpak, which F8 measured as a full way out of the sandbox: a store cannot be meaningfully sandboxed.
  - Read: bootc 1.17.6 has soft reboots, but on the composefs backend only to a deployment that can take one. Writing the comparison now
- 2026-12-21T03:41Z Research agent: draft written (gitignored build/core-apps/decision.md): options A to E compared on the ten questions;
  - leaning to a mix (the store in the image with Settings and Files; the other core apps Flatpaks preinstalled per account at first sign-in, an installer copy as a second stage).
  - Waiting on the research on Linux distributions to finish section 4
- 2026-12-21T03:45Z Research agent: finished. build/core-apps/decision.md (gitignored; about 40 KB).
  - Recommendation, for the owner to decide: the store in the image with Settings and Files (it cannot be usefully sandboxed: it must install code; it is the way back for the rest; it costs about a third of a MB on the framework already there);
  - every other core app an ordinary Flatpak installed per account at first sign-in by Flatpak's preinstall list, from the network or offline from a copy the installer leaves on disk,
  - through a verifying install step of ours (stock sideloading checks neither signature nor checksums, read in the source, not run).
  - Second best: the store a Flatpak too, with Settings able to reinstall it. Research: every distribution that installed from the network at first start reported failures;
  - Bluefin moved its apps onto the installer for that; the common form elsewhere is machine-wide preinstall, nobody does it per account.
  - Six trials named in section 5, none started
- 2026-12-21T03:47Z asked: Where do our core apps live? Researched (build/core-apps/decision.md: five forms compared on ten questions, and what iOS, macOS, Android, ChromeOS, Windows and nine Linux systems do).
  - Already decided and not reopened: the desktop's pieces, Settings and Files are in the image (D203).
  - The choice is for the store and for the other apps of ours (browser, Mail and Calendar, Messages, Photos, Notes, video player, passwords).
  - What decides it: (1) An app in the image is not sandboxed, so by D203's own condition it must not handle content from outside in its own process;
  - that rules out the browser, Mail, Messages, Photos and the video player unless we build a sandbox for them. So 'the iOS way for everything' really fits only apps like the store.
  - (2) An app in the image gets a fix only with an OS release and a restart (about 62 MiB to download for one small change, measured); a browser needs security fixes within days.
  - (3) A store cannot be usefully sandboxed anyway, because it must install code, and it is the way back for everything else: in the image it cannot be removed or broken by its own update, and it adds a third of a megabyte.
  - (4) Your idea of copying from the current user: as read in Flatpak's source and not yet run, an install from a local copy checks neither the publisher's signature nor the content, so it is unsafe as it stands;
  - a copy kept by the system plus a checking step of ours gives the same result, and it is what Windows does (a staged copy each new account installs from).
  - (5) Everyone who installed core apps from the network at first start reported failures and moved them onto the installer (Bluefin, elementary, Aeon, Vanilla);
  - your installer idea is where they landed, though they install for the whole machine and we would be the first to do it per account.
  - (6) Read-only Flatpaks inside the image (Android's form) would add about 0.5 GB to every image, half the free-space margin updates have left on a small disk, and put Flatpaks in OS updates, which you turned down.
  - My lean is the first option: nothing needs to be 'not removable' except the store, which brings anything else back.
  - The rule for a future app: in the image only if a person cannot use or repair the machine offline without it, it handles no outside content itself, and it can wait for OS releases.
  - Which one? (1: The mix: the store in the image beside Settings and Files; every other core app an ordinary Flatpak installed into each account at first sign-in, from the network or, offline, from a copy the installer leaves on the disk (built second); 2: All Flatpaks, the store too, updated on their own; Settings can reinstall the store from the kept copy or the network; 3: The iOS way for all core apps: in the image as plain programs, with a sandbox of our own to build for the ones that handle outside content; 4: Read-only Flatpaks inside the image (Android's form), a newer copy per account taking over)
- 2026-12-21T03:47Z Coordinator: read the research document's choice, comparison, recommendation and survey whole.
  - Put to the owner on this task with four options; lean: the mix (the store in the image, the rest as per-account Flatpaks from the network or a kept copy).
  - Not run yet and needed before building whichever form has a kept copy: whether a stock install from a local copy really skips the signature and content checks (read in the source only), and whether Flatpak's preinstall list behaves per account.
  - Both wait for the owner's choice and for memory on the Mac (four test VMs running)
- 2026-12-21T04:50Z answered: Maybe we start as part of the image at first, on launch it picks the most recent (either from the flatpak store, or from the update), this way we can guarantee a baseline version after an OS update.
  - It also simplifies new user creation (uses the flatpak version by default, until it gets out of band updates). We might need to increase the size of the default partition for more flexibility.
  - The last remaining decision remains whether the store is a flatpak or not. Advantage is out of band updates without a restart, downside is that it will need more permissions.
  - If it's easy to give a given flatpak (signed) more permissions, then I'd lean towards that.
- 2026-12-21T04:52Z Coordinator: the owner's answer recorded as D191, a direction with two trials before anything is built: our core apps are Flatpaks inside the image, in an installation nobody can write to; an app may be updated on its own into the account, and the newer copy runs; the store is one of them if one signed Flatpak can safely be given more permissions
  - it is the fourth option (Android's form), which I had leaned against for two reasons: the space it takes from updates (the owner: the reserve may grow) and the store having to be always there (in this form the image's copy of the store always is, so my objection falls)
  - 'the most recent runs' is ours to build: Flatpak chooses the account's copy whatever its version
  - there is no separate partition to enlarge: system and accounts share one, so what grows is the system's reserve (D155) and the smallest disk the installer accepts; numbers from trial 1, which also feeds T262
  - trial 1 (the image with the read-only installation: sizes, a new account offline, newer and older copies in the account, removal, rollback) and trial 2 (the store's permission, after the ceiling of T277 exists) are not started: the Mac has 7.6 GB of memory free with three test VMs running, so trial 1 starts when one of them ends
- 2026-12-21T04:57Z Coordinator: a correction of mine.
  - I told the owner that a 24 GiB disk would no longer be enough; that was wrong on two counts. 24 GiB is only the size of the virtual disk in our tests, not a size anyone has.
  - And the limit is not the disk's size:
  - with someone signed in, an update's room is the system's reserve, the smaller of 4 GiB and an eighth of the disk, so 4 GiB on every disk of 32 GiB or more;
  - the image with the core apps' runtime would be about 2.4 GiB compressed and still fits, on the test disk too (2.87 GiB free).
  - I had set the size on disk (1.4 GB) against a rule that counts the compressed size. T262 removes the limit. D191 and Q176 corrected.
  - The owner's question now is the installer's size: 1.7 GB to download today (x86_64, strongest compression, measured), about 2.2 GB with the runtime and framework (estimated)
- 2026-12-21T04:57Z Coordinator: the owner on the installer's estimated size with the core apps' runtime and framework: '2.2 isn't too bad.' So the size is not an objection to D191; the trial still measures it
- 2026-12-21T23:33Z Trial 1 agent: started. Reading D191, spec 03, D184/D190/D196, the ceiling doc; Flatpak 1.18.6 with our three patches checked out for reading (gitignored build/core-apps-trial/).
- 2026-12-21T23:38Z Coordinator: a point for the image side when Flatpak apps arrive, from the desktop coordinator (D218): the image will carry a cursor theme of our own, and it must be visible inside app containers, or a container's own theme wins and those apps show its cursors. Not part of trial 1; to place with the work that builds core apps into the image
- 2026-12-21T23:46Z Trial 1 agent: the first VM disk build collided with another agent's build of the same CI run (the tool's work folder is per run); about 15 min lost. Started again alone.
- 2026-12-22T00:26Z Trial 1 agent: A, measured in an aarch64 VM of main's dev image with no network (default routes removed, outgoing connections refused by nftables):
  - a read-only installation (an erofs image mounted read-only under /usr/share/rouge/flatpak/core, declared in /etc/flatpak/installations.d) holding the Freedesktop 26.08 runtime, its GL extension, two Flathub apps and a test app.
  - As the dev account: list, info, run all work; run takes about 1.4 s; nothing is written to the installation or to the account but the app's own data folder.
  - Removing an image app as the account fails cleanly (our polkit rule: system operation not allowed for user).
  - The ceiling caps an image app exactly as an account app (the test app asks for the session bus, host files and all devices, and gets network, wayland, dri and ~/user).
- 2026-12-22T00:35Z Trial 1 agent: C, measured: with a copy of an image app in the account, the account's copy runs whatever its version.
  - Mousepad from Flathub, image copy of Dec 13: an account copy of Dec 16 runs, and an account copy of Nov 23 runs too.
  - Source at 1.18.6: flatpak-builtins-run.c moves the user installation to the front (around line 242), then the first installation holding the ref wins (flatpak-dir-utils.c, flatpak_find_deploy_for_ref_in). No version is compared anywhere.
  - D, measured: flatpak update as the person, with an app only in the image and a newer one on Flathub, tries to update the image's installation in place through the system helper, is refused by our polkit rule, and exits 1; it does not install into the account. flatpak install --user of the same app works and reuses the image's runtime (13 MB in the account).
- 2026-12-22T00:37Z Trial 1 agent: E, measured by swapping the read-only installation under two signed-in accounts (old set: runtime 25.08; new set: runtime 26.08 only), and back:
  - a running image app kept running across the swap (the old filesystem stays until it exits);
  - an account with no copies follows the image both ways;
  - an account copy built on 25.08 stops starting on the new set ('runtime/org.freedesktop.Platform/aarch64/25.08 not installed'): Flatpak does not fall back to the image's copy;
  - on rollback it starts again; the app's data folder is untouched throughout.
  - D: removing the account's copy brings the image's copy back at once, data kept.
- 2026-12-22T00:45Z Trial 1 agent: F, measured (aarch64): Flathub's runtime 26.08 is 99.8% byte-identical to files already in our image (766 of 767 MB) and its GL extension 100% (461 MB): both are freedesktop-sdk 26.08.6.
  - The image's content store keeps one copy per content, so on disk the runtime, GL and two small apps add about 50 MiB (about 950 MiB with a runtime of another release: 25.08 shares 15%).
  - Download: the installation's layer is about 380 MiB gzip, fetched only when it changes. Installation on disk 1,153 MiB; as erofs lzma 307 MiB, squashfs xz 281 MiB.
  - G: an app drawing with GL (es2gears, Mesa 26.2.8 llvmpipe) started from the read-only installation under our compositor. Nvidia read only.
  - H: Flatpak reads no overrides from the installation they concern; the ceiling applies to both copies alike.
  - Surprise: an image app runs on the account's copy of the runtime when the account has one: precedence is per piece (app, runtime, each extension), the account's first.
  - Report (gitignored): build/core-apps-trial/report.md. Finished; VM stopped.
- 2026-12-22T00:46Z asked: The first trial is done, and your direction holds: core apps as Flatpaks inside the image work at our Flatpak version. What it showed: - A new account with no network has the apps at once, and nobody can remove or change the image's copies. - The image grows by about 50 MiB, not 1.4 GB, if the apps' runtime is built from the same freedesktop-sdk release as the base (99.8 % of its files are then already in the image). The installer grows by an estimated 20 to 50 MiB. - An app update goes into the account; removing it brings the image's copy back, data kept. - An OS update and a rollback: apps follow the image both ways. The one thing that does not come by itself is 'the newer copy runs'. Flatpak always runs the account's copy when there is one, even an older one, and does the same for the runtime under an app. Two ways to make your rule true: (1) A sweep at sign-in: an account's copy that is not newer than the image's is set aside (its data kept), and the store installs only into the account and only something newer. No change to Flatpak. An OS update takes a restart and a sign-in, so the sweep always runs before an app can start. (2) A change to Flatpak itself: it picks the newest copy at every start. Nothing to sweep, but it is a fourth patch of ours that changes what Flatpak means, to carry against every release. Not tried yet: a real update between two built images, Nvidia, and the store's permission (the second trial). Which way? (1: The sweep at sign-in, with the store's rule; 2: Change Flatpak to pick the newest at every start; 3: Hold: I want to see the second trial first)
- 2026-12-22T13:13Z answered: Not really sure what you mean by "set aside"? Can't we just delete it? And then how would flatpak automatically launch the image version instead?
- 2026-12-22T13:13Z asked: Core apps in the image: when the image's copy of an app is as new as, or newer than, the copy in a person's account, how does the image's copy come to run? You asked: 'Not really sure what you mean by "set aside"? Can't we just delete it? And then how would flatpak automatically launch the image version instead?' Yes: just delete it. 'Set aside' was my poor wording for 'uninstall the account's copy and keep the app's data'. Nothing more is meant. How Flatpak then starts the image's copy, with no change of ours: it looks for an app in the account's installation first, then in the image's. The first place that holds the app wins; no version is compared (read in its source and measured). So once the account's copy is gone, the next start is the image's copy. Measured in the trial: removing the account's copy brought the image's back, with the app's data kept. So the two ways are: (1) Delete at sign-in. At each sign-in, an account's copy that is not newer than the image's is uninstalled, data kept. An OS update takes a restart and a sign-in, so this always runs before an app can start. The store installs into the account only, and only something newer than the image's. No change to Flatpak. (2) Change Flatpak so that it compares the two copies at every start and runs the newer. Nothing to delete, but it is a fourth patch of ours that changes what Flatpak means, carried against every release. One consequence of (1): after going back to an older OS image, the copy that was deleted is not restored. The person runs the older image's copy until the store installs the newer one into the account again. Not tried yet either way: a real update between two images with different app versions. (1: Delete the account's copy at sign-in (Recommended); 2: Change Flatpak to pick the newer copy)
- 2026-12-22T14:02Z answered: option 1 (Delete the account's copy at sign-in (Recommended))
- 2026-12-22T14:03Z Coordinator: the owner's answer read here ('option 1: Delete the account's copy at sign-in'), recorded as D403, which refines D191; spec 03 and Q176 say the same. Building it is T515, queued behind a first app of ours that exists as a Flatpak. This task's own items: the trial, the two proposals and the questions to the owner are done; the second trial of D191 (the store's permission, Q212) stays open and is not part of this task's items
- 2026-12-22T14:03Z checked: A VM trial at our Flatpak version: an app and its runtime carried by the installer are installed with no network and start at first sign-in
- 2026-12-22T14:03Z checked: Proposed, with what was tried: where they are installed (per account or for the machine) and what that costs in disk and in D34
- 2026-12-22T14:03Z checked: Proposed, with what was tried: what keeps a person from getting stuck when such an app is removed or broken
- 2026-12-22T14:03Z checked: The proposal put to the desktop coordinator and, where it is a product choice, to the owner
- 2026-12-22T14:03Z Coordinator: closed. What is left of D191 has its own tasks: building the installation and the sign-in step (T515), and the store's permission trial (T516)
- 2026-12-22T14:03Z done
