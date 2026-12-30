---
id: T852
title: Settings — Control automatic app updates
status: in-progress
owner: t643-preview-window
area: apps
created: 2026-12-23
updated: 2026-12-29T12:17Z
blocked: The confirmed setting controller is on main at 911b4bab1. Waiting for T372 design review and installed checks. T1330 covers reading the setting separately.
parent: T498
---

## Goal

The owner chose automatic app updates by default in T516 (D410). Show the service’s current value and let the person change it. Explain when staged versions take effect. The setting covers the Store itself.

Use sample data to design the pending and unavailable states. Keep a missing reading distinct from a disabled setting. The system service owns the value.

## Done when

- [ ] Review the setting with the owner in the Settings design. Show on, off, pending, failed and unavailable readings without changing the system.
- [ ] Verify changes and externally changed values against the real service on both targets. Restart Settings and verify it uses the confirmed service value.

## Log

- 2026-12-23T14:18Z OS proposes Settings and SetUpdates. While a change is pending, show it as pending. Use the saved value in the reply, including when different from the request. A lost reply requires a new reading. Watch also carries external changes. A missing value stays unknown.
- 2026-12-23T15:47Z started: Checking the automatic update setting against generated service replies in isolation. Kit owns the Settings design in T372. No system changes or modifications to the pending design.
- 2026-12-23T15:48Z The Settings design already separates Update Apps Automatically from updating idle apps. This trial concerns the first setting only. Stage B gives Watch and SetUpdates no common sequence. A delayed Watch snapshot could otherwise undo a newer confirmed value.
  - Testing one observer shared by Settings windows and a new subscription boundary when resolving a write. A lost reply needs a distinct Settings read.
- 2026-12-23T15:50Z The first nine cases passed with generated replies through the real Kit controller function and two nonvisual hook consumers. Both shared one Watch and a single pending write. A refused save restored the confirmed reading. A different saved value prevailed over the request.
  - Service loss and an unreadable saved setting produced separate states. A timeout or dropped answer triggered one Settings read and zero repeat writes. Old observations and closures were ignored after close and reopen.
- 2026-12-23T15:50Z OS confirms a fresh Watch is read under the same lock as writes. A lost SetUpdates may already be in its first snapshot or finish later. Both cases exposed a premature confirmation from Settings alone.
  - The revised controller stays unsettled after that one-shot reading until the new Watch answers. Both timings passed, including a delayed prior observer, multiple subscribers, and repeated identical job snapshots. An explicit On or Off from an unreadable state also remained unknown on refusal.
- 2026-12-23T15:51Z Strict TypeScript and 12 nonvisual cases passed. Replay with bash build/t852-updates/repeat. The trial uses Kit’s controller and public result types. Stage B replies, timeouts and subscription ordering were simulated. No system or design change.
  - Kit needs ordered, cancellable Watch subscriptions with a fresh initial answer and distinct service failures, unsent requests and lost replies. Sent the state mapping and suggested wording to Apps for T372.
- 2026-12-23T15:51Z blocked: Waiting for the Settings design in T372 and actual automatic update operations in the OS service and Kit. Both installed targets remain unchecked.
- 2026-12-23T15:51Z Replayed all 12 controlled cases with strict types. Shared the wording and state transitions with Kit for T372. OS confirms the replacement Watch starts with a current snapshot and orders later changes. The trial keeps a lost save unsettled through the separate Settings read and never repeats the write.
- 2026-12-23T15:56Z Reviewed the states with Kit T372. Off or unreadable pauses automatic app updates, including while away. The service currently supplies only the main switch. Keep the additional scheduling preference a design proposal. Manual updates are separate.
- 2026-12-24T05:35Z T1254 requests the shared Watch and SetUpdates calls from Kit. T516 at 9b99af1b5 specifies that after an uncertain answer the first snapshot of a new Watch supplies the current setting. Use that instead of the earlier separate trial read.
- 2026-12-24T05:40Z Replayed T1255 against generated values. Use the saved setting returned by SetUpdates. After an uncertain result start a new Watch and use its initial reading. Never repeat a write on reconnect.
  - Two readers shared one stream. Removing three separate reads preserved the number of subscriptions and writes. OS confirmed the 30 second allowance for SetUpdates. Kit T1254 has the request.
- 2026-12-24T05:43Z Kit T1254 now supplies Watch and SetUpdates in 58dc1475c. T1260 prepares the independent controller with these methods. The design and installed checks remain here.
- 2026-12-24T05:50Z T1260 uses the public Kit methods at 58dc1475c. Two Settings readers shared the one Watch and saw no extra render on job progress. With an uncertain result there was one write and one new stream. All 41 Settings tests passed with a generated service.
  - Supply one appUpdates(appsService) at the Settings root. Keep generated or unavailable values in previews. Kit has the integration notes for T372.
- 2026-12-24T08:19Z blocked: T516 is on main. Awaiting T372 design review, the combined Kit build and installed checks on both targets. T1330 covers reads separately.
- 2026-12-24T08:57Z blocked: The confirmed setting controller is on main at 911b4bab1. Waiting for T372 design review and installed checks. T1330 covers reading the setting separately.
- 2026-12-24T09:43Z T1366 compared Settings and Store across closing and reopening during a save. Each deliberate press submitted one request. A save already admitted can complete after the page closes. A new Watch reads the result before a second choice. Keep the checking state on reopen.
- 2026-12-24T12:49Z T1450 passed with the real service on a disposable arm64 guest. Settings sent one request to turn updates off. Store and a fresh Settings process agreed. A separate client restored the setting, and both readers and a new process saw the change. The owner’s settings were untouched. T372 and x86_64 remain.
- 2026-12-28T01:51Z For the next design round, T2275 found that a shared engine update can leave an app at the same version. In the T372 description, say open apps use the update next time they start. No setting or automatic policy changed.
- 2026-12-29T04:18Z In the T372 preview, SavedSwitchRow puts the normal explanation back in detail after saving. When T1630 lands, apply isStatus to the saving and refusal messages only. Keep the label on the switch. Check that the ordinary explanation returns quietly and keyboard focus stays on the switch.
  - When the service is unavailable, try Check Again as one action row with isAction and onPress. Keep the service explanation visible. Omit the nested button, chevron and isStatus on the pressable row. A missing reading still needs the two explicit choices.
- 2026-12-29T12:17Z T2609 covers a lost Watch, a lost save reply and a save that the service never received. The controller has no mounted page yet. Once connected, check the setting across a service restart in the installed app. Both open pages should read the confirmed answer without sending another save.
