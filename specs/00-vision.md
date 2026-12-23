# Vision

Status: draft. The pillars and refinements below are the owner's brief of 2026-12-10. What is still undecided is tracked in [open-questions.md](open-questions.md).

## The seven pillars

1. **Immutable base image and updates.** Similar to Fedora Silverblue. The base is chosen after a comparative analysis; a from-scratch distro is an option.
2. **100% reproducible builds.** Built entirely in the cloud from Dockerfile-style configuration, producing an OCI image.
3. **A new desktop environment written in Rust.** 100% Wayland. Either an existing UI framework or a new one. Ships a GTK theme so third-party Linux apps fit in.
4. **One app model.** Either 100% Flatpak or 100% OCI.
5. **All mutable files live in the home folder.**
   - User files: a single `~/` folder.
   - App files: one folder per app under `~/apps/`, close to the iOS model. No small files scattered around.
   - System config: `~/config`.
   - Removing config and apps returns the system to a clean, as-new state.
6. **All dev environments run in containers.** The product has no terminal with access to the main system. Only development images may offer a system terminal ([D502](../decisions/D502-terminal-and-development-images.md)).
7. **A first-class app to manage agents.** Agents have full access to the user folder, and each has its own environment with its own desktop, software rendered, not a VM.

## Refinements from the owner

