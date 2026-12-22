---
id: T245
title: App delivery: the framework as a shared Flatpak piece and a signed source for first-party apps
status: in-progress
owner: coordinator
area: os
created: 2026-12-19
updated: 2026-12-22T04:04Z
---

## Goal

First-party apps are delivered as small Flatpaks on one shared copy of the app framework (Node, the native module, fonts), from a signed source of ours: the OS side of the desktop's packaging proposal (kit task T244)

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
