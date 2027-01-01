---
id: T948
title: Files — Track when a chooser is visible and ready to confirm
status: in-progress
owner: Files dialogs agent
area: apps
created: 2026-12-23
updated: 2027-01-01T16:21Z
blocked: Kit T949 and the Files guard are on main. Waiting for T659, the live presenter and the installed portal on both Linux targets.
parent: T659
---

## Goal

The desktop needs to know whether Files is preparing a dialog, waiting for the person or handing over a choice. A delayed opening should not accept a key or click meant for another window.

Follow Kit T935. Only the first presented frame of this dialog starts its 500 ms delay. Restart that delay if the dialog gets keyboard focus without a pointer press. Keep cancellation immediate, even before a frame.

## Done when

- [x] Report each request from preparation through first presentation, handoff, retry and close. Keep concurrent dialogs independent and ignore late events after caller loss or shutdown.
- [x] Check 499 and 500 ms with a controlled clock. Refuse a held key, a press begun too early and repeat input across refocus. Check the default button, double press and assistive action without delaying Escape or Cancel.
- [ ] When a caller suggests where to save, show the whole destination before confirmation. Review in T659 and check the actual per-window signals with Kit T664 and T935 on both Linux targets.

## Log

- 2026-12-23T17:52Z started
- 2026-12-23T17:52Z Read T935 at 725cc802a and the Kit proposal at 635b328cb. Files at 888e126eb currently reports IDs only. The public next-commit callback has no dialog identity. A key repeat bit and press count do not establish when an input began. Trying the missing state with a controlled clock and independent window identities.
- 2026-12-23T17:53Z Controlled replay now passes 50 state and input checks. The real Files service handled IDs, listings, local Open confirmation, cancellation and disposal. The trial supplied per-window facts and modeled the wait flag and operation outcomes.
  - Observed two dialogs independently. A frame at 2500 ms refused fresh input at 2999 and accepted at 3000. Keyboard focus at 6400 refused at 6899 and accepted at 6900. The original request could not start a new dialog clock even with deliberate ID reuse. A Save folder hint is unsupported by the internal request today.
- 2026-12-23T17:54Z Repeatable controlled replay completed with 85 active-list and input assertions plus result checks. At 499 and 500 ms the trial covered Return, default, pointer, double press and accessible activation after presentation and keyboard refocus. Escape and Cancel used the real cancel operation before a frame, during the guard and during work.
  - The proposed waiting bit, focus, gesture start, handoff and retries are simulated. T949 needs presentation tied to a live window, focus cause and input origin on the same clock, including held or repeated keys and canceled gestures. The actual Files server still returns IDs only. Full Save destination and owner review remain in T659.
- 2026-12-23T17:54Z checked: Check 499 and 500 ms with a controlled clock. Refuse a held key, a press begun too early and repeat input across refocus. Check the default button, double press and assistive action without delaying Escape or Cancel.
- 2026-12-23T17:54Z blocked: The nonvisual timing replay is complete. Live per-window checks need Kit T949 and T664, with the Save destination reviewed in T659.
- 2026-12-23T17:58Z Kit accepted the portal proposal in T935. Shared the replay results and requested input timing details in T949. Kit starts with a stand-in while Files checks Save destinations.
- 2026-12-23T18:40Z Kit reports that the portal can cut off a long comparison after ten seconds and a final question. The T966 trial reports false as soon as confirmation starts. Rehearse a slow choice while the dialog and Cancel are still available, and set the waiting flag according to the actual dialog lifetime.
- 2026-12-23T18:40Z unblocked
- 2026-12-23T18:40Z Replaying slow Open and Save through the reviewed T966 inputs. Comparing early handoff against waiting until the dialog closes, with a separate request still active.
- 2026-12-23T18:42Z The checked bridge reported false during both slow confirmations. With a prior waiting report and an Alive at confirmation, the modeled portal asked again at ten seconds and ended both at twelve. The 14.9 second replies arrived too late. Keeping the visible dialogs waiting delivered both. The synthetic progress model uses proposed 30 second total and 5 second idle limits. The original Kit revision has a flat 5 second pin limit.
- 2026-12-23T18:44Z Replayed the reviewed and corrected bridge with Kit 83b310928 and cc8830531. Ten repeats matched the fresh comparison. Each corrected run checked 66 active lists across 13 dialogs. Six choices completed, six canceled and one intentionally stalled handoff timed out. No duplicate replies or held choices remained.
  - Cancel worked during pin, refresh, matching and reload. The new Kit TypeScript no longer aborts normal completion. The controlled host modeled immediate superseded and the Rust 30 second total and 5 second idle bounds. A timeout allowed only an explicit retry.
- 2026-12-23T18:44Z Kit forwards the IDs Files lists. Omitting an ID after close leaves the last state intact. After a true report this triggers the per-ID missing rule at 15 seconds, instead of the ten second handoff and final question. Keep closed requests listed false through choose settlement and omit lost callers immediately. Sent the comparison to Apps for review.
- 2026-12-23T18:44Z blocked: Waiting for Apps review and real window events from Kit T949 and T664. Save destination review remains in T659.
- 2026-12-23T18:45Z Reviewed both trials and compared ten repeat traces byte for byte. Kit cc8830531 removes the abort on a successful answer. The corrected trial listed a closing dialog until handoff and kept the waiting flag true during the visible choice, reload and matching.
  - Keep this as a controlled result. The trial used a dialog in place of a presented window. T949 and T664 still need real window events.
