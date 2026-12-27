---
id: T2174
title: Files — Keep a Save draft when a USB drive closes
status: done
owner: apps-store-writer
area: apps
created: 2026-12-27
updated: 2026-12-27T19:26Z
parent: T2031
---

## Goal

T2053 kept the chosen name on a missing folder. T2172 canceled the entire dialog on volume closing. Bring both behaviors together in one Files request server with Home and generated disk openings.

Keep the draft available for another writable destination. Retire the original Replace prompt, selection and held items. An unrelated caller must keep working. Use a private test copy.

## Done when

- [x] Close a disk before confirmation and while a check is delayed. Retain the draft and require a new choice and Replace confirmation on return, even for the same disk name. Only the original caller can cancel its whole request.
- [x] Keep a separate Home or second disk request working on the same server. Show all holds and late replies finish with the original visit. Identify any integration gap before the portal grant.

## Log

- 2026-12-27T19:17Z started
- 2026-12-27T19:18Z The earlier trial canceled every chooser attached to one closing signal. The new draft will give each chooser its own explicit destination inside a single Files server. A close will withdraw its selection and Replace prompt before the cache closes.
  - Memory pressure was elevated at the start, so I am preparing the private change and generated cases before the guarded replay.
- 2026-12-27T19:20Z Each generated destination now supplies its own cache, closing signal and write permission. The original caller signal stays attached to the whole request. Closing publishes an unavailable listing, retires Replace, and keeps the typed name. Only an explicit Home choice switches back.
  - I will exercise simultaneous callers and close on both sides of the pin reply.
- 2026-12-27T19:22Z The guarded replay deferred at elevated memory pressure. The private cases include a closing opening while acquiring evidence, during pinChoice, during the final folder check, and immediately after the dialog closes.
  - I am reviewing the route guards and both cancellation paths offline before trying the replay at normal pressure.
- 2026-12-27T19:23Z Normal pressure returned. The bounded replay passed all 11 cases through one Files server and Kit JS 4888283ee, with generated native replies. The Save draft survived closing before the prompt, during hold acquisition or pinning, and through a delayed final listing.
  - The same label and path needed a new location choice, Save and Replace. A read-only opening remained browsable. Only explicitly choosing Home and pressing Save could use it. Cancel replied once, caller withdrawal gave no reply and a reused request id stayed independent.
- 2026-12-27T19:23Z checked: Close a disk before confirmation and while a check is delayed. Retain the draft and require a new choice and Replace confirmation on return, even for the same disk name. Only the original caller can cancel its whole request.
- 2026-12-27T19:23Z All 14 generated batches released once, covering 28 held slots. The 15 pin calls included deliberately late successes. Five releaseChoice calls retired their original attempts. A second disk and Home each confirmed their original draft independently. No simulated watchers, opening listeners or active requests remained.
  - If closing arrives after the dialog is already finished but before the server can deliver its choice, the check fails and releases the choice. Preserving a draft beyond dismissal would require a later dismissal point. The actual opening, access changes, portal grant and physical eject are still outside this replay.
- 2026-12-27T19:23Z checked: Keep a separate Home or second disk request working on the same server. Show all holds and late replies finish with the original visit. Identify any integration gap before the portal grant.
- 2026-12-27T19:26Z I replayed the private patch and compared the full log. All 11 cases matched, including 14 releases for 14 groups and no remaining watchers. The patch applies to the current Files sources.
  - The delayed handoff lost the draft after dismissal and returned failure. A caller cancel and a second disk with the same name stayed separate.
- 2026-12-27T19:26Z done

## Result

The trial kept the typed name in an open Save dialog after drive removal. Reconnecting at the same path required choosing the destination again and confirming Replace again.

Closing the dialog before the handoff still loses that draft on a late failure. The exercise used simulated drives and native replies. It did not test the portal or physical ejection.
