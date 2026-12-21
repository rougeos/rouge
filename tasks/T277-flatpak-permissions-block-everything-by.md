---
id: T277
title: Flatpak permissions: block everything by default, then an audit of each one (A keep, B tweak, C remove)
status: in-progress
owner: agent (OS, delegated)
area: os
created: 2026-12-21
updated: 2026-12-21T04:20Z
blocked: waiting for the owner's answer
waiting: the owner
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

The audit is done: 109 things an app can get on our image, in 12 groups, each measured where a VM without a desktop allows.

Your ruling for each group: A keep Flatpak's behaviour, B keep with a change, C remove.
My leans follow, with what each costs on Flathub (3,434 apps counted).

G1. Leaving the sandbox (the whole session or system bus, running commands on the host, owning another program's bus name).
Lean: C, never, for any app, ours included.
Cost: 155 apps ask to run host commands; VS Code loses its host terminal and terminal apps do not work as store apps; development goes through dev environments.

G2. Other bus names.
Lean: B, a short list of ours (tray, app menu, media keys, portals); the system bus C, replaced by read-only portals.
Cost: about 600 apps name something outside the list and lose that feature.

G3. Display.
Lean: Wayland A; X11 C for now.
Cost: 710 apps are X11-only and would show no window (VLC, Krita, KiCad, FreeCAD), until we give each such app an isolated X server of its own, which I would plan as B later.

G4. Graphics card and sound.
Lean: graphics card A; sound playback without a question, recording only after a yes (B); the raw PipeWire socket C (camera and screen go through their portals).

G5. Network.
Lean: B, granted when declared and shown in the first-launch dialog.
Later: no reach into services on this computer (today an app with network reaches them: measured).

G6. SSH agent, GPG agent, smart cards, the keyring.
Lean: B, only after a yes; secrets through the per-app portal.

G7. Devices.
Lean: "all devices" C, turned into the graphics card only (679 apps ask for it, Firefox, Chrome and Steam among them, and keep working that way).
Game controllers, virtual machines, Bluetooth, USB: B, ask.

G8. Debugging other processes and 32-bit code.
Lean: B, ask, for developer tools and games; 32-bit only after a fault we found is fixed.

G9. Files.
Lean: as today (D26: the user folder; everything else through the file chooser).
Cost: 847 apps ask for the whole home or host and get the user folder only.

G10. What every app sees about the machine with no permission (network card address, machine model, disk list, the machine's ID; it can also write system log lines under any name).
Lean: B, hide them, low priority.

G11. Portals.
Lean: B, a list of which answer without asking (notifications, settings, network status, trash) and which ask (camera, location, screenshot, screen recording, background, USB).

G12. Our own apps and our shared framework are under the same limits as anyone's.
Lean: yes.

D26 is untouched.
D143's "everything defaults to yes for now" means every B row above is granted at first launch unless the person says no; say if you want that changed too.

The full table with the measurements is build/flatpak-audit/audit.md.

1. All twelve as you lean
2. As you lean, except the groups I name in my answer
3. I will answer group by group, or let us discuss

Lean: 1

## Done when

- [x] The list of permission kinds is complete against Flatpak's own documentation and source at our version, and against the portals in the image
- [x] Each row measured on our image where it can be, and marked not measured where it cannot
- [ ] The mechanism for the default block proposed and tried in a VM with three real apps from Flathub: what they get, what breaks
- [ ] The table put to the owner in groups they can rule on, and their rulings recorded in spec 03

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
- 2026-12-21T04:19Z The TEST image's ceiling (most kinds OPEN-ANY) against today's behaviour, all 28 one-permission audit apps on the patched Flatpak: every row as before except features=multiarch on aarch64, which the aarch64 list does not grant; other differences were the test machine's own (unique bus names, instance ids, a stand-in socket).
- 2026-12-21T04:20Z Committed 2e429636 on base/flatpak-ceiling (signed) and pushed: patch 0003 (4 Flatpak files, 506 lines added), the TEST ceiling element and lists, os/tools/flatpak-ceiling-lint with its self-test in the lint job, F9 beside F8 in the accounts tests, os/docs/flatpak-ceiling.md. F9 tried alone in the VM: all 9 escapes and the 2 reader checks fail on the unpatched Flatpak, all pass with the patch. Waiting on the base run.