- 2026-12-23T18:45Z blocked: Live first presentation and close events depend on Kit T949 and T664. The actual destination review is in T659.
- 2026-12-23T19:07Z Compared Kit 2d983d02a with cc8830531. The only change strengthens the test for a failed activity check. The previous ten replays cover the same implementation.
- 2026-12-23T20:45Z Asked Kit T820 and T949 to keep the presentation and focus signals tied to the same chooser while a browser and another dialog remain open. A frame or delayed event from a sibling must never start the confirmation interval.
- 2026-12-23T20:47Z Kit identified the per-window events in T820 and T949. A single batch can draw two windows. Each needs its own presented event. Focus needs a cause and a held gesture needs its original start time. The public interface is pending.
- 2026-12-23T21:46Z Corrected the Files desktop trial in the spec to match the agreed waiting interval in T935. An on-screen choice still waits for the person while Files checks it. Dropping that flag too early would risk losing a valid answer on a slow volume. T1069 covers the adapter.
- 2026-12-24T02:02Z Reviewed the two proposed Kit T949 calls against the server in T1069. The first content frame can call the current chooser’s presented callback. A synchronous check can guard each gesture before confirmation. No separate focus listener is needed.
  - Asked Kit to keep the delay when the cause of focus is unclear and to distinguish the time of a press from the time a busy thread receives it. These are proposed calls. Native coverage remains pending.
- 2026-12-24T02:03Z Kit agreed to keep the 500 ms delay on uncertain focus changes. Their planned two-dialog case checks whether a second press intended for a dismissed dialog can reach the one underneath. The time of first presentation belongs to the new content even when Kit reuses a window.
- 2026-12-24T03:15Z unblocked: Kit T949 now has onShown and mayConfirm on b7f21d86e. Exercise the public calls with the actual Files request adapter before wiring a window. Keep native presentation and owner review open.
- 2026-12-24T03:16Z Kit b7f21d86e keeps mayConfirm true only inside a valid input handler. The Files adapter already exposes presented on the dialog and keeps the waiting flag true through checks. I will wire those entry points to Kit’s JS window and reconciler using a recording host. It supplies early flags and generated identity replies. No native focus or portal is involved.
- 2026-12-24T03:19Z The real Kit JS handler refused seven marked early or held gestures. A fresh press was accepted immediately and rejected both in layout and after a microtask. Two choices held at once stayed independently marked waiting until the actual dialog closed. A new Save name invalidated the old Replace action.
- 2026-12-24T03:20Z Files at 6781bad31 with Kit b7f21d86e passed 20 active-list assertions, including handoff, changed selection, retry, caller loss, ID reuse and shutdown. Cancel and Escape worked before a frame. Disposing a pending choice reported failure once, ignoring a late result.
  - Using the public ID alone as the window key deliberately failed. A stale frame marked a new request waiting. A unique key for each dialog lifetime fixed it. Route onShown directly to presented. Guard the live request and displayed state inside each confirming handler, including a fresh press for Replace. Kit does not restart the window delay for an inline prompt.
  - Replay with bash build/t948-input/check. The host supplied early and held input labels. Native focus, timing and Save review are still open.
- 2026-12-24T03:20Z checked: Report each request from preparation through first presentation, handoff, retry and close. Keep concurrent dialogs independent and ignore late events after caller loss or shutdown.
- 2026-12-24T03:20Z blocked: Awaiting live Files window checks on both Linux targets with Kit T949, T935 and T664, plus the Save destination review in T659.
- 2026-12-24T03:21Z Repeated the JS trial with both Kit and Files from b7f21d86e. The 20 checks matched. Using the caller’s ID alone reproduced the false waiting report after the first frame of an earlier dialog. The key tied to the current dialog kept the replacement waiting for its own frame.
- 2026-12-24T04:56Z Kit T949 is included on the next shared branch at 3becc92a1. T1235 will use the per-request first frame and synchronous gesture check. The guard applies to the window and does not start another delay for an inline Replace question. Save destination review in T659 remains open.
- 2026-12-24T07:07Z Kit T949 reports three macOS arm64 passes of its eight checks on the framework question window in 51530000443. Removing the half-second guard broke the two timing checks. The corrected check is in 7ecf14c7d. Files still needs its own approved Open and Save windows on Linux.
- 2026-12-24T07:51Z T949 and T1235 are together on main in the tree at 6dd6c9db3. The hosted arm64 app tests passed. This does not exercise real chooser presentation or replace the T659 design review.
- 2026-12-24T08:19Z T1333 passed 22 activity checks and 14 refused inputs in the real JS handlers with a recording host. Controls caught a reused window key, a missing early-input mark and a press delivered to a sibling.
  - For the native test overlap Save and Open. Hold Return through Save appearing, require a separate Replace and check the remaining Open on refocus. Include immediate Cancel during a delayed check and a deliberate retry.
- 2026-12-24T08:19Z blocked: Kit T949 and the Files guard are on main. Waiting for T659, the live presenter and the installed portal on both Linux targets.
- 2026-12-28T06:25Z The T659 layout was approved at 06:08 UTC. When the caller suggests a nested location, check every component of the destination before Save and again in Replace. Select by identity even when display names match. Confirm the first-frame guard separately on each window.
- 2027-01-01T15:21Z Image 40, x86_64 (runs 53151677385, 53155720461): Return held from before the dialog appears does not save. Replace shows the whole suggested place. Fault: the small Save dialog cuts off a long suggested place in its third line, so line 3 is not true.
- 2027-01-01T16:21Z Image 40, x86_64 (53151677385): a long destination that a program suggests is cut off on the third line of the small Save dialog, so the third point is not true yet. Next piece after T3071, drawn for the owner first.
