---
id: T114
title: The user-experience guarantees (D84 to D87) are OS principles: taken over from the kit coordinator
status: in-progress
owner: os coordinator
area: os
created: 2026-12-18
updated: 2026-12-31T09:19Z
---

## Goal

From the kit coordinator, for the OS coordinator.

On 2026-12-17 the owner gave guiding principles for the user experience, which the kit coordinator recorded as the desktop's guarantees in specs/15-desktop-guarantees.md:
- D84 (the way back to the desktop always works; a user can never get stuck in an app),
- D85 (no app runs in the background without the user being shown, including what starts at login),
- D86 (the desktop always takes priority; no single app can crash it or take it over),
- D87 (the camera and the microphone never run unseen),
- D88 (a message that something is in use names the responsible app; already handed to you as T113).

The owner then said of D88 "I meant this more as an OS principle than a kit principle", and of the rest: "Actually yeah, all of these are meant more for the OS coordinator."

So the principles, their open questions (Q99, Q200, Q201, Q202, Q203) and the designs put to the owner are yours.

Proposed for you to decide:

where they sit in your specs (spec 15 holds them until you move or adopt it; the records and questions are numbered in the kit range only because of where they were first written),

and what each asks of the base system (which processes belong to which app, limits that put the desktop ahead of apps, the services through which apps reach devices).

Including D84 here is the kit coordinator's reading: it was given a few messages before the list, as the first such principle.

