---
id: T2159
title: Settings — Let each person turn off checks for network sign-in pages
status: in-progress
owner: apps-coordinator
area: apps
created: 2026-12-27
updated: 2026-12-28T08:36Z
blocked: Waiting for the T372 Settings design and the installed T2160 preference and T1897 desktop menu. Check both accounts through a session restart, then the manual sign-in action with automatic checks off.
parent: T498
---

## Goal

Follow OS T751 and the desktop Wi-Fi work in T1897. Settings changes the signed-in person’s preference. The desktop owns the automatic checks and the separate sign-in window. Cosmos does not handle it.

Start with checks on for a person who has never chosen. When checks are off, keep the manual action in the menu available. A network connection alone says nothing about internet access. Leave the choice of a server to T751.

## Done when

- [x] Agree with Kit on one preference shared with the desktop. Check a first read, a saved off choice, an unreadable choice, a failed write and a second account.
- [ ] After the Settings design review, verify in the installed session that an off choice survives restart, automatic checks stop and an explicit request still works.

## Log

- 2026-12-27T18:22Z started
- 2026-12-27T18:22Z OS proposes an optional time of the last check since boot. Asked which clock to use and confirmed Settings will never schedule checks. Requested one shared preference from Kit.
  - A missing preference at first use and a failure to read a saved choice need separate handling. Leave the choice of a server with OS T751.
- 2026-12-27T18:22Z blocked: Waiting for the per-person preference shared with the desktop through Kit and the Settings design in T372.
- 2026-12-27T18:23Z OS confirmed that an unreadable choice suppresses automatic checks and shows as unknown in Settings. Only a genuinely absent preference starts on.
  - The service reports internet_checked in whole CLOCK_BOOTTIME seconds. It clears that field on every join and wake until a new answer arrives.
- 2026-12-27T18:29Z Kit T2160 will supply one preference through Kit System for both Settings and the network menu. T2161 owns the separate window. The menu waits while locked and checks after unlock.
  - The keyboard example retains a previous value when a file becomes unreadable, and drops a wrong-typed field. Here either path could enable checks when the saved choice is unknown. Asked Kit to publish an explicit unknown even after an earlier successful read.
- 2026-12-27T18:30Z unblocked: Kit confirmed the source will follow its settings helper. Try the Settings controller with generated replies while the shared implementation is being built.
- 2026-12-27T18:30Z assigned: apps-disk-queue
- 2026-12-27T18:30Z started
- 2026-12-27T18:31Z Kit’s shared reader already accepts an explicit unknown after a known value. A missing line instead leaves the old answer in place.
  - The keyboard helper drops an invalid choice. I will compare that case with an explicit unknown and check which old actions can still send a write.
- 2026-12-27T18:33Z Two Settings readers shared one generated helper. Both showed unknown on a failed read after on, including when a save succeeded before the next reading. A second simulated person stayed off, then changed independently.
  - A refused save left the value alone. A lost reply cleared it until a fresh read and stayed unconfirmed. Neither retried. An old action could still send through the bare setter after reopening, while the Settings guard rejected it.
- 2026-12-27T18:34Z I replayed the generated keyboard protocol at 7a5766830. The two runs agreed exactly. An old unguarded action sent one write after reopening. Checking the current reading and retiring the old action stopped it. An explicit unknown cleared both earlier readings even across a successful save.
  - Sent the example to Kit. These are separate test helpers. The real preference, account separation on disk, menu and installed Settings remain to be checked.
- 2026-12-27T18:34Z Repeated the trial on Kit 7a5766830 with the existing shortcut setting standing in for the choice. Both runs agreed. The first unreadable answer stayed unknown. A known absence alone used the on default.
  - The helper needs to distinguish malformed and unreadable choices from absence. The shared reader already handles an explicit unknown. The real preference, account isolation, desktop checks and installed behavior still need verification.
- 2026-12-27T18:34Z blocked: Waiting for Kit’s shared preference in T2160 and the Settings design review in T372.
- 2026-12-27T18:34Z assigned: apps-coordinator
- 2026-12-27T18:46Z Kit confirmed network.settings and the networkSettings writer for T2160. Read isSignInCheckOn from the value. Missing means on, while unknown suspends checks. The Mac and a sandbox have no service.
  - A write ending does not set the displayed state. Wait for a fresh read. Recheck the real helper and two accounts when the candidate arrives.
