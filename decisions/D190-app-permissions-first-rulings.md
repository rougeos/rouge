---
id: D190
title: "App permissions, the first rulings: no way out of the sandbox, the graphics card and sound playback given, recording, notifications and the user folder on a yes, nothing exposed that need not be"
status: decided
date: 2026-12-21
decided_by: owner
supersedes: []
superseded_by: []
refined_by: [D196, D199, D408, D414, D439, D441, D442, D451, D457]
refines: [D184]
specs:
  - specs/03-app-model.md
---

# D190: App permissions, the owner's first rulings

The audit that [D184](D184-app-permissions-start-from-block-everything.md) asked for listed 109 things a Flatpak app can be given on our image, in twelve groups. The owner ruled on most of them. In short: no app gets a way out of its sandbox; the graphics card, sound playback and the network are given; sound recording, notifications and the user's folder need the person's yes; debugging other processes, the raw media socket, changing network settings and the person's shared key agents are refused; and what an app can see about the machine without any permission is hidden wherever it is not needed.

**Status:** decided on 2026-12-21 by the owner, answering task T277. Five points came back as questions and are asked again on the same task; they are listed at the end. Nothing of this is enforced yet: the mechanism is being built ([Q171](../specs/open-questions.md)).

## The decision, in the owner's words

The groups were put with the coordinator's lean for each (A keep Flatpak's behaviour, B keep with a change, C remove). The owner's answer, whole:

> "G1: Remove. G2: What is this usually used for? G3: Could X11-wayland be an option here? We'll probably have to do B from first release. But not a blocker right this second. G4: Yes for GPU. Sounds playback yes, sound recording with permission. Raw pipewire, no for now. Some audio apps might need later we'll see. G5: Yes for network access, but no permission to change network settings. G6: Things like that will be within dev environments, or within an app's sandbox. I don't think we should provide a system one, unless you have a clear use case for it? G7: GPU yeah. Specific input device: yes (but we'll have a dialog to approve devices, to prevent USB attacks, like macOS). Storage devices: through the picker/special permissions. G8: Debugging other processes: no. We'll see how we handle that as part of dev environments (we might let you link flatpak apps with a given dev env, and that app can then control what happens inside, including debugging processes). G9: User folder on request (yes/no), or through file picker. Apps will have the home within their sandbox. G10: Yeah, let's not expose what doesn't NEED to be exposed. G11: Notifications should require permission (as part of the initial app launch dialog, and through a one time dialog if not approved at first, like others). Settings: is it to open the settings? Otherwise no. Network status: sure. G12: We'll see. Some apps might need more. We'll also default allow everything our apps need. Not sure what D26 and D143 are. Ask me again more specifically."

## The rulings, group by group

Counts are of Flathub's apps as the audit counted them (3,434 apps). Where a sentence is the coordinator's reading and not the owner's words, it says so.

