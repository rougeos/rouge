---
id: T1417
title: Preview — Build the viewer from its own app folder for an image trial
status: done
owner: Preview delivery agent
area: apps
created: 2026-12-24
updated: 2026-12-28T02:44Z
parent: T103
---

## Goal

T1413 found that only a generated entry point can currently start Preview. Make a candidate for the first real image launch that another team can package directly from the app folder. Use the existing viewer and the read-only declaration from D239.

Keep this off the installed image and out of the default handlers. T685 still owns concurrent documents and initial PDF size. T643 owns the design round.

## Done when

- [x] Build an unchanged candidate twice with the current Kit. Compare the bundles and read their declarations. Keep the original path, including a non-text filename, through one image request.
- [x] Check a second launch after closing the last document and make any remaining launch limitations explicit. No new window design, default registration, grant or multiple-document decision. Record what remains before installation.

## Log

- 2026-12-24T11:28Z started
- 2026-12-24T11:30Z Using the existing Preview viewer unchanged and the template icon. The package declares JPEG and PNG only, read-only. Each accepted single document gets a fresh viewer even if its path is reused.
  - Kit’s false launch answer declines bringing a window forward. The session bus can accept delivery before that answer. I’ll record the distinction and check both private controller paths.
- 2026-12-24T11:30Z The Kit package command completed twice under each architecture label. Both pairs matched in file contents, modes and names. All four app bundles yielded ed6128124 with interface 1.0. Each declaration and desktop entry lists only read-only JPEG and PNG. Files outside Preview remain unchanged.
- 2026-12-24T11:34Z The Linux arm64 rehearsal opened two independent generated JPEGs in separate processes. One held host also reopened after close, then reopened the same file with a fresh viewer. The exact non-text name containing byte FF opened the intended JPEG despite a different file at the replacement-character name.
  - The local test helper includes JPEG and PDF, with no PNG decoder. It returned cannotConfine for a PNG and no image was registered. With a controlled PNG helper reply the viewer received the exact bytes and requested 400 × 200. This does not verify installed PNG support.
- 2026-12-24T11:34Z checked: Build an unchanged candidate twice with the current Kit. Compare the bundles and read their declarations. Keep the original path, including a non-text filename, through one image request.
- 2026-12-24T11:35Z The two direct Kit builds also matched the four packaged bundles. Eight bounded arm64 cases passed. The held host used three fresh window roots and released each picture. A close and immediate same-path open produced a new viewer. No CLI or root lockfile dependency changed.
  - Empty, multiple and overlapping Open requests returned refused to Kit’s focus handler. A later single request still opened. A handed-off bus request can already have been accepted at this point. A caller-visible refusal needs a Kit contract or pre-delivery limit.
  - The three-file candidate and replay are in build/t1417. Installed grants, accurate caller feedback, the normal route from Files and concurrent document and activation behavior remain open. No default or image change.
- 2026-12-24T11:35Z checked: Check a second launch after closing the last document and make any remaining launch limitations explicit. No new window design, default registration, grant or multiple-document decision. Record what remains before installation.
- 2026-12-24T11:35Z blocked: Awaiting Apps review of the private package trial. Installed delivery and the remaining open policies stay with T103 and T685.
- 2026-12-24T11:36Z Reviewed the three-file trial and verified the signature on ef6a2a2bf. I repeated all eight Linux arm64 cases. The only difference was the order of the two concurrent helper replies. Raw JPEG bytes, repeated starts and same-turn reopening matched.
  - The negative PNG case used the local helper set without PNG. The positive PNG case used a controlled reply. A package labeled for x86_64 is not a run on x86_64.
- 2026-12-24T11:36Z blocked: Candidate is private to the trial. Check the actual image helper. T685 and T103 still own the conditions for a first installed launch.
- 2026-12-24T11:47Z The T1419 trial proved the saved controller with both actual system decoders and a headless account process. T1422 prepares the package against the image’s own extension.
- 2026-12-24T11:47Z blocked: Private trial only. T1422 covers the matching extension, T103 installed delivery and T685 concurrent documents.
- 2026-12-27T09:47Z D542 calls for a different document to open in its own window. T2020 continues with two distinct single-image requests. The original candidate remains the control for opening one picture.
- 2026-12-27T09:47Z blocked: The one-picture package is for comparison. T2020 checks independent windows before the installed checks in T103 and T701.
- 2026-12-27T09:51Z T2020 accepted two different images in one process and kept each readable after closing the other. Each window used its own display scale. The test used a controlled host, simulated decoder and generated paths.
- 2026-12-27T09:51Z blocked: Check the two-window candidate with the installed read-only grant and the packaged app in T103 and T701. Preserve the launch and scale checks when bringing in T643.
- 2026-12-27T10:03Z T2022 added the standard Close Window role and shortcut in a private copy of T2020. All four presses targeted the right window. The embedded viewer left the shortcut to the host. Verify native focus, the File menu and exit after the last close on the installed desktop.
- 2026-12-28T02:44Z done

## Result

The packaging study supplied the launch candidate and recorded the single-document limits. T103 retains the installed grant, window and scale checks with T701.
