---
id: T2141
title: Files — Keep a large selection safe at the open file limit
status: done
owner: apps-disk-queue
area: apps
created: 2026-12-27
updated: 2026-12-27T17:14Z
parent: T2031
---

## Goal

Try the selection step before the T2138 copy. Keep the original choice through admission or refuse it. Use a generated limit on simultaneously open files and compare the cost of individual and grouped Kit holds. Do not change the process limit.

No real media, I/O, product or design changes. Do not adopt a limit or retry policy.

## Done when

- [x] Demonstrate partial failure, closing during acquisition, two concurrent selections and a replaced entry. No later selection may inherit an earlier item. Account for all acquired holds and any copies started.
- [x] Document a bounded approach with counts, a minimal replay and any Kit gap. Distinguish selecting an item from acquiring it by name later.

## Log

- 2026-12-27T17:08Z reworded the title; it was: Files — Keep a large selection safe when the disk runs out of handles
- 2026-12-27T17:08Z started
- 2026-12-27T17:09Z On Linux each held entry and each held parent uses one descriptor. Kit tries the entries before the parent, then reports the parent first. A partially failed answer can still own several live items.
  - A new hold by name proves the item present when it was acquired. A previously identified selection needs its original proof through the final copy.
- 2026-12-27T17:10Z The private draft reserves the full selection before its first hold. It checks every answer, releases partial groups and keeps one original item per queue member. A shared group releases on its last member.
  - For an earlier selection the native copy gets the original identity. Without that proof, the draft refuses a later lookup by name. A new live choice can begin with a single grouped acquisition.
- 2026-12-27T17:12Z The first overlap measured five held descriptors. The delayed selection still owned the file and its parent while the second selection owned three. Corrected the expected peak from four to five.
- 2026-12-27T17:12Z With 64 files, individual holds peaked at 129 held descriptors. Groups of eight used 73 and one group used 66, including the destination. A generated allowance of 66 admitted the one group and refused the individual plan before the first hold.
  - Partial failures and closing while acquiring a hold started no copies. Two concurrent selections finished independently. A late answer for a canceled selection could not replace the later choice.
- 2026-12-27T17:12Z checked: Demonstrate partial failure, closing during acquisition, two concurrent selections and a replaced entry. No later selection may inherit an earlier item. Account for all acquired holds and any copies started.
- 2026-12-27T17:13Z When only one of four copies was still running, separate holds retained three descriptors, pairs retained four and the whole group retained six. Grouping saves descriptors up front but can keep idle siblings open.
  - A control selected A, held B under the same name, saw A again on a later check and met B at the simulated copy. Passing only the later hold allowed B. Passing the original identity rejected it.
- 2026-12-27T17:14Z Two matching runs covered 24 cases. All 121 groups released, 429 simulated held descriptors freed and 899 folder handles closed. Of 284 simulated copy requests, the swapped file was the only refusal at the copy call.
  - Run python3 -IB build/t2141/replay and add --control for the two comparisons. The private notes describe a shared reservation and when each item can be released. The process limit stayed unchanged.
  - Kit releases a whole group together. Separate release inside a group would let idle siblings close earlier. The volume list, actual Linux handles and installed app remain untested.
- 2026-12-27T17:14Z checked: Document a bounded approach with counts, a minimal replay and any Kit gap. Distinguish selecting an item from acquiring it by name later.
- 2026-12-27T17:14Z The coordinator replay matched all 24 cases. The control accepted a different file when the call used only a later hold. With the original identity the same sequence ended in a refusal. I checked the private patch against T2138.
  - Count these as held descriptors alone. The roots, working folders, temporary files and unrelated readers have costs of their own.
- 2026-12-27T17:14Z done

## Result

For an earlier choice, pass its original proof through the last copy call. A new lookup can capture a replacement. Refuse when the earlier choice has no proof.

For 64 generated files individual holds used 129 descriptors, groups of eight used 73 and a single group used 66. Grouping retained more idle files behind one active transfer. No size limit was chosen. T2031 keeps the checks on actual media.
