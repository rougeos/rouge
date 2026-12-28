---
id: T498
title: Settings — Connect the approved Settings layout to a live system setting
status: in-progress
owner: apps-coordinator
area: apps
created: 2026-12-22
updated: 2026-12-28T12:23Z
blocked: The T372 design, approved screen integration and a clean installed app following real UPower changes still need verification.
parent: T118
---

## Goal

Kit is designing the layout in T372. Start with one real setting or status, such as battery state from OS T379. Keep provider experiments in T489 separate.

## Done when

- [ ] The approved screen follows real changes and handles missing hardware or an unavailable service.
- [ ] Check the running app from a clean installation on main.

## Log

- 2026-12-22T17:52Z Sent the first live read to Kit T556 and OS T379 using the T372 prototype. Battery presence, level, charging state and estimated time come first. Health and cycle count depend on hardware. Keep absent hardware distinct from an unavailable service.
  - Suggested the default sound output, volume and mute as a write example shared with the menu bar. The Settings design and screen order are still open. History and per-app estimates need separate OS review.
- 2026-12-22T17:54Z OS T379 confirmed that an unprivileged in-image app can read UPower on the system bus and follow PropertiesChanged. Tested the interface on the lab desktop with no battery. Actual battery readings and laptop support still need hardware checks.
  - Treat missing estimates, health and cycles as unknown. Show partial or absent history honestly. History does not survive restarts today and there is no per-app recorder. Keep charge-limit writes separate.
- 2026-12-22T19:15Z Read D228 and the T556 proposal. For the design, model a battery source that can be unknown, unavailable, absent or reporting values. Reconnection must restore the actual state. Missing times, health or cycles stay unknown.
  - For sound, distinguish a missing output from an unavailable service. Show the last confirmed volume and mute state and keep refusal feedback separate.
  - The owner requested design only in T372. The layout and ordering of apps are still open. T570 will provide the framework sources. No live Settings change yet.
- 2026-12-22T22:25Z Verified Kit T570 on main at f18dc3d3. The Settings controller can read useSystemValue(power.battery) from @rouge-kit/system. The earlier study called this source power.displayDevice.
  - A missing helper leaves the value unknown. An unreachable power service gives noService. Working service with no battery gives isPresent false. Keep unavailable individual readings undefined and preserve a real zero.
  - OS T571 will add the helper to the image after Files. T379 tracks history. T372 is still a design round and T118 keeps the choice of the next app open.
- 2026-12-22T23:39Z Verified sound.output and useSystemWrite on main at 32af5281e. Keep the confirmed volume and mute values visible while writes are pending. Distinguish a missing output from an unavailable service.
  - The volume read can exceed 1 with amplification. Writes accept 0 through 1. OS T571 has started adding the helper to the image. The Settings design remains with Kit in T372.
- 2026-12-22T23:57Z Reviewed the local OS T571 branch at 6a24ee9a6. The pinned Kit package finds the helper beside the native module. Battery and sound each distinguish a missing device from an unavailable service.
  - Sent OS two cases where the image check accepts a value the Settings package cannot use, a boolean protocol number and a numeric mute flag. OS has yet to run the check on an image.
- 2026-12-22T23:59Z Verified both corrections on the local OS branch at de01772e7. The image check requires protocol 1 as an integer and mute as a boolean or null. OS reports 13 sample lines checked. Image timing remains unmeasured.
- 2026-12-23T01:55Z Verified Kit ed7230fc on main. A sound write that times out after two seconds returns unavailable with optional detail. Keep showing the last confirmed value.
  - The helper tracks up to 256 nodes. If it cannot track the default output, its state can be unknown even with the service running.
  - The current image trial pins 0b640296, which predates this change. No app change is required.
- 2026-12-23T11:03Z The owner in T607 on 2026-12-23
  - “Yes, let’s have a comprehensive battery/power panel in settings.”
  - Keep the first live battery reading as a starting point. Coordinate the full panel with Kit T372 and OS T379.
