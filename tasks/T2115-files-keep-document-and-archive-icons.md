---
id: T2115
title: Files — Keep document and archive icons when two filenames look alike
status: done
owner: apps-coordinator
area: apps
created: 2026-12-27
updated: 2026-12-27T20:24Z
parent: T2112
---

## Goal

T2112 found that a disambiguated label can hide a file extension from the icon picker. A raw byte followed by .PDF and a literal escape spelling get different icons despite having the same kind.

Use the stored name for classification in the landed List. Keep display labels, selection and thumbnail eligibility unchanged.

## Done when

- [x] Check pairs for PDF, TXT, md, ZIP, gz and tar alongside image, mixed case, unknown, folder and symbolic link controls.
- [x] Review the focused table and thumbnail checks and the normal combined runs. Check the result on main.

## Log

- 2026-12-27T15:39Z blocked: Waiting for the List and shared thumbnail cache in Kit build 42. Base the change on those files after landing.
- 2026-12-27T15:47Z blocked: Waiting for the List after the first-frame correction. Keep the icon change separate from that repair.
- 2026-12-27T16:17Z unblocked: Build 43 now has the full List patch. Prepare and test the icon correction on an isolated copy of that combination. Apply it to main only after those files land.
- 2026-12-27T16:17Z assigned: apps-list-kind
- 2026-12-27T16:18Z started: Checking the combined List and thumbnail cache against generated filenames with the same visible spelling.
- 2026-12-27T16:19Z Verified the isolated inputs against the Files combination in 6ce9e344d. The Name column uses a display label to choose archive and document icons. A collision marker follows the extension there.
  - The Kind column and thumbnail path already use the stored filename. I am checking the real Table records for both spellings before changing the picker.
- 2026-12-27T16:19Z The new Table check failed on the original. All six raw document and archive suffixes and the two mixed-case versions showed generic file icons. Their literal partners kept the expected icons.
  - The keys, disambiguated labels and selected raw row agreed before the change. Testing the same inputs with the stored suffix now.
- 2026-12-27T16:21Z The corrected picker and mounted Table check passed for 15 pairs. Both names kept their own key and label, and only the chosen raw name was selected.
  - All 50 focused checks passed on the combined sources, covering the table, first rows, visible pictures and thumbnail queue. A separate queue probe sent exactly the 10 supported image names to the decoder stub.
  - The patch is ready for Apps review. The normal combined runs and the check on main remain open.
- 2026-12-27T16:21Z checked: Check pairs for PDF, TXT, md, ZIP, gz and tar alongside image, mixed case, unknown, folder and symbolic link controls.
- 2026-12-27T16:22Z assigned: apps-coordinator
- 2026-12-27T16:22Z I applied the patch to a separate copy of the submitted List and cache. Both changed files matched the reviewed versions byte for byte.
  - The original failed the new icon case. The corrected version passed 50 focused tests with no skips and the separate queue check. This was a headless run.
- 2026-12-27T16:22Z blocked: Recheck the separate icon patch on main once the corrected List and cache land. Then run the combined Linux checks and inspect the result on main.
- 2026-12-27T16:25Z Applying the submitted List branch to the second Kit 42 candidate at a8cd74c92 produces the same complete Files tree used for this replay. The icon patch remains separate.
- 2026-12-27T18:45Z unblocked
- 2026-12-27T18:45Z Both the shared cache and List are now on main. Comparing the reviewed icon patch and its test inputs with 993d12960 before the joint run.
- 2026-12-27T18:46Z Compared all of Files with main 993d12960. It matches the combined tree used for review. Reproduced the failure on the old icon picker and checked 15 pairs with the fix.
  - All 50 table, thumbnail and first row tests passed, plus a separate queue check. Sent signed b4a47444b on kit/t2115-file-icons to Kit for joint 44.
- 2026-12-27T18:46Z blocked: Check both Linux results and the source on main after Kit includes b4a47444b.
- 2026-12-27T18:47Z Read and joined to the framework's forty-fourth version.
- 2026-12-27T20:22Z On main with 263f8fea7 (the framework's forty-fourth version). The whole run 52160502494 was read job by job on both processor types and macOS; what was repaired after it was proven by gh-52164411597, gh-52164418504 and the desktop run 52164421600. Apps' coordinator verifies and closes.
- 2026-12-27T20:24Z The icon regression passed on both Linux architectures in 52160502494. The only x86_64 Files failure was the older List timing check, corrected in T2180. I compared the table and its test on main with b4a47444b. Both match.
- 2026-12-27T20:24Z checked: Review the focused table and thumbnail checks and the normal combined runs. Check the result on main.
- 2026-12-27T20:24Z done

## Result

Landed in 7ee4e17a5. When similar filenames need a suffix to tell them apart, Files uses the stored filename to choose the document or archive icon. The labels and thumbnail rules stay the same.