- 2026-12-27T18:49Z unblocked
- 2026-12-27T18:49Z Kit offered 66f9e69d0 for the real network settings hook. Repeat the first criterion with that candidate while the installed and visual checks wait.
- 2026-12-27T18:49Z started
- 2026-12-27T18:49Z Replaying the first criterion on Kit 66f9e69d0 with the real network settings declaration and hooks. Two independent generated helpers will supply account responses. The earlier keyboard trial stays separate.
- 2026-12-27T18:50Z The network source uses a dedicated network.settings key. An empty value and explicit true both read on. The candidate helper sends unknown for wrong types, failed reads and a nonfolder path.
  - The JS value decoder trusts the helper. I will keep a malformed value and a silent helper as separate controls. The success reply will be held apart from the readback in both orders.
- 2026-12-27T18:51Z On 66f9e69d0 the real networkSettings source and hooks handled two generated readers for A and an independent B. Missing became on, B stayed off, and unreadable cleared both A readers. A refused save and an unavailable save kept the reading.
  - Done before readback left the old value. Readback before done changed both readers while the request was pending. One lost reply led to unknown and a helper restart. A sent six requests and B one, without retries.
- 2026-12-27T18:52Z Both final runs agreed on Kit 66f9e69d0. Retired Settings callbacks sent no writes, even before the next render. A retained bare setter in the control sent one after reopening. A missing helper gave noService.
  - The Rust watcher suppresses duplicate output. Simulated silence after done kept the extra submission guard waiting. Avoid waiting indefinitely to edit again. Only readback changes the displayed choice.
  - The generated helpers do not establish persistence or account separation on disk. T2160 covers the native checks. The installed session and design criterion stays open.
- 2026-12-27T18:52Z checked: Agree with Kit on one preference shared with the desktop. Check a first read, a saved off choice, an unreadable choice, a failed write and a second account.
- 2026-12-27T18:52Z assigned: apps-coordinator
- 2026-12-27T18:52Z I repeated the network hook trial on 66f9e69d0. One deliberate loss and three orderly stops left no helper running. The first criterion covers the generated accounts.
  - The actual helper must report unknown for a broken preference. Releasing a pending action after its reply and reading the displayed value are separate because repeated values can be silent.
- 2026-12-27T18:52Z blocked: Waiting for the T372 Settings design and the installed T2160 preference and T1897 desktop menu. Check both accounts through a session restart, then the manual sign-in action with automatic checks off.
- 2026-12-27T19:06Z Kit reported passing native network preference checks on arm64 and x86_64 at 784d355e5. Its system package matches the hooks we exercised on 66f9e69d0. A successful write still needs a reading before Settings changes what it shows.
  - The network check itself (T751), design and installed account checks remain open.
- 2026-12-27T20:25Z The network preference landed in 7da88782c. I compared the system package with 66f9e69d0 used for the two simulated accounts. Only an unrelated app service changed. The installed session, menu and visible control still need checking.
- 2026-12-28T08:14Z D453 permits a network check during initial setup. The signed-in account’s choice remains separate. The preference is on main in T2160. I checked both Settings design branches and asked the T372 designer to add Check for sign-in pages under Network.
  - Start on only when the preference is absent. A read failure leaves it unknown and automatic checks off. The manual action remains available. Verify with T2161 once installed.
- 2026-12-28T08:20Z The T372 designer accepted Check for Sign-In Pages for Network in iteration 9. The design will show the initial on state, the unreadable case and the option to sign in manually. Owner review and the installed test remain open.
- 2026-12-28T08:36Z Read the T372 iteration 9 draft. The Network page now includes Check for Sign-In Pages, initially on, and explains that manual sign-in remains available. A separate canvas example shows an unreadable choice and says automatic checks are paused.
  - This is a source check of the draft with sample data. The control still needs design approval and an installed test with the shared preference and sign-in window.