- 2026-12-23T11:58Z assigned: apps-t498
- 2026-12-23T11:59Z started: Tracing the first live battery read through Kit and the Settings design in T372.
- 2026-12-23T12:00Z Traced the live source to Kit T570. OS T571 passed its image check with the helper installed.
  - Kit T372 is still in design review. Its prototype expects a complete battery record or none, so an unavailable service could look like missing hardware.
  - The Settings controller will distinguish unknown, no service, no battery and a present battery with partial readings.
- 2026-12-23T12:02Z Added useBatteryStatus under apps/settings/src. Only the battery state carries readings, with missing fields left undefined.
  - Sent the state mapping to Apps and Kit for T372. The existing preview remains with Kit.
  - Generated the Settings lock entry offline with the coordinator’s approval. No new packages were installed.
- 2026-12-23T12:02Z Kit confirmed the four states and owns the preview in T372. Missing history or last-full time leaves the live level visible. A missing health figure omits only that row.
  - The Apps coordinator is serializing local checks due to memory pressure. Requested a slot for the type check and a nonvisual controller test.
- 2026-12-23T12:03Z Targeted strict TypeScript check passed. The controller test passed on one live Kit subscription with a simulated helper.
  - Covered a desktop, discharging, service loss, charging at zero after reconnect, partial readings, an unknown response and unsubscribe. No hardware or visual checks.
- 2026-12-23T12:03Z Found a Kit issue on quick reopen using simulated helper streams. A late exit from the first helper reset the new reading to unknown and started a third helper.
  - The second helper’s input stayed open after unsubscribe. Sent the reproduction to Apps and Kit. No app workaround.
- 2026-12-23T12:04Z Signed local commit 23251e6d6 on kit/t498-app holds the controller, its nonvisual test and the Settings workspace dependencies.
  - Strict type check, the Settings test, Kit’s controller structure check, the matching lock entry and git diff --check passed.
  - No push, workflow, preview registration, visual review or device check. T372 owns the screen. T379 tracks history and power features.
- 2026-12-23T12:04Z blocked: Controller ready for Apps review. Screen integration waits on Kit’s T372 design round.
- 2026-12-23T12:05Z Two limits from reading the Kit helper. A failed initial bus connection waits until the helper is restarted. A missing presence property maps to false.
  - Sent both to Kit and Apps. The controller follows Kit’s published state.
- 2026-12-23T12:13Z Reviewed the controller in 23251e6d6. It preserves partial readings and distinguishes no service from no battery. T790 tracks late exits from a prior subscription and missing presence information. T372 still owns the layout.
- 2026-12-23T12:13Z blocked: The read-only controller is reviewed. Awaiting the T372 design and T790 subscription fix for integration.
- 2026-12-23T13:20Z unblocked: Checking the read-only T498 controller with T793, the replacement for T790, on generated input in isolation.
- 2026-12-23T13:20Z The public battery status type is unchanged in T793. The helper now emits unknown when UPower omits presence. Its TypeScript subscriber ignores a retired helper’s lines and exit. Checking the exact controller from 23251e6d6 with the package from 54253417a.
- 2026-12-23T13:21Z Two checks passed with generated streams through the actual Settings controller and the T793 TypeScript subscription. The old subscription failed the same check when a late line replaced 51% with no battery.
  - Ten quick returns ignored retired lines and exits. Only a current exit restarted after one second. The final input closed. Current values distinguished no service, no battery, unknown, partial readings and level changes including zero.
  - Missing presence is unknown at the T793 helper boundary, confirmed by reading the Rust code and injecting that message. A malformed value line lacking isPresent still reads as no battery, outside the helper contract. No helper, hardware or desktop ran. Logs are in build/t498-subscriptions/.
- 2026-12-23T13:21Z blocked: The T372 design, approved screen integration and a clean installed app following real UPower changes still need verification.
- 2026-12-23T22:02Z After Kit T1037 lands, import key and wait_for from driving on the next edit to the provider checks. The existing imports remain supported.
- 2026-12-24T00:38Z Owner, T601, 2026-12-24 UTC
  - “Also, we’ll have a setting to disable automatic brightness. Also: we’ll remember keyboard brightness per user.”
