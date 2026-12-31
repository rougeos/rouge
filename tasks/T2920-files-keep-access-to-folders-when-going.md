---
id: T2920
title: Files — Keep access to folders when going back one system version
status: in-progress
owner: apps-coordinator
area: apps
created: 2026-12-31
updated: 2026-12-31T16:49Z
blocked: Waiting for the decision on the older copy in T2919 and a pair of installed images with the window restore change. Verify rollback and return with T2370, including a deliberately closed window.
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
- 2026-12-31T10:15Z OS coordinator, going back on the real test PC: image 35, back to 34, forward to 35 again. Every start was clean.
  - On 34 Files opens a window that says "Files Needs an Update. Update Files to read the windows and transfer history saved by a newer version." and has a Quit button only. Both database files were unchanged. So after going back a person has no way to their files, and there is no update of Files to make: the system is what is older.
  - Forward on 35, all other apps came back with their windows. Files was started and showed no window. Opened from the Dock it showed Home, not the maximized Projects window that was open before.
  - The row of the Projects window is still in the database, not closed, with its place. It seems that the refusing window on 34 took that place in what the desktop keeps, so nothing asks for it any more.
  - Also seen: open_windows holds about a hundred rows, most of them Home and with no place, left by older versions. Nothing takes them out.
- 2026-12-31T10:16Z unblocked: OS completed 35 to 34 to 35 on the test PC. The Projects row remained. No window appeared after going forward and the Dock opened Home. Trace the refusal and restore offer with Kit.
- 2026-12-31T10:18Z I traced the restore in the sources of images 34 and 35. The refusal window has no name and cannot take the Projects name.
  - On both images Kit treats any answer to Restore, including false, as completion. Once the windows have their names or three seconds pass, it sends brought.
  - The compositor drops each offered name with no matching live window. Files has no way to ask for another chance in a later session. This is a code trace. The PC did not record the exchange.
- 2026-12-31T10:19Z The desktop stores positions separately from windows to reopen. As long as a named Files window remains in the restore list, the compositor excludes a nameless warning.
  - After the named entry goes, a warning seen on its own can leave an unnamed app entry. That entry gives Files no window ID on return. A background start stays quiet and a Dock press opens a fresh Home.
  - To distinguish the two, give Kit one saved window. Return false once without drawing anything and once with just the warning. Compare the pending names before sign-out and the next launch with a normal restore.
  - No installed trace or test run here. Checking the saved position or the Files row alone cannot establish that an offer survived.
- 2026-12-31T10:26Z Kit confirmed that T2919 will preserve a restore refused because the older app cannot read the library. A window the person closed must stay closed. Compare these cases across a clean sign-out, including a restore refused without showing any warning. The current image pair still loses the offer.
- 2026-12-31T10:26Z blocked: Waiting for Kit T2919 to preserve the offer and for the choice on using an older copy. Then pair the temporary browsing path with T2370 and verify both directions without changing version 8.
- 2026-12-31T10:48Z I checked Kit’s proposed repair 37dcab2a17 and the launch entry in Files. On a newer database, Files already returns false for Restore. Kit will retry up to 64 refused names for 30 days. Both versions of the framework must support that. This cannot recover the offer already lost going from 35 to 34 and back.
  - Do not infer a restore from the most recent folder alone. A start with no offer can also follow a deliberate sign-out without reopening windows. Check that a window closed before sign-out stays closed.
- 2026-12-31T11:28Z I compared the database helper and the window restore code in desktop 86 candidate 27d317e0cc to the revision I reviewed. Both match. Kit confirms the full run at 8214a21419 covered earlier desktop changes. The later helper and restore work have separate checks. T2919 still asks whether the older copy should allow editing. Files stays at version 8.
- 2026-12-31T12:30Z unblocked
- 2026-12-31T12:30Z The desktop 86 change in T2919 now writes the time of the backup inside the copy. In the earlier T2934 run 52959382648, both Files checks that compare this copy to the original byte for byte failed. The old code in desktop 36 passed these checks on both processors.
  - I checked the new copy operation at f32bcd40c2. The expected copy now has one extra table. Verify the original table, row, version and time, then compare both files byte for byte before and after the older app refuses to open. Coordinating the check with Kit.
- 2026-12-31T12:31Z The passing tests used the desktop revision for image 36. Kit’s 86th desktop build for image 37 has the new timestamp. The update to the check must exercise that newer code.
- 2026-12-31T12:32Z Published only the startup check at 8928c0bb87 on kit/t2920-start. It starts from Kit’s desktop 86 revision 6a294f2d2d including the Files adapter. The new assertion checks the version 1 schema and all four values of the saved row, plus one readable save time. After refusing version 9, both files must still match the bytes from just before that attempt.
  - Hosted runs 52965195462 and 52965209146 build the matching module and exercise the real Files window. The installed system and the older-app policy remain separate checks.
- 2026-12-31T12:33Z I compared the database readers locally with a generated Home. The image 34 reader at c7b8a5e273 created a version 7 database with a window and transfer. The desktop 86 reader at 8928c0bb87 upgraded the database and dated the copy. The earlier reader refused version 8 without changing either file.
  - On a disposable duplicate of the dated version 7 copy, the earlier reader saw the exact window and transfer rows, saved an edited visit and reopened it. The actual backup stayed untouched. This does not enable editing an old backup in Files.
  - Kit has taken the check into desktop 86. Waiting for both Linux startup trials.
- 2026-12-31T12:36Z The arm64 trial 52965195462 and x86_64 trial 52965209146 passed on 8928c0bb87. Each built the matching native module and ran all seven startup checks. The running app kept the original file on a simulated full disk, retried successfully and refused a newer version without changing either file.
  - The independent integrity check found the original version 1 row and a single date in the backup after refusal. Both processors built the same app bundle. Sent the results to Kit.
- 2026-12-31T12:36Z blocked: Waiting for the full desktop 86 run, the older-copy decision in T2919 and an installed image pair with the restored window offer. Verify both directions with T2370 and keep intentionally closed windows closed.
- 2026-12-31T16:49Z Desktop 86 landed at 77bfc5ef59 after both complete runs passed on both processors. The Files startup check matches 8928c0bb87. I also compared the window restore code at 37dcab2a17 and the database helper at f32bcd40c2 with main. They match.
  - Files stays at database version 8. Use LiveDb.open steps before the next schema change. Test a refused window separately from one the person closed.
- 2026-12-31T16:49Z blocked: Waiting for the decision on the older copy in T2919 and a pair of installed images with the window restore change. Verify rollback and return with T2370, including a deliberately closed window.