- **Audience and targets.** A product for others to install. The OS is open source, but the goal is the reliability and quality of a commercial product; the cloud services that go with it might not be open (D139). Both x86_64 and aarch64; on aarch64, Macs with Apple Silicon and laptops that are not Macs (owner, 2026-12-21: "We'll need a non-mac arm64 image for qualcomm/nvidia laptops", D187).
- **Users.** Multi-user. Settings belong to a user, except for an explicit shared config store, kept as small as possible, for what cannot sensibly belong to one user, such as Bluetooth pairings and Wi-Fi. The OS is verified but not encrypted; each user's folder is encrypted and unlocked by their password at sign-in.
- **Layout.** Each user's folder holds exactly `apps`, `config` and `user`; nothing writes to the folder itself.
- **Apps and access.** Flatpak. An app can reach its own folder and the user's files, not other apps or settings. Agents can reach the user's files, not config or apps, unless given specific permissions.
- **Desktop direction.** Inspiration from [Olo](https://olo-desktop.com/), with a modern style: animations and shadows. Not modeled on COSMIC, whose look and reliability have not convinced the owner.
- **Global menus.** The desktop supports the proposed cross-desktop protocol for global, macOS-style app menus early, so that built-in apps have them (D151). Whether that is the default, and whether the user picks between a macOS-like and a Windows- or GNOME-like layout, is not decided; the owner leans towards macOS by default (Q149).
- **Agent-first desktop.** Agents must be able to interact with the UI far more easily than on existing desktops. The desktop supports virtual, invisible desktops for agents.
- **Safe agent work.** The OS makes it safe for agents to do work. Continuous snapshotting of the user's files, on btrfs, is one of the means: what an agent changes can be seen and undone.
- **Backup.** Off-machine backup is a launch feature: as simple as Time Machine, built on filesystem snapshots.
- **Integrity.** Everything the machine runs from its disk, outside the users' folders and the shared config, is verified to be exactly what was shipped. This is a hard guarantee, not a best effort.

- **Sleep and power.** Proper sleep support on laptops is paramount, and power management is the one thing the project does not compromise on. A laptop sleeps when its lid closes, loses little battery while asleep, and wakes at once with everything working. Poor sleep is one of the main reasons people dislike Windows laptops (D119).
- **Performance.** Take inspiration from CachyOS for performance optimization: compilation flags and scheduler tuning, to give the best possible user experience (D132). The goal is an OS that starts as quickly as possible and leaves no performance on the table (D140). Where speed and battery or sleep pull apart, sleep and power win (D119).
- **Telemetry and error reporting.** A system that reports errors happening on users' machines, so that they can be caught and fixed. For later; what it collects and how users consent is open (D138, Q129).
- **Agent harnesses.** Claude Code, Codex and Antigravity for now.
- **Browser.** We build our own browser, Chromium-based, in the manner of Arc, with our app framework, for this OS and for macOS and Windows; the framework ships the Chromium-based web view it needs (D69). Long term.
- **Media and DRM.** Full DRM support for media playback. The goal is full Netflix support in the browser, and the same for the other major platforms (D145). How far this can be met, in particular at full quality, is open (Q143).
- **Dictation.** Built into the OS, with a model that runs on the machine (D146). The model is not chosen; the owner named two candidates (Q145). It may be downloaded at first use.
- **Emoji.** A system-wide emoji picker that works in every text field (D147).
- **Screenshots and screen capture.** A built-in tool with the flexibility of the one in macOS; a capture of a window includes its shadow, in a PNG (D161).
- **Quick Look and Preview.** Equivalents of both: a selected file is shown at once, without opening an app, wherever files are shown; and a built-in viewer for images and PDFs (D168). What each covers is Q163.
- **A quick launcher with very fast search.** Apps at first, then files on disk through an indexing service, and simple operations such as arithmetic and unit conversion (D174). It is designed for speed from the ground up: that comes before how much it searches. Its form is one panel with the app grid (D99): the installed apps as a grid with the large search field at the top, which has the keyboard when the panel opens; typing replaces the grid with results. The rest of its design is open (Q168).
- **Shared storage (SMB).** Great SMB support built in, bulletproof, so that professionals can work directly on shared storage: editing video from a NAS is the example. What Linux offers today is not good enough (D169). How it works and what it is measured by is Q164.
- **Resume after restarting.** The desktop should bring back the user's apps and windows after a restart, including windows on other displays. Our apps should reopen with working state such as panel sizes and unfinished messages intact. Derive progress through onboarding from saved answers ([D501](../decisions/D501-restoring-work-in-apps.md), [spec 10](10-reactive-data.md), T426).
- **Seamless app updates.** An app can declare that it restores its exact state on restart. The OS can then update it in the background when it has not been touched for a while: a picture of the window stands in its place, the app is updated and started again in the same position. Such an app can also tell the OS that something is happening that must not be stopped (D170). The design is Q165.
- **Responsiveness, and a game mode.** A goal for scheduler tuning: the compositor and our own interface (the quick launcher and the like) are always given priority, so that they feel responsive at all times. Some sort of game mode may also be needed (D182). What is measured, which levers, and what a game mode is: Q169.
- **Sound tuned per hardware.** A goal for later work: sound is tuned for each hardware model, with signal processing that gets more out of its built-in speakers (the owner's example: the Framework laptops, as the coordinator reads it) (D192). Where it runs, how the speakers are protected and where a tuning comes from: Q178.
- **Wide-gamut color.** "We might want P3 color space when possible, which means defining the colors accordingly" (the owner, 2026-12-22). So the design's colors are defined in a form that can say a P3 color, with what an sRGB screen shows derived from it, and not as sRGB values that would have to be redefined later. How the colors are defined is the desktop's; what the base provides under the compositor is T529. A goal, not designed.
- **Color profiles.** "We will need to support color profiles, for image professionals" (the owner, 2026-12-22, as a goal for the desktop). A screen has a profile that the desktop applies, a person can install one and calibrate a screen with a measuring device, and apps that manage color themselves are told the screen's profile. What the compositor and the settings do is the desktop's; where profiles are kept, who may set one, and how a calibration app reaches a measuring device are the base's (T529). A goal, not designed.
- **A synchronized keychain.** Rouge will have "an equivalent of iCloud Keychain", and apps may store data in it if they want (the owner, in D196). What it holds, how it is synchronized and protected, and how an app reaches only its own items: Q180.
- **Monitors.** As much as possible like macOS: the monitors already connected do not flash when another is plugged in (D171; Q166).
- **Windows.** Very robust systems remember window layouts per monitor, to avoid user frustration; a window can never be fully off screen; snapping makes windows easy to position; there is a tiling mode, with a quick way to switch between it and floating windows (the owner, 2026-12-23: "yes to quick switching between modes"). The core principles are written first, and the software is built on them (D172; Q167).
- **A built-in agent mode.** For once everything else works: the whole desktop moves away, as in the Time Machine interface, and an agent, running on our own harness, brings up a specific window and works it on a blank canvas separate from the user's interface, overlaying information where needed (D89; the owner's name for it is "SkyDive mode"). The design is Q204.
- **Files.** The Files app hides nothing: "The user should feel in control and always see what's there" (D90). Opening a folder is instant as far as possible, from a cache of likely folders kept current by file watchers even when no Files window is open (D91). The detail is in `16-files-app.md`; open: Q205, Q206.
- **The starting apps.** Onboarding, Files, Settings, a task manager, a web browser, Mail and Calendar, Messages, Photos, Notes, a video player for local files and a passwords manager, in addition to what is listed above; adapters for outside providers, accounts added once in Settings, our own sync services with a self-hosted option; some released for other platforms too (D92). Music is not decided (Q207). The list is in `17-first-party-apps.md`.
- **Guarantees to the user, as principles of the whole OS (D84 to D88).** Stated by the owner on 2026-12-17 and meant for the OS as a whole ("all of these are meant more for the OS coordinator"): the way back to the desktop always works, and a user can never get stuck in an app; no app runs in the background unseen, what starts at sign-in included (our own system apps, the Files app first among them, are exempt); the desktop always takes priority, and no single app can crash it or take it over; the camera and the microphone never run unseen; and a message that a file, a port, a device or a lock is in use always names the app responsible, whichever part of the system says it. They are kept, with the owner's words, in [15-desktop-guarantees.md](15-desktop-guarantees.md), which the OS coordinator owns; what each asks of the base system is being designed (tasks T113 and T114; questions Q99 and Q200 to Q203).
- **Autofill and passwords.** One-time sign-in codes from the messaging app are offered for autofill; an autofill API for third-party password managers; our own password manager (D148).
- **Cloud services.** Services for apps to sync their data, in the manner of iCloud sync (D149), and a self-hosted server for people who want those services without going through us (D150).
- **Terminal.** A first-party app for development sandboxes, to be designed with the developer experience. Built-in multiplexing like Rex is a possibility (D152, D502, Q150). A story for Tailscale and similar networks is probably needed too, perhaps tied to a sandbox; not decided (Q151).
- **Payments.** Payment services for apps, so that an app can charge without asking the user for payment details, as the App Store does, and without a 30% cut (D153).
- **Languages.** Localization across many languages (D154).
- **Continuous testing by agents.** In the longer-term plan: agents that stress-test the desktop environment all the time and open a bug report when something does not behave as expected (D163).
- **The ChatGPT and Claude desktop apps.** Both must run on Rouge; where a vendor publishes no Flatpak, the project makes one (D164). Both vendors ship Linux desktop apps as `.deb` or `.rpm` packages and neither ships a Flatpak (checked 2026-12-17); how they are packaged is Q160. Proposed with it and not decided: a fallback for apps without system-level menus, where a declared menu maps each item to a keyboard shortcut that the OS sends on a click (Q161).
- **Build.** The owner later chose a from-source base built with BuildStream, with no Containerfile. Pillar 2's "Dockerfile-style configuration" is read as: declarative, pinned build definitions in the repository, built in the cloud, producing an OCI image.

## Open questions and decisions

Tracked in [open-questions.md](open-questions.md).