- 2026-12-24T00:39Z Use the shared setting requested in Kit T1137. Where T601 offers automatic adjustment, the switch covers the display and keyboard together. Keep the last manual keyboard level in the service for use without a sensor or when automatic adjustment is off. Dimming and manual keys remain available.
- 2026-12-24T05:41Z OS delivered the power service on main at 1291708fd for the next test and development builds. GetState, SetPreferences and Subscribe support the switch through Kit T1137. Hardware without a sensor still needs manual brightness.
  - A working switch on a supported installed system remains unverified.
- 2026-12-24T07:41Z Kit T1137 is on main at 057d1b9e4. T1319 connects the controller. Screen integration stays with the approved design. The service on main still needs testing on a machine with a sensor.
- 2026-12-24T08:57Z Automatic brightness landed in 9f0b7bebd. T1319 covers the controller. T372 still needs design review before integration and an installed Settings window.
- 2026-12-26T12:49Z D430 sets the computer’s idle sleep defaults to 10 minutes on battery and 30 minutes plugged in. Settings needs a control for each power source. Both apply to every account. OS will provide the interface. Closing the lid follows a separate rule.
- 2026-12-26T12:52Z Clarification from OS on D430. Sharing the two settings across accounts is a proposal. Never is decided only for plugged in. For battery, offer times unless the owner settles otherwise in T090.
- 2026-12-26T18:14Z T1751 follows the sleep times supplied by T090. The Watch method returns both durations at once and again after a change. Only Settings consumes this API, so keep its description in the app.
- 2026-12-26T22:56Z Reviewed OS T1813 against T372. The proposed first stage covers the account list, display name, language and keyboard. An ordinary account needs only its own row. Asked OS to clarify removal when sign-in state is missing and how all readers hear of a change in rights.
  - The design currently offers to show a recovery key again. Propose New Recovery Key… in the next design round, explaining when the old one stops working. OS will ask the owner who sees a new account’s first key. First setup stays under D528.
- 2026-12-26T22:58Z OS confirmed the first stage of T1813 will replace each affected account list on a change of rights or coverage even if the target account revision is unchanged. Each row describes the reader’s current rights. Withhold removal of another account until the sign-in state is known.
  - T1826 checks these changes in two windows. The app data switch in T1607 has separate rules.
- 2026-12-26T23:58Z Kit T1809 will distinguish a request that was never sent (unavailable) from one sent without a confirmed result (unknown). T1853 compares both in appearance and automatic brightness. Show the value read back and keep an unknown result distinct.
- 2026-12-26T23:58Z Read Kit’s password field proposal T1825 at 4ab9ea818 against T1813. The handles cover Change Password, Add and the administrator switch. Asked Kit to clear dependent fields when the account or rights change, and to apply the same checks on Return as on a button press.
  - The proposed five-minute expiry and initial omission of reveal work for these callers. The proposed key display must keep confirmation tied to one attempt. Who sees a new account’s first key remains open.
- 2026-12-27T00:00Z T1853 distinguished lost replies from unsent changes through both controllers on Kit 3b47780c0. A later matching value does not establish whose change it was. Read refusal.kind directly in the proposed appearance caller. The earlier brightness reading remains visible while the subscription stays silent.
- 2026-12-27T00:00Z D248 and the agreed field interface landed in 3b29930af. The first design can use a stand-in for the handles. Kit T1825 still has to implement the field and delivery, with outside reviews for both. No account change has run in Settings.
- 2026-12-27T00:09Z T1856 used only empty and matching flags. Changes of rights in another window could invalidate an action without changing the chosen row’s revision. Recheck current access at submission. Keep any answer tied to the original visit. The private trial also retired drafts on unrelated readings. Revisit that before adopting it.
- 2026-12-27T02:16Z D436 calls for common controls to appear when a supported accessory connects. Leave room in the T372 layout. Device and feature selection await OS T1911. The current design round and first live setting stay unchanged.
- 2026-12-27T07:03Z OS T1813 has the account list and ordinary changes on its tenth combined branch. Account removal and password changes remain in development. T1990 checks the Settings feedback with simulated answers.
  - An early reply means the service did not check the input. The service supplies the wait in seconds, separate from lock and sign-in. A successful reply to removal of one’s own account says only that removal has begun. Kit owns the field and the wire format (D248).
