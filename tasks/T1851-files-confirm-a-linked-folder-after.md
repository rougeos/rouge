---
id: T1851
title: Files — Confirm a linked folder after overlapping refreshes
status: done
owner: Files dialog agent
area: apps
created: 2026-12-26
updated: 2026-12-26T23:54Z
parent: T943
---

## Goal

T1846 checked a link when it became visible. Open and Save check it a second time when the person confirms the folder. Exercise that second lookup during two refreshes, from a single visibility report through the final document choice. Use the combined source at feeeddc2d and generated folders.

Keep this a private controller check. No preview or visual tests, launches, portal requests or writes to a real folder.

## Done when

- [x] Check an unchanged listing and a destination change while the activation lookup is pending, for Open and Save. Follow the result to the chosen file or proposed Save target and preserve the typed name. Check a canceled attempt and an old callback after selection changes.
- [x] Distinguish the two lookups, count confirmations and compare with a weakened or earlier copy. Provide a bounded replay and explain what the fake resolver and controller cannot establish about an installed window.

## Log

- 2026-12-26T23:50Z started
- 2026-12-26T23:50Z The activation lookup calls the same cache method as the visible lookup, but with a separate cancellation signal tied to the current request.
  - I will report one visible range, then start one refresh at activation and hold another after the source stamp returns. A generated intermediate link allows the destination to change without changing the source listing.
- 2026-12-26T23:52Z Open and Save each received the original Photos result twice after a single visible report and two refreshes. The joint revision entered Photos, kept the edited Save name and returned one requested choice each. The earlier cache dropped both activation results and did not navigate.
  - Changing the intermediate link before sampling returned Other. Neither dialog prepared either destination until a fresh report and explicit choice. A new selection and cancellation both stopped a late activation.
- 2026-12-26T23:53Z checked: Check an unchanged listing and a destination change while the activation lookup is pending, for Open and Save. Follow the result to the chosen file or proposed Save target and preserve the typed name. Check a canceled attempt and an old callback after selection changes.
- 2026-12-26T23:53Z Two identical runs, each with twelve combined cases and twelve earlier-cache controls. Each initial activation used one range report, two lookups and zero document confirmations.
  - A change after the final resolver sample left both dialogs in the original checked folder. It could not be detected from the unchanged source stamp. A change before that sample was refused. Only explicit final choices sent answers, once each.
  - Replay and limits are in build/t1851. The resolver and refresh timing were controlled. Installed interaction, native resolution and grants remain separate.
- 2026-12-26T23:53Z checked: Distinguish the two lookups, count confirmations and compare with a weakened or earlier copy. Provide a bounded replay and explain what the fake resolver and controller cannot establish about an installed window.
- 2026-12-26T23:54Z I verified the manifest, read the resolver and interception points and replayed both sets of 12 cases. All 24 results matched. The old cache discarded both valid activation results with the folder still unchanged. The combined version made no confirmation at activation and one after a final file choice.
- 2026-12-26T23:54Z done

## Result

Open and Save kept a valid linked folder and the typed Save name through two unchanged refreshes. A redirect before the second lookup cleared the choice. A redirect after the lookup left the dialog in the folder it had checked. Cancellation and old callbacks sent no answer.

This was a controller trial with generated folders. The native resolver, window and portal grants still need installed checks.
