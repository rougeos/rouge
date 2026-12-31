---
id: T2920
title: Files — Keep access to folders when going back one system version
status: in-progress
owner: apps-coordinator
area: apps
created: 2026-12-31
updated: 2026-12-31T09:58Z
parent: T2919
---

## Goal

A person going back from image 35 to 34 still needs Files. The older app sees database version 8 and asks for an update. That person just left the update.

Check what each version reads and writes. Include one closed window, another still open and a later visit using the same placement. Check the return to the newer version before changing any version number.

Coordinate the rollback rule with Kit in T2919 and the reserved window storage in T2370.

## Done when

- [ ] Check the Files versions in images 34, 35 and the next desktop on one generated library. Try reopening, editing, closing and going forward again. Identify where a version refuses or misreads data.
- [ ] Agree on a compatible way forward with Kit and OS. Keep visits, transfer records and the original files intact and do not repeat a file operation.
- [ ] Verify the chosen change on both processors and after going back on an installed system.

## Log

- 2026-12-31T09:58Z started
- 2026-12-31T09:58Z Image 34 uses version 7 at c7b8a5e273. Image 35 at c21330eeac and desktop 85 at c17a633701 require version 8. They add run_id and is_closed for a library at 7. Lowering the number to 7 on its own would ask the next start to add the same columns again.
  - I flagged the duplicate column risk to OS and Kit. Leave the version alone while checking each direction.
