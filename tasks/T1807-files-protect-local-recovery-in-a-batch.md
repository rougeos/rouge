---
id: T1807
title: Files — Protect local recovery in a batch of windows forgotten by the desktop
status: done
owner: Files recovery agent
area: apps
created: 2026-12-26
updated: 2026-12-26T22:14Z
parent: T1678
---

## Goal

Kit T1771 is on main. Combine its actual forgottenWindows reader with the Files startup and SQLite checks from T1794 and T1678. Test the complete path privately on generated data. A positive desktop answer by itself cannot discard a folder the person might still need.

Use an explicit simulated local release for a saved window lifetime. Keep every row when local recovery is undecided. Leave the choice in T1678 to the owner. Do not enable deletion in the app.

## Done when

- [x] Exercise a mixed batch with confirmed and uncertain releases using the landed Kit client, Files and SQLite. Check a delayed restore, an opening request, a reused placement, an older desktop and a failed write. Compare the rows in a fresh reader.
- [x] Show that the independent release applies only to its original window and that failure cannot leave half a batch behind. Provide a private replay, controls and the remaining limits without choosing a recovery policy.

## Log

- 2026-12-26T22:08Z started
- 2026-12-26T22:09Z The two Files source files in the T1678 transactional trial match e3cdea037 before applying its patch. The T1794 and landed Kit clients also match. I will pass the public forgottenWindows promise directly through startup, hold only the generated host response, and read back the generated database after the real Files shutdown.
- 2026-12-26T22:11Z The integrated startup passed 16 generated cases on e3cdea037, each with a fresh reader process. In the mixed batch Kit returned five placements for six submitted. With one release withdrawn, Files retired four exact lifetimes and retained 43 rows.
  - A held Restore, a later two-ID Restore, and a local opening even after failure protected all claimed rows. An abort on the second delete rolled back both writes with no publication. I am checking each failure control separately.
- 2026-12-26T22:12Z checked: Exercise a mixed batch with confirmed and uncertain releases using the landed Kit client, Files and SQLite. Check a delayed restore, an opening request, a reused placement, an older desktop and a failed write. Compare the rows in a fresh reader.
- 2026-12-26T22:12Z The final 17 cases included an ordinary Kit Open with its own fresh key, placement 91 and one acknowledgment. All tables, three transfer states, defaults, placement lookup and a generated file matched on fresh-process readback.
  - Four negative controls confirmed durable loss after removing one guard at a time. Ignoring a revoked release lost three windows. Ignoring a failed local open or using placement alone lost one. Separate transactions left 46 of 47 after the second refusal.
  - Strict Files types passed. Replay with bash build/t1807/replay. The generated host and local release inputs do not settle Q540. No change to Files or Kit was made.
- 2026-12-26T22:12Z checked: Show that the independent release applies only to its original window and that failure cannot leave half a batch behind. Provide a private replay, controls and the remaining limits without choosing a recovery policy.
- 2026-12-26T22:14Z Checked the candidate digest and source changes. Replayed strict types, 17 trials with fresh reader processes and four controls. The reports matched apart from lock time. After a second deletion failed, the transaction retained 47 windows. Removing the transaction retained only 46.
  - A delayed two-window restore protected both records. Reusing a position did not authorize removal of the new window there. This trial supplied explicit simulated release decisions.
- 2026-12-26T22:14Z done

## Result

Files and Kit agreed on four of 47 saved windows that the generated trial could discard. Without a local decision Files retained all 47. A failed removal rolled back the whole group.

The private candidate used Kit’s reader and a simulated desktop. It leaves real windows untouched. Whether to offer recovery on a manual launch after a crash remains open in T1678.