- 2026-12-27T07:30Z I checked the OS T1813 draft 70aec8497. The page must use the current allowed actions and handle a low memory refusal on any call. A successful reply to removal of the current account is the start. Leave the window up while the session ends. The last administrator cannot remove that account.
  - The second stage still awaits OS review and delivery. Kit’s public network reader already distinguishes an absent service and an unknown reading (T898, T1897).
- 2026-12-27T07:33Z OS T1937 plans to add an optional withdrawal detail to the system update report. Existing fields stay unchanged. The current Settings sources do not parse that report directly. Check the shape with Kit when work on the system update page starts.
- 2026-12-27T08:57Z The account list and Change landed in cea48e6ac (T1813). A person can request changes to their own display name, language and keyboard. Password changes and account removal are still pending on main. Keep the installed Settings checks open.
- 2026-12-27T10:01Z T2021 checked the existing Kit reader and a simulated Settings list against the third stage of T1813. Show the sign-in name if the display name is missing. A recovered account can still have actions.
  - When one administrator became the last, their own row lost removal and the administrator action at the same revision. Derive controls from each new list. Check the published examples after the OS and Kit updates.
- 2026-12-27T15:30Z OS published 90c7e62ba with network management and SetPassword and RemoveOwn for the signed-in account. I checked both method signatures in the published source. Other-account removal and administrator changes are in the next build. Access from installed Settings remains to be checked.
- 2026-12-27T16:29Z The account service on main at fc0859799 now supports Remove and SetAdministrator. Its new lists and the Kit examples match byte for byte. Add, NewRecoveryKey and Confirm remain unavailable.
  - Check the controls against these lists independently of design review. Wait for the published image before testing a real service.
- 2026-12-27T16:44Z I compared the two stage-three examples on main. Only the allowed actions changed on the signed-in row at revision 7. Refresh the controls from each new list. Keep a recovered account visible by its sign-in name.
  - One published entry permits removal with unknown sign-in state. The remove call requires the warning the person saw. Do not treat an unknown state as signed out. Verify notification delivery and stale confirmations on the installed system before relying on them.
- 2026-12-27T16:50Z Once memory pressure eased I repeated the Kit reader run. All 14 examples and both windows matched the original trace byte for byte. The explicit reread does not establish how quickly automatic updates arrive.
- 2026-12-27T17:11Z OS accepted the stale press case for T1607. Send the account ID, displayed revision and desired value. A stale request to enable editing returns changed. Read again and require a fresh press. A newer revision alone cannot prevent disabling.
  - Show the saved state separately from whether the person can change it. Serialize requests and reread after a lost reply. The administrator prompt belongs to the desktop. The OS change is in development.
- 2026-12-27T17:24Z T2145 passed all 23 generated cases. I checked the proposed call against a72bd1006. Keep an old success with its operation. A switch reading alone cannot settle a lost reply.
  - Kit T2144 has the OS examples. The installed service and desktop confirmation remain separate checks.
- 2026-12-27T17:28Z D443 leaves the first permission request to the desktop. For a confirmed new installation, try showing when permissions will be requested in place of switches. Only give that explanation if the app requests access.
  - An unreadable or missing service is not proof of a first start. Asked OS and Kit which reading confirms the state. The proposed wording is open.
- 2026-12-27T17:38Z OS corrected the first permission dialog guidance after checking both interfaces. The saved answer can belong to an earlier install. The two services identify different folders. Neither the list of permission names nor the old answer identifies a first start.
  - Use Apps.Access for requested permissions and keep first start unknown until OS supplies a current installation reading. Do not show the first start explanation on that evidence alone.
- 2026-12-27T17:40Z OS proposed first_start in Apps.Access for the current installation, including reinstalls that kept data. It can be false when the service is switched off. Treat first_start_missing, neither field and a failed request as unknown.
  - Requested asks from the same service. A present empty list means no permission is declared. Until the list exists, avoid promising a dialog or duplicating the mapping from Flatpak. Both fields await delivery.
