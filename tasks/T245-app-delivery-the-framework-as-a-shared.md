---
id: T245
title: App delivery: the framework as a shared Flatpak piece and a signed source for first-party apps
status: in-progress
owner: coordinator
area: os
created: 2026-12-19
updated: 2026-12-22T04:26Z
blocked: waiting for the owner's answer
waiting: the owner
---

## Goal

First-party apps are delivered as small Flatpaks on one shared copy of the app framework (Node, the native module, fonts), from a signed source of ours: the OS side of the desktop's packaging proposal (kit task T244)

## Choice

How first-party apps reach a machine, and how the framework is shared between them. An agent built and measured three forms offline in a VM; nothing is published or in the image. Two choices, and a third that is only yours.

A. How apps share the framework (121 MB on disk, 49 MB to download):
(1) The stock Freedesktop Platform, and the framework as one Flatpak extension every app of ours declares. My lean. A framework update between OS releases costs an account 49 MB at worst and 1.3 MB as a delta; the platform's security fixes stay freedesktop-sdk's; Flathub apps share the same platform.
(2) One runtime of ours (platform and framework together). One trust root and no Flathub, but we publish the whole platform (about 351 MB per architecture per release), and with the platform in the image (D191) a framework update costs each account 262 MB and 822 MB of disk.
(3) The framework bundled into each app. Least to build; a Node or renderer fix becomes a release of every app.

B. Where they come from: with any of the three, my lean is a signed repository served as plain files from the CDN, its public key in the image. It was installed from and updated in the trial, and refused six kinds of tampering. The alternative, the container registry we already use, checks content but its index is unsigned and it cannot refuse an older version. Say if you want the registry instead.

C. Only yours, before anything is published: where the signing key's private half lives. A workflow secret (simple; anyone who can change a workflow on main can sign), a protected environment that you approve at each publish, or a hardware token with signing done by hand. No real key is made until you say.

Until the image carries the platform (D191), accounts would fetch it from Flathub, whose key the image already trusts. Say if that is not acceptable.

1. A1 and B as leaned; I answer C separately
2. A2: one runtime of ours
3. A3: bundled in each app
4. I answer point by point

## Done when

- [ ] The form is chosen from a comparison with measurements: a whole Flatpak runtime of ours built from our freedesktop-sdk pin, against the framework as a shared Flatpak extension over the stock platform;
  - sizes, who carries the platform's security updates, the graphics extensions on Nvidia and on a hardware variant
- [ ] Where it is served from (an OCI remote on our registry or an ostree repository), how it is signed and with which key, and how an installed machine trusts it: proposed to the owner, with the name
- [ ] Built by BuildStream from the same Node element as the image, published by the workflow, and an app installed per user from it starts in the session

## Log

- 2026-12-22T03:24Z started
- 2026-12-22T03:25Z Coordinator: started, stage 1 only, with an agent: a proposal with measurements for the owner on the shared framework's form and on the source and its trust, ending in one app installed per user from a throwaway-signed local source in a VM, with the refusals seen. Nothing is published, no real key is made, nothing goes into the image or a workflow before the owner has chosen.
  - Why now: an apps coordinator exists since 2026-12-21 and relays the owner's sentence that most apps ship as their own signed Flatpak from our registry; this is what unblocks it. The first app does not wait for it: it runs from the image's copy on the dev image.
  - From the apps side's research (T388): the image's offline workspace resolver refuses patterns on purpose; nothing is broken while the framework lists each folder, and the desktop's coordinator is asked to say before a pattern is pinned
- 2026-12-22T03:26Z started
- 2026-12-22T03:26Z Stage 1 agent: started the proposal with measurements (form of the shared framework; source and trust).
  - Reading D191, D203, trial 1's report, the desktop's packaging proposal; Flatpak 1.18.6 and ostree v2026.7 sources already checked out for reading.
