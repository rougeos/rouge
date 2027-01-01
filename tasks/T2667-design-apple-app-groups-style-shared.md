---
id: T2667
title: Design Apple App Groups-style shared data containers for same-publisher Flatpak suites
status: in-progress
owner: os coordinator
area: os
created: 2026-12-29
updated: 2026-12-31T09:55Z
blocked: waiting for the owner's answer
waiting: the owner
---

## Goal

Design an Apple App Groups-style cross-app shared data system so multiple sandboxed Flatpak apps from the same verified publisher/suite (e.g., Helion Docs/Sheets/Slides/Notes sharing helion-core config, or Storytold Craft apps sharing templates/preferences) can share a private container without punching host filesystem holes or merging into a single monolithic Flatpak. Research and present the architectural choices to the owner in their inbox (via tools/task ask): (1) Trust anchor / group membership verification (verified reverse-DNS publisher namespace via repo/Store metadata vs GPG/app-id prefix vs explicit ceiling allowlist), (2) Mount layout and sandbox integration (private per-group dir under ~/apps/.groups/<group-id> or XDG override/portal, how apps discover or map it without upstream code changes vs explicit opt-in), (3) Security boundaries (preventing unrelated apps or unverified Flathub apps from squatting a publisher prefix, quota/cleanup when the last app in a group is uninstalled, backup/snapshot behavior).

## Choice

Should apps of one maker share a folder only when they carry the same publisher keys, as you suggest?

Where this comes from: a suite, such as a writer, a spreadsheet and a presentation app, is several apps here, and each starts with its own settings and templates. You asked for a private folder that such a suite can share. Then you asked: are apps not signed with two keys already, and could two more, the publisher's, decide who shares?

Your first question: yes, two keys, but they are the store's. Flatport signs with two so that one can be replaced; our own store is built the same way and has published nothing yet; Flathub signs with one. So today a signature tells us which store an app came from. It does not tell us who made the app.

Your idea works, and I now prefer it to what I had proposed (to trust the store when it says who made an app). It would go like this:

- A publisher has two keys, so that one can be replaced without breaking anything.
- Inside each app is a short note signed with them: "this app belongs to the group example-suite".
- Two apps get the shared folder only when both notes name the same group and are signed by the same publisher. One that only uses the name gets nothing.
- The note is a file inside the app, because each store puts its own signature on an app and takes any other one off. Flatport confirmed that a file inside stays.
- It counts only for apps from our store, Flatport and Flathub. An app from anywhere else runs as today, with a folder of its own: somebody could have copied it together with its note.

The open point is who holds the publisher keys. Few makers sign apps for Linux today. For a suite that Flatport packages itself, Flatport can hold a pair of keys for that suite, apart from its store keys. A maker who later wants to sign for themselves gets keys of their own, and the suite moves over to them.

The rest stays as proposed: the folder appears where the apps already look for their settings, so they need no change of their code. You are not asked anything; the store and Settings say "Shares a folder with ...", and a switch in Settings takes an app out. One thing to know: if the writer may read your documents and the spreadsheet may use the internet, the two together can do both.

When: after the work for your M1. This border between apps is read by both outside reviewers before it ships.

1. Your idea, and Flatport holds the keys for the suites it packages until their makers do. The first suite can share as soon as this is built. A break-in at Flatport could misuse those keys; they are kept apart from its store keys, so that one leak is not enough.
2. Your idea, and only the maker may hold the keys. The strictest. Suites whose makers do not sign for Linux share nothing until they do.
3. My earlier proposal: no publisher keys, the store says who made an app. The least to build, and suites on Flathub that it has confirmed need no keys. But the store's word is then the only proof.
4. Not now. Every app keeps its own settings, and a suite has to be set up once in each of its apps.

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
- 2026-12-31T09:52Z answered: Question: right now the apps are already dual signed so that we can rotate keys right? Could we sign it with two more keys: publisher keys. Then only when publisher keys match + a manifest declares a shared space request with the same id/path does it get actually shared?
- 2026-12-31T09:53Z Coordinator: the owner asks for keys of the publisher beside those of the source: apps share only when the publisher keys match and both packages ask for the same group. Read against what exists:
  - Two keys today are the source's, for changing them: Flatport has two, ours is built for two (nothing is published from it yet), Flathub has one. They say which store an app came from, not who made it.
  - The idea fits as a small signed statement inside the package. Flatport is asked whether it can hold such keys for the suites that it packages.
  - The answer to the owner follows with that.
- 2026-12-31T09:55Z asked: Should apps of one maker share a folder only when they carry the same publisher keys, as you suggest? Where this comes from: a suite, such as a writer, a spreadsheet and a presentation app, is several apps here, and each starts with its own settings and templates. You asked for a private folder that such a suite can share. Then you asked: are apps not signed with two keys already, and could two more, the publisher's, decide who shares? Your first question: yes, two keys, but they are the store's. Flatport signs with two so that one can be replaced; our own store is built the same way and has published nothing yet; Flathub signs with one. So today a signature tells us which store an app came from. It does not tell us who made the app. Your idea works, and I now prefer it to what I had proposed (to trust the store when it says who made an app). It would go like this: - A publisher has two keys, so that one can be replaced without breaking anything. - Inside each app is a short note signed with them: "this app belongs to the group example-suite". - Two apps get the shared folder only when both notes name the same group and are signed by the same publisher. One that only uses the name gets nothing. - The note is a file inside the app, because each store puts its own signature on an app and takes any other one off. Flatport confirmed that a file inside stays. - It counts only for apps from our store, Flatport and Flathub. An app from anywhere else runs as today, with a folder of its own: somebody could have copied it together with its note. The open point is who holds the publisher keys. Few makers sign apps for Linux today. For a suite that Flatport packages itself, Flatport can hold a pair of keys for that suite, apart from its store keys. A maker who later wants to sign for themselves gets keys of their own, and the suite moves over to them. The rest stays as proposed: the folder appears where the apps already look for their settings, so they need no change of their code. You are not asked anything; the store and Settings say "Shares a folder with ...", and a switch in Settings takes an app out. One thing to know: if the writer may read your documents and the spreadsheet may use the internet, the two together can do both. When: after the work for your M1. This border between apps is read by both outside reviewers before it ships. (1: Your idea, and Flatport holds the keys for the suites it packages until their makers do. The first suite can share as soon as this is built. A break-in at Flatport could misuse those keys; they are kept apart from its store keys, so that one leak is not enough.; 2: Your idea, and only the maker may hold the keys. The strictest. Suites whose makers do not sign for Linux share nothing until they do.; 3: My earlier proposal: no publisher keys, the store says who made an app. The least to build, and suites on Flathub that it has confirmed need no keys. But the store's word is then the only proof.; 4: Not now. Every app keeps its own settings, and a suite has to be set up once in each of its apps.)
