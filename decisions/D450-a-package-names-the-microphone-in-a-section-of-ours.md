---
id: D450
title: A package says that its app records in a section of ours, which other systems pass over
status: decided
date: 2026-12-27
decided_by: owner
supersedes: []
superseded_by: []
refined_by: [D452, D574]
refines: [D204, D443]
specs:
  - specs/03-app-model.md
---

# D450: How a package says that it wants the microphone

An app's package says that the app records in a small section of ours, beside Flatpak's own permissions, with the reason. The section only decides what the first dialog can ask. A package that has it stays an ordinary Flatpak, which installs and runs on other Linux systems.

**Status:** decided on 2026-12-27 by the owner, answering task T2079 (the first of four options, as recommended). Not built yet.

The section has another name since [D574](D574-a-neutral-name-for-the-permission-section.md): `[X-Sandbox-Permissions]`.

## Context

The first dialog asks for everything that an app declares, the microphone included ([D443](D443-what-the-first-dialog-asks.md)). Flatpak has one word for sound, and it covers playing and recording together. A game that plays music asks for the same as a recorder.

## The decision, in the owner's words

> "option 1: Our own words beside Flatpak's (Recommended); We need packages to remain compatible with other linux installs, even the ones we make. How is it actually going to work for the permission? Are we going to patch the audio server so that it plugs into our permission system?"

## The form

This part is the base system's coordinator's.

```
[X-Rouge-Permissions]
microphone=To record voice messages
microphone[fr]=Pour enregistrer des messages vocaux
```

- `microphone` and `camera` say that the app wants them. The text is the reason that the dialog shows ([D204](D204-an-app-may-give-a-reason-for-each-permission.md)).
- `files`, `notifications` and `location` may stand there with a reason. For those, Flatpak's own words say what the app wants.
- Flatpak's build tool can write the section. Flatpak itself reads the sections that it knows and passes over the others.
- **Languages** are spelled as in the other key files of a Linux desktop: `fr`, `pt_BR`, `zh_CN` for Simplified Chinese and `zh_TW` for Traditional, with no encoding. There is one spelling for each, so `pt-BR` and `zh_Hans` are not read.
- **The line with no language is English.** The system goes through the person's languages in their order, each first with its region and then without. At English, or at the end of the list, it takes the line with no language. So a person who has English first and French second reads English.
- **A reason is one line of at most 120 characters,** with no control characters and nothing that turns the direction of the text around. A line that breaks this is passed over, never cut, since a cut sentence can say something else. The app's wish for the microphone still counts, and the dialog then shows no reason.

## What keeps the microphone shut

The words in a package protect nobody. An app that records gets nothing until the person said yes, whatever its package says.

- The sound server is not patched. Beside it runs the part that connects each app's sound to a device, and it is made to hold rules. Ours is one of them. It knows the app from its sandbox, and asks the service that keeps the person's answers.
- The app records in the usual way and calls nothing of ours. On another Linux the same package works as any other does there.
- An app with the sound permission no longer gets the sound devices themselves, so it cannot go around the sound server. That is a small change of ours to Flatpak, already in the image.

## Options considered

1. **Our own section.**
2. **A new word in Flatpak's own list, by a change of ours.** It would look like every other permission. But we would carry the change for good, developers would need our version of its tools, there is no place for a reason, and Flatpak may pick another word later.
3. **No word.** Well-known apps come from a list, and every other app is asked about when it first records. Then the first dialog does not show everything, not even for apps of our own registry.
4. **Agree on a word with Flatpak's makers first.** One word for all of Linux, but they have discussed it since 2023 without a result.

## What it costs

- Only our system reads the section. When Flatpak has a word of its own, we read that too, and ours goes away over time.
- Flathub's check refuses extra sections today. So the section serves apps in our own registry, and well-known apps from Flathub come from the list that D443 names.

## Links

- [03-app-model.md](../specs/03-app-model.md), section 5.1.
- Tasks T2079 (the question), T2299 (what keeps the microphone shut), T1733 (the answers) and T1734 (the dialog).