- 2026-12-22T03:27Z Coordinator: the owner, 2026-12-21, to the OS coordinator: 'As you've seen, I've added a new apps-coordinator agent. They will start working on actually implementing apps. Occasionally, they'll need to coordinate with you to fix/expand os features, or expose new features (especially as we get to the settings app, and the store app). Let them know about updates to the OS and base systems that could impact their work.'
  - Recorded as a rule in AGENTS.md and agents/coordinators.md (65ceba4a). The first notice is sent: what is on main that an app can notice (fonts, the permission ceiling, the public dev image, a person's folder), what is coming, and what Settings and the store will need from the base
- 2026-12-22T03:37Z Stage 1 agent: read in Flatpak 1.18.6 and ostree v2026.7 (a read-only review by a helper, with line references):
  - ostree remote with a key: summary, its index and each commit are GPG-checked; objects re-hashed over HTTP; an update to an older commit is refused, a first install is not; no freshness check, so a mirror can withhold updates unseen.
  - OCI remote: the index is unsigned (TLS only); digests are checked; image signatures only with a key and a lookaside URL; no downgrade check.
  - A file:// source imports objects without re-hashing them; a source without a key is accepted silently for a per-user installation.
  - No ed25519 signing in Flatpak 1.18; the key of a per-user remote lives in the user's own folder.
  - Next: measuring sizes in an aarch64 VM of main's dev image.
- 2026-12-22T04:04Z Stage 1 agent: measured in an aarch64 VM of main's dev image (run 50950952178), offline, sources on 127.0.0.1:
  - Fresh account, first app: about 400 MB to download and 1.28 GB on disk in all three forms (the platform and its GL driver); each further app 0.07 to 0.1 MB (shared framework) or about 1 MB (framework bundled, identical builds).
  - With the platform in the image's installation (D191): an app with the framework as an extension still pulls the framework into the account (49 MB, 121 MB on disk): Flatpak looks for an app's runtime in other installations but not for its extensions.
  - A framework update alone, per account: about 1.3 MB (shared) or 6.5 MB (bundled, five apps). When the image holds the old one, a whole runtime of ours costs each account 262 MB down and 822 MB on disk; the extension 49 MB and 121 MB.
  - Also found: the stock Platform lacks libcares, which our Node links; the framework would carry it.
- 2026-12-22T04:04Z Stage 1 agent: end-to-end, per account, offline: dev installed a TEST app from a local source signed with a throwaway TEST key (the platform from a second TEST source), the image's own remote script added both remotes from .flatpakrepo files, the app drew its window in the session from inside its sandbox, and updated to version 2 (6.8 kB). Controls next.
- 2026-12-22T04:18Z Stage 1 agent: controls, each run as dev against the local sources:
  - refused: an unsigned commit, a commit signed with another key, a changed object and a changed delta over HTTP, an older commit served by the source (Update is older than current version), another app's signed commit under this app's name (ref binding).
  - refused but silent: a summary signed with another key or not signed gives warnings and 'Nothing to update', exit 0.
  - not refused: a source that keeps serving an older signed summary (no update, no sign of it); an older commit asked for by the account itself; a planted object from a file:// source (the app ran with the wrong file until flatpak repair); a remote added with no key; a key added to the remote by the account's own programs, after which a commit signed with it is taken.
- 2026-12-22T04:23Z Stage 1 agent: proposal written (gitignored build/app-delivery/report.md, with the source reading in trust-source.md).
  - A, lean: the stock Freedesktop Platform and the framework as one shared extension. Its framework updates stay small in an account under D191 (49 MB against 262 MB for a runtime of ours); costs: libcares carried, an extension block per app, and the store installs the framework itself.
  - B, lean: an ostree repository as static files on the CDN, GPG-signed commits and summary, the public key in the image. Costs: a publish job that keeps history, and three fixes of ours (summary failures and stale summaries surfaced; the remotes script bringing a new key to existing accounts).
  - For the owner: the signing key's custody, the remote's name and URL, the Platform from Flathub per account until the image carries it.
  - Nothing built into the image or a workflow. The VM (19 GB) and the TEST keys are deleted.
- 2026-12-22T04:23Z Stage 1 agent: finished stage 1; the result is for the coordinator to read and put to the owner.
- 2026-12-22T04:25Z Coordinator: stage 1's proposal is read (the report and its raw outputs are in the untracked build/app-delivery/; measured offline in an aarch64 VM of main's dev image, with throwaway TEST keys, deleted since).
  - The form: three were built and measured. The framework is 121 MB on disk and 49 MB to download.
  - a runtime of ours (platform and framework together);
  - the stock Freedesktop Platform with the framework as one Flatpak extension that every app declares;
  - the framework bundled into each app.
  - With the platform carried by the image (D191), an update of the framework between OS releases costs an account 262 MB and 822 MB of disk with a runtime of ours, against 49 MB and 121 MB as an extension; a framework step measured as a delta is 1.3 MB.
  - Found on the way: the stock Platform lacks a library our Node links (the extension carries it, 0.27 MB); Flatpak installs an app's extension into the account even when the image's installation holds it (so the store installs the framework itself).
  - The source: an ostree repository as static files, commits and summary signed, was installed from, updated, and refused six kinds of tampering; an OCI remote's index is unsigned and it has no check against an older version.
  - Not refused by Flatpak itself, so ours to cover: a source that withholds updates goes unnoticed; a broken summary signature reads as 'nothing to update'; a file:// source is not re-hashed; a program of the account can add a key to its own remote.
  - The choice is put to the owner; the key's custody is a separate question