- 2026-12-27T17:48Z T2152 confirmed a successful change only describes the setting. Files learned of it later in a separate process. Do not claim all editing has stopped in other windows when an off request succeeds. A delayed earlier success did not displace a later on reading.
- 2026-12-27T19:07Z The T2170 candidate reads the preferred language order and regional formats. When a saved language has alternatives, OS requires clearing the alternatives in the same edit to return to the computer language. Check this with the existing Settings form and keep a regional format change separate.
- 2026-12-27T19:16Z T2173 passed 18 generated service cases and 27 earlier form checks using b4426fca6. If the computer language conflicts with a saved order, let the person review and explicitly clear it. Keep regional formats unless the person also changes them.
  - After a late save, compare the latest draft with the new saved order. Even putting the original order back may be a new edit. Check the actual session after sign-in before showing a saved language as active.
- 2026-12-27T20:54Z OS group 14 landed in 8cfe21dde. I compared the account list and service with the candidate used for T2173. Both files match.
  - Use the account ID, displayed revision and chosen value for app data changes. The non-administrator confirmation still needs the Kit dialog. The language and format changes still need a sign-in check on the published image.
- 2026-12-28T01:14Z T2205 landed the shared screen lock delay in Kit. T2267 will exercise it with a disposable provider while T372 remains in review.
- 2026-12-28T01:20Z T2267 verified the automatic screen lock controller against a disposable provider. Only a successful reading with no choice means the ten-minute default. Preserve explicit durations, even outside the menu, and Never. Disable edits while the reading is missing.
  - The native helper and installed behavior remain to check after the design round.
- 2026-12-28T01:33Z Kit plans to export ScreenSettings and ScreenWrite from the system package in its next integration. Keep inferring the type until the public exports land.
- 2026-12-28T01:38Z I checked 814e05b7c in the Kit integration. The system package now re-exports ScreenSettings and ScreenWrite there. Use them after it lands.
- 2026-12-28T02:19Z In T372 the Reset App button has no handler. When connecting the app settings page, include a reset question and protect the final reset action with the same destructive confirmation as Uninstall (T2281).
- 2026-12-28T02:51Z The Settings design handoff for T372 keeps regular controls and Section groups. Battery appears as Power without a battery. Storage includes Backup. Check the installed brightness control with T1137. The review remains open.
- 2026-12-28T02:51Z assigned: apps-coordinator
- 2026-12-28T03:11Z Confirmed the public ScreenSettings and ScreenWrite exports beside screenLock.settings on main at 3631de379. Use them for the T2267 controller when connecting the approved form. The installed lock and reset checks remain open.
- 2026-12-28T05:56Z D450 (T2079) keeps microphone and camera separate. Kit’s InstalledAccess already reads asks and isFirstStart. The image’s Answers list currently has only notifications and files. Keep Settings driven by Access for the installed copy and Answers for saved choices.
  - When the OS reports capture requests, compare an app that records with one that only plays sound. Check the first launch after reinstall and withdrawing access while recording. The live check still needs T1733, T2299 and the approved T372 design.
- 2026-12-28T06:07Z The sixteenth base merge 8277486f4 includes session language and region (T172) and desktop 47 with automatic lock (T2205). When the Settings controls are connected, check a newly opened app in the same session and after signing in again. The new language and formats take effect at the next sign-in.
  - Check the ten-minute default, an explicit interval and reset on the installed system. A successful save alone cannot demonstrate the screen locked.
- 2026-12-28T07:31Z The lead coordinator decided in D452 that the microphone permission covers only microphone input. Recording the computer’s own audio will need its own question in T2320.
  - In the T2299 trial check silence before answering, microphone input alone after approval and withdrawal while playback continues. No change to the review layout.
- 2026-12-28T07:55Z Read the proposed Reasons(id) call in OS 5080a9d98 (T2299). About is unchanged. Attribute the localized line to the app. The package supplies it and the system has not verified it. The service selects one line of up to 120 characters with an English fallback.
  - Check a missing reason and a reason without a matching request. Use Access for the installed app’s requests and Answers for the saved choices. Wait for the interface on main and a matching image before the installed check.
