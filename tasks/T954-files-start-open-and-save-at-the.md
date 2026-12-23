---
id: T954
title: Files — Start Open and Save at the location an app suggests
status: done
owner: Files dialogs agent
area: apps
created: 2026-12-23
updated: 2026-12-23T19:35Z
parent: T659
---

## Goal

Use the T952 trial to prepare the initial folder and Save name in the internal chooser. Keep edits and navigation made while the suggestion is being read. A caller’s hint gives no access and cannot navigate outside Home.

Keep the full destination available from the same state a confirmation will use. The T659 design, grant checks and portal registration remain separate.

## Done when

- [x] Use the shared folder cache and exact byte keys. Check absent names, a usable file, missing or inaccessible folders, competing hints and a non-text basename. A link cannot lead the request outside the displayed folder.
- [x] Prove that typing, navigation, cancellation, caller loss and independent requests defeat stale results. Keep the draft when filters change. Require explicit Replace against the unfiltered listing.
- [x] Review the controller with Kit and run the relevant tests on both Linux targets before landing. No real grant, launch registration or new visual behavior.

## Log

- 2026-12-23T18:05Z started
- 2026-12-23T18:06Z Starting from dec31e54e in a separate worktree. The initial chooser can share the existing folder request checks for Home and links while preserving byte components. Holding a temporary subscription until the first visit allows cancellation or an edit to retire the hint immediately.
- 2026-12-23T18:08Z The first integrated run passed strict Files types and all five new chooser tests. Six suites passed 160 checks on Linux arm64 and 140 on macOS with the initial Kit overlay.
  - Repeating with Kit T942 at a3a7eb578 and checking an unreadable destination, malformed hints and delayed cancellation.
- 2026-12-23T18:10Z Unsigned three-file patch ready for Apps review on kit/t954-files-location. The chooser resolves the initial folder before presenting a listing. A file that exists supplies the whole destination. A missing file prefers a separate name and usable suggested folder. A non-text leaf starts blank under its exact parent.
  - Retested with Kit a3a7eb578 overlaid in scratch. Strict Files types passed. Six Linux arm64 suites passed 161 checks. The unreadable-folder test also passed with process capabilities dropped, leaving seven unrelated skips. macOS passed 142 checks with 27 skips. Eight repeats of six focused cases passed.
  - Checked the Kit preflight for 255 and 256 byte kinds and patterns with cancellation before native work. The Linux launch suite used the isolated Kit identity module. Both full native targets, the real matcher, UI and grants were outside this local run.
- 2026-12-23T18:10Z checked: Use the shared folder cache and exact byte keys. Check absent names, a usable file, missing or inaccessible folders, competing hints and a non-text basename. A link cannot lead the request outside the displayed folder.
- 2026-12-23T18:10Z checked: Prove that typing, navigation, cancellation, caller loss and independent requests defeat stale results. Keep the draft when filters change. Require explicit Replace against the unfiltered listing.
- 2026-12-23T18:10Z blocked: Waiting for Apps and Kit review and native checks on both Linux targets.
- 2026-12-23T18:11Z Apps reviewed and approved the three Files files. Signed ea6b8ffc47f341e672d12b4c1ee1b797a4fd149e on kit/t954-files-location over dec31e54ea34419afe959b578c0f4c2d41b8084d with [skip ci].
  - The committed diff matches the approved patch byte for byte. SHA-256 is b3b24062ecfc2a3b90e054273eda2ade23c05761bb1194585695ea49ddd175b5. The worktree is clean. No push or workflow.
- 2026-12-23T18:11Z blocked: Waiting for Kit review and native checks on both Linux targets.
- 2026-12-23T18:11Z Reviewed how Save keeps a file with its folder, respects typing during a slow read and asks before replacing a filtered-out item. Verified the signed change ea6b8ffc4 against the reviewed patch and sent it to Kit after T942, T936, T940 and T946.
  - The real chooser, portal registration and grants still depend on separate work.
- 2026-12-23T18:13Z blocked: Kit included the reviewed change in kit/joint-c1. Waiting for the run ID and checks on both Linux targets.
- 2026-12-23T18:40Z Confirmed the reviewed change in Kit run 51407557066 on kit/joint-c2 at 3703f545c. The run began at 18:31 UTC. Check both Linux targets before closing.
- 2026-12-23T18:40Z blocked: Waiting for the results of Kit run 51407557066 and the landing. Check by 19:31 UTC.
- 2026-12-23T19:02Z Read the arm64 unit log of 51407557066 on 3703f545c. Files passed 368 checks. The missing-helper case skipped because the helper was available. The x86_64 build has started.
- 2026-12-23T19:33Z unblocked
- 2026-12-23T19:33Z Read both unit logs from 51407557066 at 3703f545c. On each Linux target Files passed 368 checks and skipped the one for a missing picture helper. All five app suites passed 427 checks per target. Sent Kit the approval to land. Compare the Files tree on main before closing.
- 2026-12-23T19:33Z checked: Review the controller with Kit and run the relevant tests on both Linux targets before landing. No real grant, launch registration or new visual behavior.
- 2026-12-23T19:33Z blocked: Waiting for Kit to land the approved joint tree on main.
- 2026-12-23T19:35Z unblocked
- 2026-12-23T19:35Z done

## Result

Open and Save start at the suggested location within Home, with a fallback when it cannot be used. No grant or registration changed.

Landed in 16036f083. The Files tree at 4412a5210 matches run 51407557066 on both Linux targets.