- 2026-12-22T04:25Z asked: How first-party apps reach a machine, and how the framework is shared between them. An agent built and measured three forms offline in a VM; nothing is published or in the image. Two choices, and a third that is only yours. A. How apps share the framework (121 MB on disk, 49 MB to download): (1) The stock Freedesktop Platform, and the framework as one Flatpak extension every app of ours declares. My lean. A framework update between OS releases costs an account 49 MB at worst and 1.3 MB as a delta; the platform's security fixes stay freedesktop-sdk's; Flathub apps share the same platform. (2) One runtime of ours (platform and framework together). One trust root and no Flathub, but we publish the whole platform (about 351 MB per architecture per release), and with the platform in the image (D191) a framework update costs each account 262 MB and 822 MB of disk. (3) The framework bundled into each app. Least to build; a Node or renderer fix becomes a release of every app. B. Where they come from: with any of the three, my lean is a signed repository served as plain files from the CDN, its public key in the image. It was installed from and updated in the trial, and refused six kinds of tampering. The alternative, the container registry we already use, checks content but its index is unsigned and it cannot refuse an older version. Say if you want the registry instead. C. Only yours, before anything is published: where the signing key's private half lives. A workflow secret (simple; anyone who can change a workflow on main can sign), a protected environment that you approve at each publish, or a hardware token with signing done by hand. No real key is made until you say. Until the image carries the platform (D191), accounts would fetch it from Flathub, whose key the image already trusts. Say if that is not acceptable. (1: A1 and B as leaned; I answer C separately; 2: A2: one runtime of ours; 3: A3: bundled in each app; 4: I answer point by point)
- 2026-12-22T04:26Z Coordinator: the desktop coordinator's answer on the form, for the owner to read with the question. No objection to the framework as one extension. One correction to my wording: the extension's branch cannot yet be named by 'the framework's interface version', because nothing between an app's bundle and the shared part carries a version today, and nothing tests an older bundle against a newer framework.
  - So, in two steps:
  - now: every framework release is its own branch, and every first-party app is rebuilt and published with the framework it was built against. Correct and safe; it costs a second copy of the framework (121 MB) only when two installed apps are on different framework builds, which does not happen while our apps release together;
  - then (the desktop coordinator's task): the interface written down, a number carried by both sides and checked at start, and a workflow check that runs an older bundle against today's framework. From the release where that is green, a framework update reaches every app without a rebuild.
  - This changes nothing in the three options; it says what option 1 gives on the first day and what it gives later