| Group | What it is | Ruling | What it costs |
| --- | --- | --- | --- |
| G1 | Leaving the sandbox: the whole session or system bus, running commands on the host, owning another program's bus name | **Removed** ("Remove.") | 155 apps ask to run host commands. A code editor installed as an app loses its terminal on the host, and terminal apps do not work as store apps: development goes through dev environments. |
| G3 | Display | Wayland is given. X11 apps are to work **by the first release**, through an X server for them ("We'll probably have to do B from first release. But not a blocker right this second."). Its form is open, below. | Until it is built, 710 apps that only speak X11 show no window. |
| G4 | Graphics card and sound | Graphics card: **given**. Sound playback: **given**. Sound recording: **on the person's yes**. The raw PipeWire socket: **refused for now** ("Some audio apps might need later we'll see."). | Camera and screen capture go through their portals, which ask. |
| G5 | Network | **Given.** Changing the network's settings: **refused**. | Front ends for the network manager do not work as store apps (47 apps name its bus). |
| G6 | The person's SSH agent, GPG agent and shared keyring | **Not provided by the system**, unless a clear case is shown: "Things like that will be within dev environments, or within an app's sandbox." | 73 apps ask for the SSH agent, 25 for the GPG agent, 181 for the whole keyring. An app keeps its own keys inside its sandbox. Smart cards and the per-app secret store are asked again, below. |
| G7 | Devices | "All devices" becomes **the graphics card only**. A **specific input device: yes, after the person has approved the device** in a dialog of the system's, "to prevent USB attacks, like macOS". Storage devices: **through the file chooser or a special permission**. | 679 apps ask for all devices and keep working with the graphics card alone as far as was tried (three apps). The approval dialog does not exist yet: [Q175](../specs/open-questions.md). |
| G8 | Debugging other processes | **Refused.** It may come back inside dev environments: "we might let you link flatpak apps with a given dev env, and that app can then control what happens inside, including debugging processes". | Debuggers and some games' anti-cheat or crash tools do not work as store apps. |
| G9 | Files | The user's folder **on the person's yes or no**, or single files and folders through the file chooser. An app's own home is inside its sandbox. | 847 apps ask for the whole home or the whole host and get, at most, the user's folder. |
| G10 | What every app sees about the machine with no permission (the network card's address, the machine's model, the list of disks, the machine's ID; writing system log lines under any name) | **Hidden**: "let's not expose what doesn't NEED to be exposed." | Work on our side for each item. |
| G11 | Portals | Notifications: **on the person's yes**, asked in the first-launch dialog and once more, alone, if it was refused there. Network status: **given**. | An app shows no notification until the person has said yes. |

Not ruled, and therefore blocked, as D184's default says:

- **32-bit code** (part of G8): not mentioned in the answer. It stays blocked. Games that ship 32-bit programs need it. Since 2026-12-27 other ways to run them are looked for before anybody is asked ([D441](D441-games-a-game-mode-and-no-exception-for-anti-cheat.md)).
- **Virtual machines, Bluetooth and raw USB devices** (part of G7): the answer names input devices and storage only. They stay blocked.
- **The portals that ask each time they are used** (camera, location, screenshot, screen recording, running in the background, USB): the answer does not mention them. The coordinator's reading is that they keep asking, which is the careful side; moving a file to the trash is asked again with the rest.

## Our own apps

The lean put to the owner was that our own apps and our shared framework are under the same limits as anyone's. The owner did not take it as a rule: "We'll see. Some apps might need more. We'll also default allow everything our apps need." So what our apps need is allowed without a question, and whether one of ours may ever have something refused to every other app is not decided.

## Why

The owner's reasons are in the answer itself and in D184: "I refuse the existing Linux behavior as the default", and here, "let's not expose what doesn't NEED to be exposed". For the single groups the answer gives a reason twice: keys and agents belong "within dev environments, or within an app's sandbox", and a device is approved first "to prevent USB attacks, like macOS".

## What it costs

Rouge will not run a large part of Flathub as it is published. From the audit: 155 apps lose host commands, 710 show no window until X11 is served, about 600 name a bus outside any short list (asked again, below), 847 lose the whole home. Three real apps were tried with nothing granted at all (a media player, a browser and a code editor): all three start. Each cost above is a count of manifests, not of apps seen to break.

Our own mechanism is needed to hold any of it: Flatpak's own overrides were measured not to (an app kept a way to run host commands with every kind of permission negated). That mechanism is a change to Flatpak that we carry (Q171).

## Asked again

All five were answered by the owner the same day: [D196](D196-app-permissions-second-rulings.md).

Five points on task T277, in plainer words:

1. **G2, other bus names:** the owner asked what they are used for. The answer, and a short list to rule on.
2. **G3:** whether X11 apps share one X server or get one each.
3. **G6:** smart cards, which cannot live inside a sandbox, and the per-app secret store.
4. **G11:** the settings portal, which only reads the appearance settings (it does not open Settings), and the trash.
5. **The first-launch dialog** ([D143](D143-one-permission-dialog-at-first-launch.md)): whether each switch starts on or off, now that the default is "block everything".

## Links

- The principle: [D184](D184-app-permissions-start-from-block-everything.md). The dialog: [D143](D143-one-permission-dialog-at-first-launch.md). The user's folder: D26 in the tracker.
- The detail: [specs/03-app-model.md](../specs/03-app-model.md), section 5.
- Open: tracker Q171 (the mechanism, and the points asked again), Q175 (approving a device). Board task T277.