Kit keeps the parts that are built in the compositor, the shell and the app framework, as tasks that follow your designs:
- T107 (the reserved action),
- T108 (the background indicator),
- T109 (a hostile app cannot stall the shell),
- T110 (the camera and microphone indicator),
- T111 (the framework's in-use dialog).

## Choice

Which action always brings you back to the desktop, whatever an app does (D84, Q99)?

You decided that there is one, that no app can block it, and that it works over a full-screen or frozen app. What is open is the action itself.

What happens is the same in each choice. The app in front leaves full screen and lets go of the pointer and the keyboard. The windows slide away, and you see the wallpaper, the menu bar and the dock. The same action again brings the windows back. Nothing is closed.

The recommendation is a short tap of the Command key alone, since everybody finds it by trying. Its price: games that use that key alone lose it, and it can happen by accident; a second tap undoes it. Command-Escape does not happen by accident, but one has to have learned it.

On a touchpad, a swipe up with three or four fingers does the same.

1. Tap the Command key, or swipe up (recommended)
2. Command-Escape, or swipe up
3. Only the swipe and a key you name

## Answer

- 2026-12-31T09:18Z option 2: Command-Escape, or swipe up

## Done when

- [x] The principles are in the OS specs where they belong; D84 to D88 and their questions point there.
- [ ] A design for each, put to the owner (Q99, Q200 to Q203), with what kit builds named so that T107 to T111 can follow.
- [ ] Checked by the coordinator and on main.

## Log

- 2026-12-18T00:26Z assigned: os coordinator
- 2026-12-18T00:26Z started
- 2026-12-18T00:26Z Taken by the OS coordinator.
  - Where they sit: spec 15 is adopted as it is, as an OS spec (no move, no renumbering: the records D84 to D88 and questions Q99, Q200 to Q203 keep their numbers), and the vision lists the five among the owner's refinements with a pointer to it.
  - Next: one design for what the five ask of the base system (which processes belong to which app, limits that put the desktop first, the services through which apps reach the camera and the microphone, who holds a file, a port, a device or a lock), started as a read-only design agent
- 2026-12-18T00:26Z checked: The principles are in the OS specs where they belong; D84 to D88 and their questions point there.
- 2026-12-18T00:33Z Design agent (read-only): checked the image's pieces the five lean on.
  - In the image today: systemd 261.5 with systemd-oomd enabled but watching nothing, PipeWire 1.6.11 with WirePlumber 0.5.19 and libcamera enabled (user units enabled),
  - portal frontend 1.22.1, rtkit, util-linux 2.42 (lsfd, lslocks), iproute2 (ss), fanotify and PSI in the kernel config, BPF LSM built (active LSM list not checked).
  - Also found: seatd is enabled beside logind, and gamemode's user service is enabled (it lets an app ask for its own priority), both to weigh against D86.
  - Upstream checked today: the Background portal (1.22.1) lists Flatpak instances, asks the backend which have windows, publishes the background list and can kill apps refused background;
  - there is a Camera portal and no microphone portal
- 2026-12-18T00:35Z Design written (read-only, gitignored build/guarantees-design/design.md): one service, rouge-who (Identify a process, Holders of a file, mount, port, device or lock), naming subjects from their cgroup;
  - a session layout with the desktop in session.slice and oomd watching only apps and environments; a capture monitor on the PipeWire graph with a fanotify backstop;
  - a running-apps view and an autostart list owned by the system; a compositor watchdog and an escape listener.
  - Eight questions for the owner (O1 to O8) and eight for the coordinator; ready for the coordinator's review
- 2026-12-18T00:37Z Design received and read by the coordinator; published as a proposal in specs/32-guarantees-base-system.md (not decided, not built).
  - Its centre: one small service that any part of the system asks 'which app is this process?' and 'who holds this file, port, device or lock?', naming a process from its cgroup;
  - a session layout in which the compositor and shell sit in a protected group and only apps and agent environments can be ended under memory pressure;
  - camera and microphone reached only through the sound and portal services, which is where their use is seen.
  - Checked on the lab desktop: seatd and logind both active, systemd-oomd active and watching nothing, gamemode's user service enabled.
  - Eight questions for the owner follow; the first three steps of the work (session layout with T085, naming a process, finding holders) do not wait for them
- 2026-12-18T00:37Z asked: Eight choices in the design for the five guarantees (spec 32, section 7). My leaning for each is in brackets.
  - 1. May an app open devices directly (camera, microphone, raw input, USB)?
  - [Never for now: camera only through the portal, microphone only through the sound service; some video-call apps and games that read controllers directly, Steam among them, will not work until we add a per-app switch.]
  - 2. If the desktop itself stops answering, may the system restart it, which closes the open apps' windows? [Only while the user holds the way-back action; automatically after a crash.]
  - 3. When memory runs out, what happens to the app chosen?
  - [Agents and apps with no window are ended at once and you are told; an app with a window is paused and you are asked, then ended after a few seconds without an answer.]
  - 4. How does an app get to start at sign-in? [It asks, and the system asks you at that moment, default no.] 5. May an app keep running after its last window closes?
  - [Only with the background permission; always shown in the indicator.] 6. May an app learn which other app holds a file or a port it was refused?
  - [Yes: name and icon only.]
  - 7. When no app holds the thing, is a plain name for the system part acceptable, such as 'the printing service' or 'another person signed in', with the technical detail behind 'more information'?
  - [Yes.] 8. Do screen recording and location get the same always-visible indicator as the camera and the microphone?
  - [Yes, both.] (1: All eight as you lean; 2: As you lean, except what I note in my answer; 3: Go through them with me one at a time)
- 2026-12-18T01:11Z The owner refined D85 (told to the kit coordinator, recorded in D85): the rule does not apply to our own system apps, the Files app especially. Carried into specs 15 and 32 and the vision.
  - Proposed for the design, not decided: 'our own system apps' are those shipped inside the verified image, listed by the build, so nothing a user installs can claim the exemption;
  - whether all of them or a named few is open (Q200)
- 2026-12-18T02:39Z answered: 1. App will be able to open devices based on the permissions they've requested and that were allowed to them in the initial popup on first open and/or on device-specific request later on, like we discussed before.
  - 2. It is paramount that we build the desktop in a way that this doesn't happen. But yes if it DOES happen we should automatically kill it and restart it after a deadline.
  - 3. We pause apps and open a dialog to ask the user what to kill, like on macOS. 4. Yes. API for that, system dialog, default no. 5. Yes, but only if it shows a status icon.
  - 6. Not more than linux allows today. What I had in mind was more that the system should know so that it can provide this info in system errors/dialogs.
  - 7. Yes. 8. Yes.
- 2026-12-18T02:41Z Owner's eight answers recorded as D173 (decisions/D173-how-the-guarantees-are-kept-eight-choices.md), with spec 32 section 7, spec 15 and Q200 to Q203 updated.
  - Four differ from the coordinator's leaning: an app opens a device directly when it asked and the user allowed it; a stalled desktop is ended and restarted automatically after a deadline;
  - out of memory, apps are paused and the user chooses; an app runs with no window only if it shows a status icon;
  - and apps learn no more about other apps than Linux allows today (the system names the holder in its own messages).
  - Next: sections 1 to 6 of spec 32 brought in line with the answers; the desktop coordinator told what changes for T107 to T111
- 2026-12-18T02:47Z Agent (base/guarantees-spec): bringing spec 32 sections 1 to 6, 8 and 9 in line with D173.
  - Read D173, spec 32, spec 15, D143, spec 03, T085's log and its spec 32 changes on base/memory (which will conflict with this branch in sections 0, 2.1, 2.2 and 9 on merge).
  - Checked upstream: systemd.service watchdog, resource-control ManagedOOM, systemctl freeze, systemd-oomd (kill only, no hook), kernel cgroup freezer and PSI triggers, udev uaccess rules (no keyboards, mice or uinput), evdev grab and revoke, ALSA owner_pid, Flatpak device options
- 2026-12-18T02:50Z Agent: spec 32 brought in line with D173, commit 5262eb8 on base/guarantees-spec (doc only, [skip ci]).
  - Changed: 1.2 (rouge-who for the system only, caller check, system-drawn holder message), 2.1/2.2 (memory guard: PSI, cgroup freezer, session reserve, dialog interface; oomd not the normal path), 2.4, 3.1 (status-icon rule), 3.2 (decided),
  - 4.1-4.4 (devices by permission, device watch required), 5 (watchdog restart automatic; input devices an app holds), 6, 7 (pointers; new for the owner N1-N3; C9-C12), 8, 9. Merging with base/memory (T085) conflicts in spec 32 sections 2.1, 2.2 and 9:
  - keep this branch's 2.2 and base/memory's 2.1.1 and 2.2.1 as subsections
- 2026-12-18T02:51Z Spec 32's sections 1 to 6, 8 and 9 brought in line with D173
  - and merged to main after the coordinator read the rewritten sections (out of memory: a memory guard of ours pauses apps with the cgroup freezer and the desktop asks, since systemd-oomd can only kill; a stalled desktop: the service manager's watchdog; devices: denied unless asked and allowed, the device watch required; Holders for the system only).
  - Coordinator decision C9: T085's oomd settings land as built and become the backstop behind the guard when it exists.
  - Three new questions for the owner (things with no window when memory runs out; no answer to the dialog; virtual input devices)
- 2026-12-18T02:51Z asked: Three follow-up questions from your answers on the guarantees (spec 32, section 7). My leaning for each is in brackets.
  - N1. When memory runs out and apps are paused, what about agents and development environments, which have no window?
  - [They are paused with the apps and listed in the same dialog, by name, so you choose; nothing is ended without asking.] N2. What if nobody answers the dialog (you are away, the screen is locked)?
  - [Apps stay paused until you answer: nothing is lost, and the kernel's own last resort stays underneath. The alternative ends the biggest app after a deadline, which can lose work.]
  - N3. May an app that was allowed input devices also create virtual ones (a virtual keyboard or controller; Steam's controller support does this) and read controllers at the raw level?
  - [Only as a separate line in the first-launch dialog, since such an app can type into other apps.] (1: All three as you lean; 2: I'll answer each in a note)
- 2026-12-21T12:24Z answered: N1. Yes. N2: Yes. N3: I'm not sure that's really needed. Steam will be in a flatpak, so games will run inside the same sandbox and will have access to the virtual devices inside the sandbox without steam needing to create outside the sandbox, right?
- 2026-12-21T12:25Z started
- 2026-12-21T12:25Z Coordinator: the owner's answer read here. N1 and N2 are yes: recorded as D197 (spec 32 sections 2.2 and 7).
  - N3 is not decided: the owner asked whether Steam, being a Flatpak, could keep its virtual devices inside its sandbox.
  - Checked before answering: Flatpak 1.18.6's input permission exposes /dev/input only, and its source says raw and virtual input need all devices; Steam's package on Flathub asks for all devices. A virtual input device is made in the kernel for the whole machine, so today it is not inside any sandbox.
  - Put again with a way to make the owner's picture true
- 2026-12-21T12:25Z asked: On N3, your question: could Steam keep its virtual devices inside its sandbox, so that nothing special is needed? Not as Linux works today, but we can make it so. Today: - A virtual controller or keyboard is not created inside a sandbox. It is created in the kernel, for the whole machine, through one device file. - Everything that reads input devices then sees it, the desktop first. So a virtual keyboard made by an app types into every other app. That was the reason for my separate line. - Flatpak has no narrow permission for this: its own source says virtual and raw input need 'all devices', and that is what Steam's package asks for today. What would make your picture true (ours to build, not built or tried): - our compositor never accepts as a keyboard or mouse a device that an app created. A virtual controller then reaches only programs that read controllers themselves, which is what games do; - each app is shown only its own virtual devices and the real devices you approved for it, not every input device of the machine. With both, Steam and its games share their virtual controllers inside Steam's sandbox, and no extra line is needed in the first-launch dialog. The cost: work in the compositor and in how devices are shown to an app, done with the device approval dialog you already asked for. Until it is built, controller remapping in Steam does not work; plain controllers do, once approved. (1: Build it that way: no separate line, virtual devices stay with the app that made them; 2: Keep a separate line in the first-launch dialog; 3: Never allow virtual devices)
- 2026-12-22T08:08Z answered: option 1 (Build it that way: no separate line, virtual devices stay with the app that made them); That could work... but that seems like a lot of work. Why can't flatpaks create the device in a virtual overlay file system that only them see? Because it's going to be the same problem for programs needing to access HOME no?
- 2026-12-22T08:09Z Coordinator: the owner's answer on N3 read: option 1, recorded as D199 (an app may create virtual input devices, they stay with the app that made them, no line in the first-launch dialog). Not built.
  - The owner's question in the same answer ('Why can't flatpaks create the device in a virtual overlay file system that only them see?') is answered in the record and to the owner: a folder is data and can be overlaid; a device file is a door to the kernel, and the device made behind it is real for the whole machine, so what can be controlled is who may use it.
  - What the first form costs is said there too: a controller turned into key presses no longer reaches a game, unless the compositor delivers an app's virtual keyboard to that app's own windows only (open).
  - The compositor's rule is the desktop coordinator's; told
- 2026-12-23T23:31Z For the capture monitor's design (D173), asked by the desktop for T606:
  - for each capture, what the device's own capture_privacy_indicator says: kernel, none, no such file or not read, and again when it changes
  - for a device made by software, the real devices upstream of it in PipeWire's graph; a program that hands out a new stream of its own breaks the chain, and the answer is then "not known"
  - the memory guard tells the compositor before it pauses apps, or paused apps would look hung (T662)
- 2026-12-26T12:10Z From the desktop (T1614): the music visualizer listens to what the computer plays, never to the microphone. The sign for listening has to judge by what a recording stream is linked to, or it would show while music plays.
- 2026-12-27T15:10Z For the list of what starts at sign-in (D173, spec 32 section 3.2): it has to cover every place from which a person's service manager really loads units and timers.
  - The section names one folder, marked as assumed.
  - To do on the TEST image: read the manager's own search path, put a harmless unit and a timer into each place on it that a person can write to, and check that the list shows all of them, and marks one that carries the name of a unit of the system's.
  - Why now: a user of another immutable Linux reports a program that stayed on the computer through exactly such a unit (https://discourse.nixos.org/t/found-a-backdoor-on-my-nixos-laptop-disguised-as-a-nix-update-service/80793; the account is not verified). Found by the daily reading (T2103).
- 2026-12-28T14:58Z From T1922, for os-coordinator: fcitx5, which the compositor starts for typing Korean and Chinese, needs a limit on its number of threads, from the group that it runs in.
- 2026-12-29T19:22Z A one-page proposal for Q99 is ready for the coordinator, and the rows Q200 to Q202 say what is answered (base/papers 6aabb7ea92).
- 2026-12-29T19:34Z asked: Which action always brings you back to the desktop, whatever an app does (D84, Q99)? You decided that there is one, that no app can block it, and that it works over a full-screen or frozen app. What is open is the action itself. What happens is the same in each choice. The app in front leaves full screen and lets go of the pointer and the keyboard. The windows slide away, and you see the wallpaper, the menu bar and the dock. The same action again brings the windows back. Nothing is closed. The recommendation is a short tap of the Command key alone, since everybody finds it by trying. Its price: games that use that key alone lose it, and it can happen by accident; a second tap undoes it. Command-Escape does not happen by accident, but one has to have learned it. On a touchpad, a swipe up with three or four fingers does the same. (1: Tap the Command key, or swipe up (recommended); 2: Command-Escape, or swipe up; 3: Only the swipe and a key you name)
- 2026-12-31T09:18Z answered: option 2 (Command-Escape, or swipe up)
- 2026-12-31T09:19Z Coordinator: the answer is recorded as D575: Command-Escape, or a swipe up with three or four fingers, always returns to the desktop. Building it is T107, with Kit.
  - Open: the action on a touch screen, and how a person learns of Command-Escape.
