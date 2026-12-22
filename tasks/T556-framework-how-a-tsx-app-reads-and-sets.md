---
id: T556
title: Framework: how a TSX app reads and sets system values (D-Bus services, the sound server)
status: done
owner: painter agent
area: kit
created: 2026-12-22
updated: 2026-12-22T19:15Z
---

## Goal

The menu bar needs values no TSX code can read today: the volume (PipeWire, no D-Bus interface), the players (D-Bus), the brightness (D-Bus and the kernel's files). Settings will need many more: the network, Bluetooth, displays, power, accounts.

The owner decided on 2026-12-22 (D224) that an app is all TSX or all Rust for now. So an app's own Rust beside its TSX is not an answer the coordinator may pick alone.

Three ways, to study with what each costs:

- The framework offers the system's interfaces itself (a D-Bus binding and a small set of typed hooks, in a module loaded only by an app that asks). The Rust is the framework's, the app stays TSX.
- A helper process of ours that an app starts and reads as lines of JSON. Nothing native in the app; a crash of the helper cannot take the app down.
- An app's own Rust for data, loaded by the framework. This is part of what D224 deferred, so it is the owner's to reopen.

What is not known: what Settings needs first (the apps coordinator's list), what a sandboxed app may reach at all (the OS coordinator's ceiling for the session and system buses), the cost of each in memory and start time for an app that uses none of it.

## Done when

- [x] A short written study: the three ways against the bar's four values and Settings' first screens, with measured start time and memory where a prototype is cheap, and what a sandboxed app may reach, from the OS coordinator
- [x] The coordinator's recommendation; a question to the owner only if it touches D224
- [x] Placed before the bar's volume step (T555 step 2) and told to the apps coordinator

## Log

- 2026-12-22T17:53Z The apps coordinator's answer on what Settings needs first (study cases, not a screen order the owner approved): the first read is Battery and Power (presence, level, charging state, time to empty and to full, health and cycle count where reported; no battery told apart from a missing service, after a reconnect too); the first write to try is Sound (the default output, volume and mute, shared with the bar, following changes made elsewhere and reflecting a refusal); brightness for each display is another candidate. Settings stays unprivileged.
- 2026-12-22T17:53Z The OS coordinator's reading for the battery (the interface checked on a machine without a battery, so the values are not): an unprivileged app of the image reads UPower on the system bus directly, with changes as signals and no polling; capacity, cycles, temperature and the two times may each be absent. A sandboxed app cannot reach the system bus at all. History is lost at each restart today and is the OS coordinator's to decide (its T379). So the study's first case is a D-Bus read on the system bus with signals, and its second the sound server, which has no D-Bus interface.
- 2026-12-22T18:08Z assigned: painter agent
- 2026-12-22T18:08Z started
- 2026-12-22T18:08Z Given to the agent that wrote the shell pieces' surface and inspection, free since the menu bar's checks landed. What it has from the other coordinators: there is no D-Bus interface for the volume (PipeWire with its session manager; its command-line tools are in the image); the power service is on the system bus and an in-image app may read it with change signals; a sandboxed app cannot reach the system bus. Settings' first read is Battery and Power, its first write to try is Sound.
- 2026-12-22T18:08Z started
- 2026-12-22T18:14Z Plan and first step.
  - Branch kit/t556-system-values from main at 3d282b1d; the study goes to kit/docs/proposals/system-values.md.
  - The two prototypes are throwaway, under the worktree's gitignored build/t556/, outside kit's workspace, sent to the remote job as an archive; nothing goes into the packages.
  - One outside crate is added, for the prototypes only: zbus 5 (MIT), a D-Bus library in Rust with no C library under it. The licences of everything it brings are listed from cargo's metadata in the job's output before any number is used.
  - Both prototypes make the same read (the power service's display device, its percentage now and at each change signal) against a stand-in service on a private bus in the container, since the container has no system bus and no battery.
  - Measured for four modes of one Node process: nothing, the package imported and nothing asked, the module, the helper; then a PipeWire monitor at rest, for the volume.
- 2026-12-22T18:22Z First prototype job (20261222-181413-6624) built nothing: the prototype's folder had no toolchain file, so cargo had none to choose. It did show the container: dbus-daemon is there; PipeWire, WirePlumber and their tools are not, and were fetched into the job's own scratch (37 packages). PipeWire with a null output ran; WirePlumber did not find its configuration. Both fixed; second job 20261222-182247-bad0 started.
- 2026-12-22T18:28Z Second job (20261222-182247-bad0) gave the first numbers, aarch64, Node 26.15, 3 runs a mode:
  - Way 1, the module: about 4 ms from the call to the first value, 1.2 to 7.8 ms of it the module's load; 4 more threads; about 11 MB more private memory; 19 to 20 wakeups in 10 s at rest.
  - Way 2, the helper: about 5 ms from the spawn to the first value; the app 0 wakeups at rest and about 3.6 MB more; the helper itself 7.8 MB private, 4 threads, 20 wakeups in 10 s.
  - A change reaches the app in about 1 ms either way.
  - The volume's monitor (PipeWire's own pw-dump --monitor): 0 wakeups in 10 s at rest, 0.9 MB private, and it saw a volume change made elsewhere; the sound server itself 0 at rest.
  - Not yet good enough to write down: the 2 wakeups a second come from the D-Bus library's threads, in both ways, and must be found before a number is given; the probe set no MALLOC_ARENA_MAX as the launcher does, so the memory is overstated; the package's import was measured as a dynamic import, which a bundled app does not do. A third job fixes the three.
  - Crates: 102 in the module's closure, 88 in the helper's; every licence MIT or Apache-2.0 or ISC or Unicode-3.0, or a choice that includes one of those. Module 1.79 MB, helper 1.65 MB, stripped, release.
- 2026-12-22T18:41Z Third job (20261222-182856-a031), five runs a mode, with the launcher's malloc setting and the package imported as a bundle does:
  - The app that asks for neither: no module mapped, no child, 0 wakeups in 10 s, private memory within the runs' spread (+0.2 MB against a spread of 1.8 MB).
  - The module: +2.1 MB private, 4 more threads, the first value 3.9 ms after the call (median).
  - The helper: the app +0.8 MB and 0 wakeups; the helper 3.7 MB private and 4 threads; the first value 7.1 ms after the spawn.
  - The 2 wakeups a second, in both: one thread of the D-Bus library's thread pool for blocking work (the blocking crate), which wakes every 500 ms. A fourth job (20261222-184054-c918) reads why it does not end, and tries the same library on a Tokio runtime instead.
  - The volume's monitor: 0 wakeups at rest again; its memory differed between runs (0.9 and 2.8 MB) because the measure may have read the shell around it; measured again, three times, without one.
- 2026-12-22T18:55Z Fourth job (20261222-184054-c918):
  - Why the D-Bus library wakes 2 times a second: its pool for blocking work (the blocking crate, 1.7) keeps an idle thread that waits with a 500 ms timeout and ends only when the pool holds more threads than its limit, so it never ends. It is in zbus's default executor (async-io).
  - The same library on a Tokio runtime instead: 0 wakeups at rest in the app with the module, and in the helper (no thread woke in 10 s; a thread or two of the runtime's pool ended in the window). 77 crates against 102; the module 1.92 MB, the helper 1.78 MB.
  - Memory: the measure's private total counted the Node binary's pages when no other Node ran; the anonymous private memory (Private_Dirty) is the one to read, and the module's adds less than the spread between runs (about 1.5 MB).
  - The volume's monitor, three times: 0 wakeups at rest each time; 0.9, 0.9 and 2.8 MB private.
  - One more short job (20261222-185544-90be) measures the baseline with a stand-in package of the same shape, so that 'an app that asks for neither' is compared with like.
- 2026-12-22T19:12Z The study is written: kit/docs/proposals/system-values.md on kit/t556-system-values, head 4a845e5f ([skip ci]).
  - Fifth job (20261222-185544-90be): an app that imports the package and asks for nothing, against a baseline that imports a stand-in of the same shape, seven runs each: no module mapped, no child, no thread more, 0 wakeups, memory inside the baseline's own spread.
  - Recommendation: the second way, one helper of ours per family of values (power, sound first), on the D-Bus library's Tokio runtime, behind one typed interface that the author's controller hooks read; D224 is not touched, so no question for the owner.
  - The prototypes stay throwaway under build/t556; the slots' build/t556 entries are kept until the coordinator has read the numbers.
- 2026-12-22T19:12Z checked: A short written study: the three ways against the bar's four values and Settings' first screens, with measured start time and memory where a prototype is cheap, and what a sandboxed app may reach, from the OS coordinator
- 2026-12-22T19:15Z checked: The coordinator's recommendation; a question to the owner only if it touches D224
- 2026-12-22T19:15Z checked: Placed before the bar's volume step (T555 step 2) and told to the apps coordinator
- 2026-12-22T19:15Z done

## Result

A TSX app will read and set system values through typed sources of the framework's, fed by a helper process of ours: decision D228, by the kit coordinator on this study. No question for the owner: an app's own Rust (D224) is not needed for it.

The study (kit/docs/proposals/system-values.md, on main) built two throwaway prototypes of one read and measured them: first value in 3 to 15 ms, a change in 0.3 to 5.6 ms, no wakeup at rest in the app or the helper once the D-Bus library runs on Tokio (twice a second for ever on its default executor), and nothing measurable for an app that asks for nothing.

The helper was chosen over a module in the app's process because a fault in the sound server's C library then stays out of the bar, at about the same cost.

Not measured: a real app with a window, x86_64, a real system bus and battery, a write. The build, T570, measures them; it is placed before the bar's volume step.