- 2026-12-28T08:44Z T2334 will need a per-app Settings switch for allowing devices on the home network to reach the app (D454). Kit owns the prompt. A program listening on all addresses has not given consent. The switch also covers UDP where the service cannot infer when to ask.
  - Wait for the OS interface and the Kit design before integrating. Keep this separate from checking internet access in T2159.
- 2026-12-28T09:55Z For later Settings screens, read D462 and T2344. Only an administrator can forget a saved network. Follow the account at the screen for Wi-Fi and the current network for its hardware address. The service changes are pending. Keep this separate from the automatic sign-in check in T2159.
  - In the revised T826 design, Settings has no list of forwarded ports. Distinguish retrying a command after linking from reopening an app for its folder and engine access. When unlinking, explain that folder access can last until the app closes. Settings can read why a session ended after reconnecting.
- 2026-12-28T10:07Z OS shared the revised Settings calls for T2344. Use the saved network’s available actions when drawing Forget, handle refusal if administrator status changes and show the network-specific address only when supplied.
  - For T2351, Settings will offer the startup system and delay when two systems are installed. Wait for OS to share the interface. Track developer mode and environments with T2352, T2353 and T2357.
- 2026-12-28T10:13Z The owner changed the saved Wi-Fi rule in T2224 at 10:09 UTC. Use the same removal rules as Bluetooth. Pairing belongs in Settings. An administrator can remove another account’s item after a warning. Other people can remove their own or obtain administrator approval for another account’s item.
  - Asked OS and Kit how to present ownership and approval for both. Kit 55 adds network.joinWithPassword. Pass a field handle and keep passwords out of application state.
- 2026-12-28T10:23Z Reviewed the OS drafts. D465 applies to both Wi-Fi and Bluetooth. Treat unknown ownership like another person’s item. A stale selection requires a refresh. Until the system prompt arrives, explain when an administrator is needed.
  - For T1813 keep the pending account connection only until confirmation or leaving the screen. Asked for a system presentation of the one-time key. The person needs to see which details the administrator still knows.
  - T2351 proposes 1–60 seconds and a default only on a two-system machine. T2352 distinguishes an unknown developer setting from off. Switching it off need not mean every environment has closed.
- 2026-12-28T10:25Z OS clarified the T2344 reply. On changed, call ListSaved again. A new saving of the same network has its own ID. Approval will belong to the system prompt. The D465 rule is in spec 17 at 858e7846b.
- 2026-12-28T11:13Z D466 adds a VPN page. Let the person choose one provider and decide whether to stay offline if it fails. Access from other devices to this person’s apps is a separate switch. Both switches start off. T1114 follows T2143.
  - D467 adds location services and a manual place when disabled. App permission is still required. OS is preparing the information to show during setup.
  - T2252 proposes paired_by and changed on a stale removal, as for Wi-Fi. T1813 requires confirmation on the original connection. If the reply is lost, refresh the list before offering to add anyone again.
- 2026-12-28T11:23Z The T826 draft distinguishes what ends immediately on unlink from what lasts until the app closes. Commands and the engine connection stop. Explain that linked folders, including already open files, remain accessible until close. Leave closing and restarting the app to the person.
- 2026-12-28T11:23Z Checked the proposed Add response for T1813 at 4aec6efbb. A sign-in name can be taken by an existing account or by another administrator adding it now.
  - Say that the name is unavailable without claiming an account already exists. Check competing additions and refresh after a lost reply. This change is still on the OS branch.
- 2026-12-28T11:36Z OS described the stage four account changes in T1813. Tell someone reusing their password to choose a different one. An unknown value for what an administrator knows should remain unknown. It does not add a sign-in step.
  - Check display names before Add or Change. Use typographic quotation marks instead of straight double quotes and reject backslashes. When confirmation is refused, even if the service is busy, explain that the displayed recovery key cannot be used and begin again with a fresh key.
- 2026-12-28T12:23Z OS confirmed the stage four interface in T1813. After NotKnown, reread the account list. The change can have succeeded despite a failed list write.
  - The administrator’s knowledge stays unknown until both the password and recovery key have been replaced. The Kit examples will need to include that case when the OS change lands.
