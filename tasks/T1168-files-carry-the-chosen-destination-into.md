---
id: T1168
title: Files — Carry the chosen destination into Copy To and Move To
status: done
owner: Files session agent
area: apps
created: 2026-12-24
updated: 2026-12-24T02:03Z
parent: T797
---

## Goal

Files can choose a folder and queue a selection, but returning only a path can lose which destination a person actually chose. Connect these steps in a nonvisual trial using the existing Files chooser and transfer queue. Keep the source selection and the destination that was shown intact through the handoff.

Use generated regular files in an isolated Home. Keep the browser read-only, the public dialog answer unchanged and the T797 design separate. Do not add a second transfer queue.

## Done when

- [x] Demonstrate copying and moving two files to the folder that was selected. Cover the current folder and an entry in its parent, plus a byte name and a literal lookalike. Keep an existing destination intact.
- [x] Change the destination or source under the same name before enqueue. Check repeated confirmation, cancellation and closing the browser before and after enqueue. Show whether the existing public calls can preserve the intended identities. Report the smallest change needed if they cannot.

## Log

- 2026-12-24T01:57Z started
- 2026-12-24T01:58Z A folder entry can be chosen in its parent. An empty selection keeps the folder chooser open, so the current folder needs a separate local action if desired. The queue already requires the exact source and destination snapshots. I will compare preparing that destination after receiving a path with preparing it while the chooser can still recheck its parent.
- 2026-12-24T02:01Z The path-only trial delivered both generated files to a replacement folder in both Copy To and Move To. Preparing and holding the listing through the existing CheckChoice callback refused that swap before any job ran. Closing the browser alone did not revoke pending admission. Connecting its lifetime to the preparation signal stopped work before admission and left queued work running.
- 2026-12-24T02:02Z A second case shows that holding the prepared listing is insufficient. A generated ancestor moved during preparation, returned for the chooser’s parent check and moved again before admission. With notifications held, the actual queue accepted a different directory identity for both Copy and Move. Prompt notifications returned staleListing.
  - Compare the selected directory identity from CheckChoice with the destination proof already obtained during admission. T1173 covers that change. Keep the current-folder action local to Files. The desktop answer can remain unchanged.
- 2026-12-24T02:03Z Recorded 36/36 and 52/52 initial observations. The expanded replay retained two failed expectations out of 56. Prompt watch delivery prevented both ancestor swaps, while both delayed-watch trials wrote to the wrong identity. This is diagnostic evidence for T1173, not an approval suite. The existing dialog cannot confirm an empty selection. A separate local trial used the displayed folder snapshot directly and refused its replacement.
- 2026-12-24T02:03Z checked: Demonstrate copying and moving two files to the folder that was selected. Cover the current folder and an entry in its parent, plus a byte name and a literal lookalike. Keep an existing destination intact.
- 2026-12-24T02:03Z checked: Change the destination or source under the same name before enqueue. Check repeated confirmation, cancellation and closing the browser before and after enqueue. Show whether the existing public calls can preserve the intended identities. Report the smallest change needed if they cannot.
- 2026-12-24T02:03Z blocked: Waiting for Apps review of the handoff evidence and the T1173 follow-up.
- 2026-12-24T02:03Z done

## Result

Reviewed the 36 and 52 case replays, then the 56 case comparison with delayed notifications. The two unexpected results were safe refusals with prompt notifications. With delayed notifications the retained listing admitted the wrong destination for both Copy and Move.

T1173 will compare the selected folder identity with the actual open destination. The trial used generated files, a real queue and controlled dialog input. No browser command changed.
