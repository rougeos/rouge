# 17. The first-party apps

The apps of our own that the operating system starts with, built on the app framework (`13-app-framework.md`). None is started: the owner will start an apps coordinator "once the UI framework is a little more fleshed out". This file is the list that coordinator begins from (D92), and it tells the framework's work what it is building toward.

## Decided (D92, owner, 2026-12-17)

| App | What the owner asked for | Also decided elsewhere |
| --- | --- | --- |
| Files | "File explorer. Quick look. Preview, etc." | Nothing hidden (D90); a folder opens instantly (D91); `16-files-app.md`. Quick Look and Preview: D168, tasks T102, T103. |
| Settings | Settings, with an accounts section: "An accounts section makes it possible to add accounts that populate multiple apps (Apple ID will be one, Google will be another)." | The backup service is integrated in Settings, as simple as Time Machine (D100, `20-backup.md`). |
| Web browser | "Based on the Chromium webview. With a choice of Arc style layout of Chrome style layout." | Built on the framework's Chromium web view, for this OS, macOS and Windows (D69). |
| Mail and Calendar | "With an adapter model so that we can then support many providers, including IMAP/JMAP, iCloud, Gmail, etc." | |
| Messages | "With an adapter model so that we can have multiple backends (WhatsApp, iMessage, etc)." | One-time codes from the messaging app are offered for autofill (D148). |
| Photos | "Support for multiple libraries. Each library can have a different adapter for sync. Non destructive edits." | |
| Notes | "Same: ability to have multiple libraries with different adapters." | |
| Video player | "Video player for local files. Inspired by INAA." | Media and DRM in the browser are a separate matter (D145). |
| Passwords manager | "Simple passwords manager. With agent transparent access." | Our own password manager and an autofill API (D148). |
| App store | Added by the owner on 2026-12-18: "Other app to add to the list: app store." | Apps are Flatpaks (D21) and the catalog includes all of Flathub (D124); the app model (`03-app-model.md`), its permissions and updates are the OS coordinator's, and the store is the app that shows them. |

Across the apps:

- **Adapters.** The apps that hold data from outside services reach them through adapters, so that providers and backends can be added.
- **One architecture, ideally.** "Ideally we re-use a single arch for a lot of these apps": libraries, adapters and sync designed once (Q209).
- **Accounts once, in Settings.** An account added in Settings populates the apps that can use it.
- **Our own services.** "We will offer our own services for email/calendar/files/notes sync, with a self-hosted server option" (with D149, D150).
- **Other platforms.** "Some of these we'll release for other platforms too. Including the browser and Mail/Calendar clients."
- **The list adds to what was said before** (owner: "in addition to others I've mentioned before, like the backup service integrated in settings"): Quick Look and Preview (D168), dictation (D146), the emoji picker (D147), screenshots and screen capture (D161), the agent manager, and the Tasks app that exists today.

## How they are built and delivered (D203, owner, 2026-12-21)

- They live in this repository, in a top-level `apps` folder.
- Settings, Files and the desktop's own pieces ship in the OS image ("OS + Settings + DE to be shipped with the desktop"; "Files yes"); every other app here except the store is installed from the store as a Flatpak, on one shared framework Flatpak.
- They are written in TSX for now, with Node in the image, and move to Rust later: "let's keep things TSX for now, with Node in the image. We'll move things to Rust later when we've built confidence."
- Not decided: the app store (Q212). "Store I'm not sure. [...] I'm just unsure about tying store updates to OS updates. Could we make some flatpaks non removable maybe? (Just hidable in the UI, like on iOS), so that users can't get stuck." Then, correcting the base system's reading: "For flatpaks: I don't think we should ship them as part of OS updates. What I meant is more that some could ship with the base installer. (So that they can be installed as a post-install step)" (the owner, 2026-12-21, as relayed by the base system's coordinator).

## Not decided (the owner's words)

- **Music:** "I haven't decided yet between one app with adapters vs. ports of Spotify and Apple music based on our UI framework. We'll see." (Q207)
- **Configuration in Settings:** "Most of these apps get configured from the centralized settings (haven't 100% decided on this)." (Q208)

## Open

- **Q207:** music.
- **Q208:** which settings of an app live in Settings and which in the app; the accounts section.
- **Q209:** the shared architecture for apps with libraries and adapters, and its relation to the reactive data model (`10-reactive-data.md`).
- **Q210:** "agent transparent access" to the passwords manager: what it means and what guards it.
- **Q212:** the app store: one of the Flatpaks shipped with the installer and installed after the OS, updating on its own, and how a person is kept from being stuck without it.
- To confirm: the video player meant by "INAA"; which other apps go to other platforms; which adapters for closed services are possible at all.
