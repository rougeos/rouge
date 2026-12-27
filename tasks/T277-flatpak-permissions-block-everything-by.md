---
id: T277
title: Flatpak permissions: block everything by default, then an audit of each one (A keep, B tweak, C remove)
status: done
owner: coordinator
area: os
created: 2026-12-21
updated: 2026-12-26T23:01Z
---

## Goal

The audit the owner asked for on 2026-12-21 (D184): 'I refuse the existing Linux behavior as the default. Let's start from a "block everything" philosophy.

We'll audit every permission and decide whether: A. It's acceptable to restore current flatpak behavior.

B. It's acceptable to keep the permission, but the behavior should be tweaked. or C. We should remove it altogether.'

Produce the table the owner rules on:
- every permission a Flatpak app can be given on our image,
- static (what a manifest declares: files, devices, sockets, shared namespaces, features, names on the two buses, environment, persistent folders, and anything else Flatpak's metadata knows) and dynamic (every portal),
- each with what it gives on our image (measured, extending test F8 of spec 03 section 5),
- who asks for it (how many apps on Flathub, and which well-known ones),
- what breaks without it,
- and a proposed A,
- B (with the tweak) or C.

And the mechanism: how 'everything blocked unless we allowed it' is enforced so that it fails closed, a permission kind we never listed included.

## Choice

Your rulings are recorded (D190). Five points are left. Each is short.

P1. Other bus names (G2): what they are used for.
A bus name is how an app talks to another program of the session. What Flathub's apps ask for most, in order:
- the app menu in the menu bar (about 1,060 apps) and the tray icon (about 490);
- settings of the KDE and GNOME desktops (about 930): useless on Rouge, harmless to drop;
- notifications (390) and the keyring (230): both have a portal instead;
- network folders through GNOME's file service (140): we have our own plan for SMB;
- "do not sleep while I play a video" (110); "show this file in the file manager" (90);
- media keys and "now playing" (about 30);
- then a long tail of one desktop's own services (calendar, online accounts, phone link).
My lean: a short list that we serve ourselves (app menu, tray, media keys, do-not-sleep, show-in-file-manager, portals) and nothing else. An app that names anything else starts and loses that one feature.

P2. X11 apps (G3). Yes: Xwayland is exactly the "B" I meant.
The one choice: one Xwayland shared by all X11 apps, or one per app.
Shared is simple, but X11 apps can then read each other's keys and windows (never those of Wayland apps).
One per app closes that, and costs a process per X11 app and work in our compositor.
My lean: one per app, by first release, as you said.

P3. Keys and cards (G6). I agree: no SSH agent, GPG agent or shared keyring for apps.
Two things I would still keep:
(a) the per-app secret store. It is inside the app's sandbox in effect: the system gives each app one key of its own, and the app encrypts its own passwords with it. Without it, apps store login tokens in plain files.
(b) smart cards (51 apps, browsers first): identity cards and company cards. A card is hardware, so it cannot live in a sandbox. I would treat it as a device: allowed after a yes. Not for first release.

P4. Portals (G11).
The "settings" portal does not open Settings. It lets an app read the appearance: light or dark, accent colour, fonts. Without it apps cannot follow dark mode. My lean: given.
Moving a file the app already has to the trash: my lean, given.

P5. The first-launch dialog (D143, your decision of 15 December).
It shows every permission an app asks for, each with a switch, and you said: "everything defaults to yes for now".
With "block everything" as the philosophy, do the switches still start on?
My lean: they start on for what is in the dialog (user folder, notifications, network), except sound recording, which starts off.
(D26 was your decision of 10 December that an app gets the whole user folder by default; your G9 answer, "on request (yes/no)", replaces it with the switch.)

1. All five as you lean
2. As you lean, except the points I name in my answer
3. I will answer point by point

Lean: 1

## Answer

- 2026-12-21T12:08Z option 3: I will answer point by point; P1: Yes, short list that we accept. Have me review that full list at some point. P2: One per app. P3: Per app sounds good. But yes, smart card will be needed at some point, and also we'll have an equivalent of iCloud Keychain, so we'll need to allow apps to store data there if they want. P4: Yes, let's provide apps with the info they need. I'll let you review exactly what's in it, and if anything needs further review. P5: What the switch start on will partly depend on app provenance (store, signed by us as verified, that kind of things). Dangerous permissions could start off by default.

## Done when

- [x] The list of permission kinds is complete against Flatpak's own documentation and source at our version, and against the portals in the image
- [x] Each row measured on our image where it can be, and marked not measured where it cannot
- [x] The mechanism for the default block proposed and tried in a VM with three real apps from Flathub: what they get, what breaks
- [x] The table put to the owner in groups they can rule on, and their rulings recorded in spec 03

## Log

- 2026-12-21T02:44Z started: Delegated agent started: reading Flatpak's source at the pinned version, F8 and its probe; then the list, the measurements, the mechanism
- 2026-12-21T02:46Z VM for the measurements: build/mac-vm-audit, SSH port 2296, TEST image of base run 50499104287 (newest green on main; nothing under Flatpak changed since).
  - Sources read at the pins: Flatpak 1.18.6 (7a986ba) with our two patches applied, xdg-desktop-portal 1.22.1 (1d20fad), bubblewrap 0.13.1
- 2026-12-21T03:02Z Baseline measured on the image (no permission): own user/pid/net/ipc/mount namespaces but the host's UTS and cgroup namespaces;
  - 8 device nodes; /sys/block, bus, class, dev, devices readable (the disk list, the NIC's MAC); the machine-id; the kernel command line;
  - a forged journal entry (identifier 'sudo', priority critical) accepted; io_uring allowed by the seccomp filter;
  - ptrace, perf, keyctl, user namespaces refused. Flathub counts done from public data: raw metadata of all 3,434 catalog apps (x86_64 and aarch64 summaries) and installs last month.
  - Running the 28 row apps now.
- 2026-12-21T03:19Z VM rows: 28 test apps probed (build/flatpak-audit/vm/out). Notable findings are in the audit document (build/flatpak-audit/audit.md, not tracked);
  - one of them looks like a fault in Flatpak itself and is kept out of this public file until the owner says whether it is reported to that project first.
- 2026-12-21T03:21Z Trial (b), per-app system overrides generated from metadata against an allowlist: closes every kind incl. bus names at install (HostCommand and systemd escapes gone);
  - an update that adds org.freedesktop.systemd1=talk is live before any regeneration (escape measured).
  - Trial (d), our launcher passing --sandbox plus its own set:
  - the app gets no data dir under --sandbox, and from inside it Spawn on the Flatpak portal (always reachable) starts a sub-sandbox with every manifest permission (devices=all, session-bus, system bus), which then escapes with HostCommand (measured). (d) fails open;
  - direct flatpak run also bypasses it.
- 2026-12-21T03:39Z Three Flathub apps (mpv, Firefox, VS Code, aarch64) run in the VM under the default block emulated with overrides: with nothing granted all three start;
  - mpv plays a test source but no audio or network; Firefox renders about:blank headless, web fails (no network, portal frontend times out);
  - VS Code --version and extensions work, flatpak-spawn --host refused.
  - With network+pulseaudio+wayland re-granted: mpv plays audio and a web file, Firefox renders a web page; GPU lost because these apps ask devices=all, not dri.
  - Coordinator's additions: a runtime's [Context] and bus policies are dropped (read: flatpak_app_compute_permissions resets them; measured with a runtime asking for everything), but its [Environment] (LD_PRELOAD measured) reaches every app on it;
  - flatpak run --runtime= swaps in any installed runtime and --devel grants ptrace/personality with no manifest permission (measured).
  - No place in Flatpak metadata for a reason; portals Background, Account and Inhibit take an app-given reason.
  - Building a patched Flatpak (option c) into the VM is over an hour: not attempted; (c) is designed and read, not tried.
- 2026-12-21T03:42Z checked: The list of permission kinds is complete against Flatpak's own documentation and source at our version, and against the portals in the image
- 2026-12-21T03:42Z checked: Each row measured on our image where it can be, and marked not measured where it cannot
- 2026-12-21T03:42Z audit.md written (build/flatpak-audit, gitignored): 109 rows (58 askable incl. runtime/extensions/run flags/user override, 19 baseline, 32 portals), 12 groups with a lean each, the mechanism compared (a, b, d tried; c designed, not built), recommendation (c) a ceiling patch with (a)+(b) as stopgap.
  - Items 1 and 2 checked; item 3 partly: (c) is not tried in the VM (patched Flatpak build is over an hour), so left unchecked for the coordinator. Item 4 is the coordinator's.
  - Rulings not written anywhere.
- 2026-12-21T03:44Z asked: The audit is done: 109 things an app can get on our image, in 12 groups, each measured where a VM without a desktop allows.
  - Your ruling for each group: A keep Flatpak's behaviour, B keep with a change, C remove.
  - My leans, with what each costs on Flathub (3,434 apps counted): G1 Leaving the sandbox (the whole session or system bus, running commands on the host, owning another program's bus name): C, never, for any app, ours included.
  - Cost: 155 apps ask to run host commands; VS Code loses its host terminal and terminal apps do not work as store apps; development goes through dev environments.
  - G2 Other bus names: B, a short list of ours (tray, app menu, media keys, portals); the system bus C, replaced by read-only portals.
  - Cost: about 600 apps name something outside the list and lose that feature. G3 Display: Wayland A; X11 C for now.
  - Cost: 710 apps are X11-only and would show no window (VLC, Krita, KiCad, FreeCAD), until we give each such app an isolated X server of its own, which I would plan as B later.
  - G4 Graphics card A; sound playback without a question, recording only after a yes (B); the raw PipeWire socket C (camera and screen go through their portals).
  - G5 Network: B, granted when declared and shown in the first-launch dialog; later, no reach into services on this computer (today an app with network reaches them: measured).
  - G6 SSH agent, GPG agent, smart cards, the keyring: B, only after a yes; secrets through the per-app portal.
  - G7 Devices: 'all devices' C, turned into the graphics card only (679 apps ask for it, Firefox, Chrome and Steam among them, and keep working that way);
  - game controllers, virtual machines, Bluetooth, USB: B, ask. G8 Debugging other processes and 32-bit code: B, ask, for developer tools and games; 32-bit only after a fault we found is fixed.
  - G9 Files: as today (D26: the user folder; everything else through the file chooser). Cost: 847 apps ask for the whole home or host and get the user folder only.
  - G10 What every app sees about the machine with no permission (network card address, machine model, disk list, the machine's ID; it can also write system log lines under any name): B, hide them, low priority.
  - G11 Portals: B, a list of which answer without asking (notifications, settings, network status, trash) and which ask (camera, location, screenshot, screen recording, background, USB).
  - G12 Our own apps and our shared framework are under the same limits as anyone's: yes.
  - D26 is untouched. D143's 'everything defaults to yes for now' means every B row above is granted at first launch unless the person says no; say if you want that changed too.
  - The full table with the measurements is build/flatpak-audit/audit.md.
  - (1: All twelve as you lean; 2: As you lean, except the groups I name in my answer; 3: I will answer group by group, or let us discuss)
- 2026-12-21T03:45Z Coordinator: read the audit's summary, groups and mechanism whole and spot-checked three claims against its logs and the source. The twelve groups are put to the owner on this task.
  - The mechanism does not wait for the rulings: stage 1, a ceiling inside Flatpak (a third patch of ours), is being built and tried by the same agent on base/flatpak-ceiling, each measured escape as a check seen to fail first;
  - both outside readers before it merges
- 2026-12-21T03:51Z Stage 1 of the mechanism (c) started on branch base/flatpak-ceiling: the ceiling patch (our third Flatpak patch) written: 4 files, about 500 added lines of which about 340 are code;
  - above the 200-300 estimate because of the strict reader asked for (per-kind validation of every value, root-owned regular file through no symlink via openat2, grant files under /var/lib, a size bound).
  - Building it next.
- 2026-12-21T04:03Z reworded: The audit is done: 109 things an app can get on our image, in 12 groups, each measured where a VM without a desktop allows.
  - Your ruling for each group: A keep Flatpak's behaviour, B keep with a change, C remove. My leans follow, with what each costs on Flathub (3,434 apps counted).
  - G1. Leaving the sandbox (the whole session or system bus, running commands on the host, owning another program's bus name). Lean: C, never, for any app, ours included.
  - Cost: 155 apps ask to run host commands; VS Code loses its host terminal and terminal apps do not work as store apps; development goes through dev environments. G2. Other bus names.
  - Lean: B, a short list of ours (tray, app menu, media keys, portals); the system bus C, replaced by read-only portals. Cost: about 600 apps name something outside the list and lose that feature.
  - G3. Display. Lean: Wayland A; X11 C for now.
  - Cost: 710 apps are X11-only and would show no window (VLC, Krita, KiCad, FreeCAD), until we give each such app an isolated X server of its own, which I would plan as B later.
  - G4. Graphics card and sound. Lean: graphics card A; sound playback without a question, recording only after a yes (B); the raw PipeWire socket C (camera and screen go through their portals).
  - G5. Network. Lean: B, granted when declared and shown in the first-launch dialog. Later: no reach into services on this computer (today an app with network reaches them: measured).
  - G6. SSH agent, GPG agent, smart cards, the keyring. Lean: B, only after a yes; secrets through the per-app portal.
  - G7. Devices. Lean: "all devices" C, turned into the graphics card only (679 apps ask for it, Firefox, Chrome and Steam among them, and keep working that way).
  - Game controllers, virtual machines, Bluetooth, USB: B, ask. G8. Debugging other processes and 32-bit code.
  - Lean: B, ask, for developer tools and games; 32-bit only after a fault we found is fixed. G9. Files. Lean: as today (D26: the user folder; everything else through the file chooser).
  - Cost: 847 apps ask for the whole home or host and get the user folder only.
  - G10. What every app sees about the machine with no permission (network card address, machine model, disk list, the machine's ID; it can also write system log lines under any name).
  - Lean: B, hide them, low priority.
  - G11. Portals. Lean: B, a list of which answer without asking (notifications, settings, network status, trash) and which ask (camera, location, screenshot, screen recording, background, USB).
  - G12. Our own apps and our shared framework are under the same limits as anyone's. Lean: yes. D26 is untouched.
  - D143's "everything defaults to yes for now" means every B row above is granted at first launch unless the person says no; say if you want that changed too.
  - The full table with the measurements is build/flatpak-audit/audit.md.
  - (1: All twelve as you lean; 2: As you lean, except the groups I name in my answer; 3: I will answer group by group, or let us discuss)
- 2026-12-21T04:06Z Ceiling patch (0003) built (aarch64) and tried in the VM, with a strict ceiling:
  - all 10 escapes measured in the audit reproduce on the unpatched Flatpak (bus escapes of trial a x2, per-user override, run flags, FLATPAK_SYSTEM_DIR, update adding a name, Spawn from --sandbox, owning a portal name, --devel, --runtime=) and are blocked with the patch.
  - Reader checks: 13 bad ceiling files (missing, not root's, group/other-writable, symlink, unknown kind or name, two spaces, no final newline, wrong header, bad bus name, over 1 MiB) and 4 bad grant files each grant nothing and say why at start;
  - a good grant file adds its line. Two faults found and fixed on the way (an unterminated read buffer; a bus name capped to nothing still got a proxy).
  - Next: the TEST image's ceiling against today's behaviour, then the CI part beside F8.
- 2026-12-21T04:19Z The TEST image's ceiling (most kinds OPEN-ANY) against today's behaviour, all 28 one-permission audit apps on the patched Flatpak:
  - every row as before except features=multiarch on aarch64, which the aarch64 list does not grant;
  - other differences were the test machine's own (unique bus names, instance ids, a stand-in socket).
- 2026-12-21T04:20Z Committed 2e429636 on base/flatpak-ceiling (signed) and pushed: patch 0003 (4 Flatpak files, 506 lines added), the TEST ceiling element and lists, os/tools/flatpak-ceiling-lint with its self-test in the lint job, F9 beside F8 in the accounts tests, os/docs/flatpak-ceiling.md.
  - F9 tried alone in the VM: all 9 escapes and the 2 reader checks fail on the unpatched Flatpak, all pass with the patch. Waiting on the base run.
- 2026-12-21T04:46Z answered: G1: Remove. G2: What is this usually used for? G3: Could X11-wayland be an option here? We'll probably have to do B from first release. But not a blocker right this second. G4: Yes for GPU.
  - Sounds playback yes, sound recording with permission. Raw pipewire, no for now. Some audio apps might need later we'll see. G5: Yes for network access, but no permission to change network settings.
  - G6: Things like that will be within dev environments, or within an app's sandbox. I don't think we should provide a system one, unless you have a clear use case for it? G7: GPU yeah.
  - Specific input device: yes (but we'll have a dialog to approve devices, to prevent USB attacks, like macOS). Storage devices: through the picker/special permissions.
  - G8: Debugging other processes: no. We'll see how we handle that as part of dev environments (we might let you link flatpak apps with a given dev env, and that app can then control what happens inside, including debugging processes).
  - G9: User folder on request (yes/no), or through file picker. Apps will have the home within their sandbox. G10: Yeah, let's not expose what doesn't NEED to be exposed.
  - G11: Notifications should require permission (as part of the initial app launch dialog, and through a one time dialog if not approved at first, like others). Settings: is it to open the settings?
  - Otherwise no. Network status: sure. G12: We'll see. Some apps might need more. We'll also default allow everything our apps need. Not sure what D26 and D143 are. Ask me again more specifically.
- 2026-12-21T04:48Z asked: Your rulings are recorded (D190). Five points are left. Each is short. P1. Other bus names (G2): what they are used for. A bus name is how an app talks to another program of the session.
  - What Flathub's apps ask for most, in order:
  - - the app menu in the menu bar (about 1,060 apps) and the tray icon (about 490);
  - - settings of the KDE and GNOME desktops (about 930): useless on Rouge, harmless to drop;
  - - notifications (390) and the keyring (230): both have a portal instead;
  - - network folders through GNOME's file service (140): we have our own plan for SMB;
  - - "do not sleep while I play a video" (110);
  - "show this file in the file manager" (90);
  - - media keys and "now playing" (about 30);
  - - then a long tail of one desktop's own services (calendar, online accounts, phone link).
  - My lean: a short list that we serve ourselves (app menu, tray, media keys, do-not-sleep, show-in-file-manager, portals) and nothing else.
  - An app that names anything else starts and loses that one feature. P2. X11 apps (G3). Yes: Xwayland is exactly the "B" I meant. The one choice: one Xwayland shared by all X11 apps, or one per app.
  - Shared is simple, but X11 apps can then read each other's keys and windows (never those of Wayland apps). One per app closes that, and costs a process per X11 app and work in our compositor.
  - My lean: one per app, by first release, as you said. P3. Keys and cards (G6). I agree: no SSH agent, GPG agent or shared keyring for apps. Two things I would still keep:
  - (a) the per-app secret store. It is inside the app's sandbox in effect: the system gives each app one key of its own, and the app encrypts its own passwords with it.
  - Without it, apps store login tokens in plain files.
  - (b) smart cards (51 apps, browsers first): identity cards and company cards. A card is hardware, so it cannot live in a sandbox. I would treat it as a device: allowed after a yes.
  - Not for first release. P4. Portals (G11). The "settings" portal does not open Settings. It lets an app read the appearance: light or dark, accent colour, fonts.
  - Without it apps cannot follow dark mode. My lean: given. Moving a file the app already has to the trash: my lean, given. P5. The first-launch dialog (D143, your decision of 15 December).
  - It shows every permission an app asks for, each with a switch, and you said: "everything defaults to yes for now". With "block everything" as the philosophy, do the switches still start on?
  - My lean: they start on for what is in the dialog (user folder, notifications, network), except sound recording, which starts off.
  - (D26 was your decision of 10 December that an app gets the whole user folder by default; your G9 answer, "on request (yes/no)", replaces it with the switch.)
  - (1: All five as you lean; 2: As you lean, except the points I name in my answer; 3: I will answer point by point)
- 2026-12-21T04:48Z checked: The table put to the owner in groups they can rule on, and their rulings recorded in spec 03
- 2026-12-21T04:48Z Coordinator: the owner's rulings on the groups recorded as D190 and in spec 03 section 5: G1 removed; G4, G5, G7, G8, G9, G10 and most of G11 ruled; X11 by the first release.
  - Not ruled and so blocked: 32-bit code, virtual machines, Bluetooth, raw USB. New open question Q175: the system's dialog that approves a device before anything may use it.
  - Five points asked again in plain words: other bus names (with what Flathub's apps ask for, counted from the audit's saved metadata), one X server or one per app, the per-app secret store and smart cards, the settings portal and the trash, and whether the first-launch dialog's switches start on
- 2026-12-21T05:06Z Following D190: the TEST ceiling now states the rulings instead of keeping Flatpak's behaviour (one file for both architectures).
  - Given: network, Wayland, sound, dri, a private /dev/shm, the Documents and Flatpak portals, the file chooser, the network monitor. In a #yes block (no dialog can say yes yet): ~/user, notifications.
  - In an #open block (asked again): five session bus names and the other desktop-portal interfaces. All else refused.
  - To express it the patch gained three things: desktop-portal interfaces one at a time (portal) beside whole portal services (portal-service), a ceiling wildcard covering the names under it, and 'all devices' given as dri.
  - The lint refuses #open and #yes blocks on a product image. Rebuilt; F9 extended to check each; trying in the VM.
- 2026-12-21T05:13Z Base run 50727425532 on 2e429636 (the first version, OPEN-ANY list): green in 48.9 min, all jobs; F9 PASS on x86_64 in accounts O; the lint reported the TEST list's OPEN-ANY lines as open and passed the product image with no ceiling. D190 version (f27770db) tried in the aarch64 VM: F9 fails on the unpatched Flatpak (9 escapes, reader and finer grants) and passes with the patch; F5's greedy app and its three sub-sandboxes work under the new TEST list (~/user, its data, /dev/dri). Pushing it for a second run.
- 2026-12-21T06:03Z Base run 50733604337 on f27770db (the D190 list): green in 46.9 min, all jobs. F1-F7 and F4 pass under the new TEST list, F8 recorded, F9 PASS on x86_64; the lint reports the TEST list's 32 #open/#yes lines and passes the product image (no ceiling). Not yet done for item 3: the three real Flathub apps under the ceiling. Stage 1 ready for the two outside readers; the base.yml push entry is to be restored at merge.
- 2026-12-21T06:05Z Coordinator: the agent's stage 1 report read, and the patch read line by line (715 lines, four files of Flatpak): the strict reader, the intersection of each kind, the bus proxy's rules for the portals, the two places it is applied. I found no fault, which for a mechanism of this kind is not a verdict: both outside readers are reading the patch, the TEST list and the format's document now (from an empty folder outside the repository, the project's name replaced)
  - branch base/flatpak-ceiling, two runs green (50727425532, 50733604337)
  - not merged before both readings are ruled on
  - still open in this task: three real apps from Flathub under the ceiling (item 3)
- 2026-12-21T06:16Z Coordinator: both outside readings of stage 1 read and ruled on. The first read correctness and declined the search for ways past the ceiling (not worked around); the second did that search. No memory fault; the strict reader and the grant files' opening held up
  - must fix, each with its check seen to fail first: Flatpak's built-in grant of an app's own bus name is outside the ceiling, so an app installed under a portal's or a system service's name would own it; one wildcard line on the TEST list let any app take another media player's name; one flag opened both kinds of portal; the graphics-card fallback undid a person's explicit refusal; folder names that resolve through a file any program of the person can edit; a reader that can hang on a wrongly installed file; the bus proxy's portal rules tightened to exact paths
  - accepted and documented: an app can read the properties of every portal interface (camera present, screen-cast source types), because the bus proxy cannot filter arguments
  - with the same round: three real Flathub apps under the ceiling (item 3)
  - the agent is resumed with the list; one round, one run
- 2026-12-21T06:25Z Review 1 round started on base/flatpak-ceiling: main merged in (product-absent and base.yml kept both sides).
  - The checks for M1, M3, M4, M5, M6 and M7, and M8's path rules, are in F9's guest step. On the current patch in the VM, 11 of them fail as they should: an app under org.freedesktop.portal. owns its id; portal OPEN-ANY opens the Documents portal; portal-service OPEN-ANY and a user-dirs name and a portal line that is no interface name are accepted; an explicit no to dri is undone and dri's own condition lost; a FIFO in the ceiling's place hangs a start until killed (20 s); the desktop portal answers an interface on another object and Request.Close on a session object.
  - The empty policy list of M6 cannot be seen from outside (Flatpak's own save skips an empty list), so it has a code fix and no check.
  - M2 counted in Flathub's metadata: 126 apps own an MPRIS name outside their id and lose it. M1's rule touches no Flathub id (0 of 4,224).
- 2026-12-21T08:15Z Coordinator: the agent had been stopped on one command since 06:26Z (the folder check tried as root in the build machine, chained with a removal in the scratch folder): the command was not running anywhere and the agent's transcript had not moved for 110 minutes, most likely a permission question nobody saw. The stall watch caught it at 100 minutes, and my message of 07:45Z could not reach it (a message waits for the agent's next tool round, which never came). Stopped and resumed with its context; its nine modified files were intact, nothing lost. Lesson for the watch: when an agent is silent past the limit, read its transcript's last entry at once instead of sending a message and waiting another round
- 2026-12-21T08:15Z Where review 1 stands (stopped about 110 minutes on a command that never returned; resumed).
  - M1: failing check written and seen to fail (an app under org.freedesktop.portal. owned its id); fixed in the patch, passes in the VM.
  - M2: the MPRIS wildcard is out of the TEST list; seen before (an app took another player's name), after (refused, its own name kept). 126 Flathub apps own an MPRIS name outside their id and lose it.
  - M3: failing checks written and seen to fail; fixed, both pass (portal OPEN-ANY no longer opens Documents; portal-service OPEN-ANY is a parse error).
  - M4: failing checks seen to fail (an explicit no to dri undone, dri's own condition lost); fixed, both pass.
  - M5: failing check seen to fail; fixed, the user-dirs names are a parse error that says why.
  - M6: FIFO seen to hang a start 20 s until killed, now refused at once; EINTR retry, free(NULL), buffer after the checks, interface-name check (seen to fail, passes) and the empty policy list fixed. The empty list cannot be seen from outside, so it has no check.
  - M7: failing check seen to fail (an edited name= showed another app's grant); fixed. The after-check ran under a wrong ceiling and is being run again.
  - M8: path rules in the patch; the two failing checks seen to fail, both pass. Not yet tried on real apps.
  - M9: not started beyond scripts (a stand-in portal backend for the VM).
  - M10: lint refuses the raw buses on a product image and fallback-x11 without x11; a folder check and tmpfiles lines for the grants folder are written. The folder check's root trial is not done yet.
  - D1 to D5: written in os/docs/flatpak-ceiling.md and the TEST list's comments; D3's answer goes in the report.
  - Next: commit now, M7 rerun, the folder check's trial, then M9. Push expected in about two hours.
- 2026-12-21T08:15Z M10 closed: the lint's folder check tried as root on a tree under build/: a good tree passes; a group-writable /usr/share/rouge and a grants folder made 0777 by tmpfiles are each refused. Its run on each image is in the lint job of base.yml.
- 2026-12-21T08:19Z M1 to M8 closed in the VM: F9, judged by accounts.py's own logic, is False on the patch before this round (its 11 review checks each seen to fail, M7's included: an edited name= showed another app's devices=all grant) and True on the fixed patch (all 11 pass, no escape, the TEST list keeps an app's own MPRIS name and refuses another's).
  - Next: M9, three real Flathub apps in a larger VM.
- 2026-12-21T08:37Z M9 done as far as a VM without a desktop allows (TEST list, fixed patch; the real xdg-desktop-portal 1.22 with a stand-in backend that answers the chooser with a file in ~/user and records notifications).
  - GTK (org.gnome.TextEditor's sandbox, GNOME 51 runtime, headless display): GTK 4's own file dialog called OpenFile, the Response signal came back on its request object, the file was read; GLib's own notification reached the backend through the Notification portal. The app itself started; its window actions are not on the bus, so its own Open was not driven.
  - Qt (org.kde.kwrite, KDE 6.11, offscreen): KWrite's own Open action, triggered over its bus, called OpenFile and got the Response; whether it then loaded the file is not seen. Settings.ReadAll failed only because the stand-in backend has no Settings.
  - Electron (im.riot.Riot): starts headless (17 processes, its sandbox through the Flatpak portal's Spawn); its chooser and notifications cannot be triggered without a window: not judged.
  - M8's narrow rules carried every call and answer seen; nothing needed more.
  - What each loses, from their metadata: the editors their host folder access (only ~/user), ipc, the gvfs and KDE settings names, and UDisks2 on the system bus; Element raw PipeWire (calls and screen share), the keyring folder, X11, ipc and com.canonical.Unity. All three lose the IBus portal (org.freedesktop.portal.IBus is not listed), so input methods would not reach them.
- 2026-12-21T08:37Z Pushed 623616e8 to base/flatpak-ceiling at 08:37Z (the merge of main and this round). Waiting for its base run with an end: 60 minutes, until about 09:40Z.
- 2026-12-21T08:44Z Both pushes at 08:37Z and 08:40Z failed at once as a workflow file issue: the lint job's "Lint and measure" script had reached 21,085 characters, past GitHub's limit of 21,000 for a step's script (main's own is 20,060).
  - The ceiling's image check is now a step of its own. Pushed again; waiting with an end of 60 minutes.
- 2026-12-21T09:48Z Run 50762855890 (003f6413): every job green but accounts O, where SV9 failed: its app was given /run/rouge-example and the host by command-line flags, which the ceiling now caps. F1 to F7, F4 and F9 PASS, F8 recorded; the ceiling's image step reports the TEST list and root's folders on rouge, rouge-nvidia and rouge-test.
  - SV9 now asks with the flag and is allowed by a grant file of its app (root's, removed after); its default check is unchanged. Tried first in the VM under the TEST list: with no flag, or a flag and no grant, or a grant and no flag, the folder is not seen; with flag and grant it is, for the folder and for the host.
  - os/docs/service.md says how an app is given a service's socket now. Main merged (the journal cursor, D3's limits).
  - Pushed b728bccf at 09:48Z; waiting with an end of 60 minutes.
- 2026-12-21T10:33Z Run 50773585549 (b728bccf) green in 41.3 minutes, every job. F1 to F7, F4, F9 and SV9 PASS, F8 recorded.
  - Review 1 round done: M1 to M10 in, D1 to D5 written. Ready for the coordinator; the base.yml push entry for this branch is to be removed at merge.
- 2026-12-21T10:35Z Coordinator: the fix round read (the patch's changes line by line: the own of the app's id against reserved and listed names, the portal rules per object, the dri case, the reader's non-blocking open, flatpak info's id from the deploy's ref) and run 50773585549 read: green, 41.3 min, F1 to F9 and SV9. Rulings on what the agent left with me:
  - D3: yes, a product image gets a ceiling with only its header, with the product's list (after P1 to P5); not in this merge
  - the IBus portal stays off the list: input methods reach apps through the compositor's text-input protocol, which is the desktop's to build; told to its coordinator
  - item 3 stays open for the Electron app, whose chooser needs a window: it is judged on the dev image once the desktop can show one
  - merged to main with no second outside round: what changed is the readers' own findings, each with its failing check
  - the step 'Lint and measure' is at 20,060 of GitHub's 21,000 characters: the next addition moves its script into a file (T320)
- 2026-12-21T10:36Z Coordinator: merged to main at 847f901f (the mechanism, the TEST list, the lint, F9). The branch and its cache entries are deleted. A slip of mine, with no loss: my push of the merge was refused because main had moved, and my command went on to delete the branch a minute before the rebuilt merge landed; the branch's head (b728bccf) is an ancestor of main. Still open here: item 3 for the Electron app, and the owner's five points
- 2026-12-21T11:39Z Coordinator: main's run 50781808702 on the merge (847f901f) is green, every job, F9 and SV9 included; the lab and dev tags moved to it and the Release was replaced
- 2026-12-21T12:08Z answered: option 3 (I will answer point by point); P1: Yes, short list that we accept. Have me review that full list at some point. P2: One per app. P3: Per app sounds good. But yes, smart card will be needed at some point, and also we'll have an equivalent of iCloud Keychain, so we'll need to allow apps to store data there if they want. P4: Yes, let's provide apps with the info they need. I'll let you review exactly what's in it, and if anything needs further review. P5: What the switch start on will partly depend on app provenance (store, signed by us as verified, that kind of things). Dangerous permissions could start off by default.
- 2026-12-21T12:10Z started
- 2026-12-21T12:10Z Coordinator: the owner's five answers read here and recorded as D196 (spec 03, the tracker, the vision's line on a synchronized keychain; D143's 'everything defaults to yes for now' no longer a rule).
  - P1: a short list that we serve, the full list to be reviewed by the owner (Q179, T345).
  - P2: one X server per X11 app.
  - P3: the per-app secret store kept; smart cards at some point; a synchronized keychain that apps may store in (Q180).
  - P4: the appearance settings given; I review exactly what the portal hands out (T345). The trash is not named in the answer: read as given, to be confirmed in that review.
  - P5: a switch's start depends on where the app comes from; dangerous permissions could start off (Q141, Q142).
  - The product's list waits for the review. This task stays open for its item 3 only
- 2026-12-22T00:51Z assigned: coordinator
- 2026-12-22T00:51Z blocked: No agent is on it. The mechanism is on main; the one open item is the trial with three real Flathub apps under the ceiling (M9). It waits for a slot after the containers work; the core-apps trial ran two Flathub apps under the ceiling on 2026-12-22 (T288), which is not this item
- 2026-12-23T16:44Z OS coordinator: item 3. Calculator, Firefox and mpv run on the lab PC's desktop under the ceiling, each with its window.
  - The Electron app waits for our own file dialog (the portal service, T341): its chooser is what is to be judged, and it is judged once, with the dialog that ships.
- 2026-12-26T23:01Z Three real apps from Flathub under our limits, on the test PC and not in a VM: a recorder (Tenacity), a voice chat (Mumble) and a browser (Chromium). All three start, draw, play and record.
  - Each keeps: the network, sound, the screen, the graphics card, and the person's own files in the user folder.
  - Refused to each: every device (asked by two), shared memory with other programs, the old screen system X11, the sound server's direct way.
  - Refused to one: the whole home folder, the shared temporary folder, printing's socket, the shared keyring, the battery, Bluetooth and network names, a name of its own on the bus.
  - What breaks: the voice chat is silent until its sound system is changed by hand (T1827). Its notifications and the browser's do not appear, which is known (T1733).
  - What was not tried: printing, a game controller, a camera, a page that opens a Bluetooth device.
- 2026-12-26T23:01Z checked: The mechanism for the default block proposed and tried in a VM with three real apps from Flathub: what they get, what breaks
- 2026-12-26T23:01Z unblocked
- 2026-12-26T23:01Z done

## Result

The rules for what an app may reach are ruled on by the owner, built, and tried with real apps. What is left has tasks of its own: a person's answers (T1733), the camera (T1545), direct sound (T1827).
