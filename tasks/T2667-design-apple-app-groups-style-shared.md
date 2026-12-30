---
id: T2667
title: Design Apple App Groups-style shared data containers for same-publisher Flatpak suites
status: in-progress
owner: os coordinator
area: os
created: 2026-12-29
updated: 2026-12-30T00:02Z
blocked: waiting for the owner's answer
waiting: the owner
---

## Goal

Design an Apple App Groups-style cross-app shared data system so multiple sandboxed Flatpak apps from the same verified publisher/suite (e.g., Helion Docs/Sheets/Slides/Notes sharing helion-core config, or Storytold Craft apps sharing templates/preferences) can share a private container without punching host filesystem holes or merging into a single monolithic Flatpak. Research and present the architectural choices to the owner in their inbox (via tools/task ask): (1) Trust anchor / group membership verification (verified reverse-DNS publisher namespace via repo/Store metadata vs GPG/app-id prefix vs explicit ceiling allowlist), (2) Mount layout and sandbox integration (private per-group dir under ~/apps/.groups/<group-id> or XDG override/portal, how apps discover or map it without upstream code changes vs explicit opt-in), (3) Security boundaries (preventing unrelated apps or unverified Flathub apps from squatting a publisher prefix, quota/cleanup when the last app in a group is uninstalled, backup/snapshot behavior).

## Choice

How should the apps of one maker share a private folder?

The sandboxed apps of a suite, such as a writer, a spreadsheet and a presentation app, each start with their own settings today. You asked for something like Apple's App Groups. Three things have to be chosen, and the options below are the ways that fit together.

**Who says that two apps belong together.** Apple reads it from the maker's signature. Linux apps are signed by the store and not by the maker, so we need another witness.
- The name alone (com.example.*) is not enough: anybody can use one.
- The store's word is. Flathub says which website or account it checked, and in Flatport we say which apps are a suite. An app that nobody confirmed gets no shared folder.

**How the apps find the folder.**
- The package can put it where the app already looks. Existing apps then work as they are, and we try each suite that Flatport ships.
- Or an app has to ask for it by name. No existing app does.

**What you would see.**
- No extra question. Software, Settings and the first dialog say 'Shares a folder with ...', and a switch in Settings takes an app out.
- For privacy, apps that share a folder count as one app: what one may read, it can hand to the other.
- The folder stays when the last app is removed, like an app's own data now, until you delete that data. It is in history and backups.

The whole proposal: specs/44-shared-app-folders.md.

1. The store's word on the maker, and the package puts the folder in place, so that existing suites work
2. The store's word on the maker, but only apps that ask for the folder by name: less for us to build, and no existing app gains
3. A list of suites in the system, each checked by us: the strictest, and each new suite waits for a system update
4. Not now

Lean: 1

## Done when

- [x] Present clear architectural options and recommendation to the owner in their inbox (via tools/task ask) for sign-off.
- [ ] Record the owner's architectural decision and break out implementation tasks if approved.

## Log

- 2026-12-30T00:01Z started
- 2026-12-30T00:01Z asked: How should the apps of one maker share a private folder? The sandboxed apps of a suite, such as a writer, a spreadsheet and a presentation app, each start with their own settings today. You asked for something like Apple's App Groups. Three things have to be chosen, and the options below are the ways that fit together. **Who says that two apps belong together.** Apple reads it from the maker's signature. Linux apps are signed by the store and not by the maker, so we need another witness. - The name alone (com.example.*) is not enough: anybody can use one. - The store's word is. Flathub says which website or account it checked, and in Flatport we say which apps are a suite. An app that nobody confirmed gets no shared folder. **How the apps find the folder.** - The package can put it where the app already looks. Existing apps then work as they are, and we try each suite that Flatport ships. - Or an app has to ask for it by name. No existing app does. **What you would see.** - No extra question. Software, Settings and the first dialog say 'Shares a folder with ...', and a switch in Settings takes an app out. - For privacy, apps that share a folder count as one app: what one may read, it can hand to the other. - The folder stays when the last app is removed, like an app's own data now, until you delete that data. It is in history and backups. The whole proposal: specs/44-shared-app-folders.md. (1: The store's word on the maker, and the package puts the folder in place, so that existing suites work; 2: The store's word on the maker, but only apps that ask for the folder by name: less for us to build, and no existing app gains; 3: A list of suites in the system, each checked by us: the strictest, and each new suite waits for a system update; 4: Not now)
- 2026-12-30T00:01Z The proposal is written: specs/44-shared-app-folders.md, question Q404 in the owner's inbox. If it is approved, the implementation tasks follow its section 4.
- 2026-12-30T00:01Z checked: Present clear architectural options and recommendation to the owner in their inbox (via tools/task ask) for sign-off.
- 2026-12-30T00:02Z Flatport's coordinator checked the proposal against the first suite: it shares two whole folders, saves by renaming, and uses no database, so the proposed way fits. Its signed catalogue can say which apps are a suite.
