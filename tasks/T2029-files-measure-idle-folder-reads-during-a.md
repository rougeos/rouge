---
id: T2029
title: Files — Measure idle folder reads during a burst of edits
status: done
owner: apps-idle-folders
area: apps
created: 2026-12-27
updated: 2026-12-27T11:37Z
parent: T1882
---

## Goal

The session keeps up to 16 folder listings warm after closing the browser. T1882 counted the watches after visits. Check the cost of changes while the browser is closed and when another folder is still visible.

Use generated rows and controlled notifications under build. Keep the current behavior for a user opening Home after an edit. Leave the installed app and design branches alone.

## Done when

- [x] Measure listings read and work retained during repeated changes to one or several idle folders. Include a quiet baseline and one folder with a visible reader. Compare time to the latest rows after reopening.
- [x] Check deletion and replacement while idle, including two rapid changes during a held read. Record whether visible work has to wait, what drains on close, a replay command and the limits. If read amplification is material, compare a narrow private change without changing the app.

## Log

- 2026-12-27T11:29Z started
- 2026-12-27T11:30Z At 2e9ed22ad every watch event marks a listing stale immediately. The cache reuses a pending request but a changed folder gets another pass if the event came during a read.
  - Visible subscriptions get the next free listing slot. All three can already be in use. The replay will hold responses and check Home through the same subscribe and prepareForOpen sequence used on launch.
- 2026-12-27T11:31Z Two quiet Mac timer cycles at 16 watched folders checked 32 directory stamps and read zero listings. Twelve changes in one turn read one listing. Letting each read finish between changes read 12.
  - Fifteen idle folders and 12 such rounds read 180 listings. With one folder visible, 168 idle and 12 visible reads gave 12 visible updates. All settled at 16 watches and no pending reads.
  - Trying a private fixed wait for idle watch events only. Keep marking stale immediately and let a subscriber or explicit request bypass the wait.
- 2026-12-27T11:32Z A private 40 ms window cut 180 idle reads to 45 in the same spaced replay. With a visible reader, idle reads went from 168 to 42 and all 12 visible updates arrived.
  - Both versions returned only the latest rows after two replacements during a held read. A missing folder lost its watch and reopened correctly before and after eviction. Home refreshed without a subscriber.
  - A direct subscriber, preload and window preparation each bypassed the private wait. Once all three slots were held, both versions still waited for one reply.
- 2026-12-27T11:34Z Both replay orders passed. After 31 immediate Home opens per run following preview changes, the median was 0.10–0.18 ms on main and 0.10–0.11 ms privately. Settled opens read no listings.
  - A rename with no reader was visible in the cache after about 1–2 ms on main and 41–42 ms privately. The private delay saved no listings for same-turn changes or changes 50 ms apart.
  - Closing the browser removed its listener. Shutdown dropped watches, timers and queued work. All three held reads drained without late callbacks.
  - Repeat with build/t2029/replay. This measures cache readiness on tiny generated Mac folders with injected events, excluding Linux delivery, drawing and power use. No product changes.
- 2026-12-27T11:35Z The first run of 12 existing cache checks on the unchanged source passed ten. My Node test options refused the fixture symlink and a separate native watch missed the three second deadline.
  - Repeating on both versions with the normal Node test permissions and fresh generated folders.
- 2026-12-27T11:35Z The same 12 existing Mac filesystem checks passed in 5.03 s on the baseline and 4.53 s on the private copy. I ran the two separately because a pressure warning between them deferred the second start.
  - The fixture could now create its symlink and both native watches delivered the mutation before the timeout. No test or deadline changed.
- 2026-12-27T11:37Z I reread the scheduling changes and repeated the controlled replay. Both runs finished with no watches, timers or late callbacks. At 10 ms intervals I counted 180 and 45 idle reads. The two controls showed no saving.
  - For immediate opens after changing a preview the median was 0.088 and 0.093 ms across 31 opens. With no reader, Home took 1.26 and 41.40 ms to show the rename. Real edit frequency and energy use remain unknown.
- 2026-12-27T11:37Z checked: Measure listings read and work retained during repeated changes to one or several idle folders. Include a quiet baseline and one folder with a visible reader. Compare time to the latest rows after reopening.
- 2026-12-27T11:37Z checked: Check deletion and replacement while idle, including two rapid changes during a held read. Record whether visible work has to wait, what drains on close, a replay command and the limits. If read amplification is material, compare a narrow private change without changing the app.
- 2026-12-27T11:37Z done

## Result

A fixed 40 ms wait reduced reads by three quarters for idle folders with repeated 10 ms notifications. All 12 visible updates arrived and opening the folder skipped the wait. Occupied slots still delayed readers.

The private trial added about 40 ms to an unattended refresh. Check native event spacing on real folders before changing the app. This trial did not measure memory, rendering or battery use.
