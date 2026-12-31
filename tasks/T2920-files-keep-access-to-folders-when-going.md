---
id: T2920
title: Files — Keep access to folders when going back one system version
status: in-progress
owner: apps-coordinator
area: apps
created: 2026-12-31
updated: 2026-12-31T10:03Z
blocked: Waiting for OS to go back to image 34 on the test PC and for Kit’s T2919 proposal on the older copy. Check the temporary Files window separately from opening that copy.
parent: T2919
---

## Goal

A person going back from image 35 to 34 still needs Files. The older app sees database version 8 and asks for an update. That person just left the update.

Check what each version reads and writes. Include one closed window, another still open and a later visit using the same placement. Check the return to the newer version before changing any version number.

Coordinate the rollback rule with Kit in T2919 and the reserved window storage in T2370.

## Done when

- [x] Check the Files versions in images 34, 35 and the next desktop on one generated library. Try reopening, editing, closing and going forward again. Identify where a version refuses or misreads data.
- [ ] Agree on a compatible way forward with Kit and OS. Keep visits, transfer records and the original files intact and do not repeat a file operation.
- [ ] Verify the chosen change on both processors and after going back on an installed system.

## Log

- 2026-12-31T09:58Z started
- 2026-12-31T09:58Z Image 34 uses version 7 at c7b8a5e273. Image 35 at c21330eeac and desktop 85 at c17a633701 require version 8. They add run_id and is_closed for a library at 7. Lowering the number to 7 on its own would ask the next start to add the same columns again.
  - I flagged the duplicate column risk to OS and Kit. Leave the version alone while checking each direction.
- 2026-12-31T09:59Z A normal close in version 8 deletes the visit. If deletion fails, Files tries to mark the visit closed. Version 7 does not check this mark or the process that last owned the window.
  - Checking a normal close, a failed deletion, a reused position and saved transfers with the three app versions.
- 2026-12-31T10:01Z On a generated library the Files code from image 34 created three visits and three transfer records. Image 35 upgraded it, kept the prior copy and reused a closed placement for Invoices. I refused deletion of a separate visit, Plans, so Files marked it closed.
  - Image 34 refused the newer database and left both files byte for byte unchanged. Returning to 35 and then desktop 85 gave Reports and Invoices. The three saved requests remained historical and the queue started no copy.
  - On a separate copy with only the number changed to 7, image 34 accepted a restore offer for Plans. Editing it left the closed mark and earlier process ID in place. The next opening with either 35 or desktop 85 replaced the previous backup before failing to add run_id a second time. Forcing the number back to 8 then hid the edited visit from restore.
  - These checks used the Files controllers on macOS and the native SQLite copy. The desktop offer and failed deletion were supplied by the test. Installed rollback remains untested.
- 2026-12-31T10:02Z A repeat with the version 7 window controller opened Plans, changed it to Plans/Edits and closed Invoices. Later reused the Invoices position under a fresh key. After returning the test copy to 8, Files refused to open Plans/Edits. Its data remained in the row.
  - A separate copy labeled 7 failed in image 35 even without running the older app first. Replacing the version number alone is unsafe.
- 2026-12-31T10:02Z checked: Check the Files versions in images 34, 35 and the next desktop on one generated library. Try reopening, editing, closing and going forward again. Identify where a version refuses or misreads data.
- 2026-12-31T10:03Z OS confirmed the version stays at 8. It will check 35 back to 34 and forward again on the test PC. I agreed to the compatibility test with Kit in T2919. A temporary window should make files reachable after refusal without writing the incompatible library or starting a saved transfer.
- 2026-12-31T10:03Z blocked: Waiting for OS to go back to image 34 on the test PC and for Kit’s T2919 proposal on the older copy. Check the temporary Files window separately from opening that copy.
