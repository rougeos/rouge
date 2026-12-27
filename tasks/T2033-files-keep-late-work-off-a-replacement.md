---
id: T2033
title: Files — Keep late work off a replacement disk
status: done
owner: apps-disk-lifetime
area: apps
created: 2026-12-27
updated: 2026-12-27T11:52Z
parent: T2031
---

## Goal

Check how Files distinguishes a mounted volume from a different one that takes its place. Trace the current cache, window, preview and transfer state. Try the smallest independent model on generated data before wiring any controls.

Include a reused label and mount location, separate volumes of one device, interrupted work and an old reply after reconnect. Keep this independent of the choice of when to mount.

## Done when

- [x] Identify places that currently assume Home and show how the wrong listing or action could reach a replacement. Test a private alternative on generated data, including two windows and a late transfer reply.
- [x] Distinguish safe eject, loss, busy and partial failure. Keep the original on interruption and require a fresh choice before sending work to another attachment. Report the replay and limits.

## Log

- 2026-12-27T11:42Z started: Tracing window state, cache, previews and transfers before replaying disk changes with generated data.
- 2026-12-27T11:43Z Files opens one Home cache. History, saved windows, chooser replies and both transfer endpoints use relative paths.
  - A disk clone can share the lasting identities the chooser and transfer queue check. FAT and exFAT cannot supply them (Kit fs README).
  - The trial will separate each attachment, volume and period of access while keeping Home and a single queue available.
- 2026-12-27T11:44Z The chooser passes unavailable identities through to Kit. File transfer admission refuses them.
  - The queue copies just the current path fields and three identity proofs, so adding a disk id at the call site alone would lose it.
  - The headless trial loads the current cache, preview, thumbnail, selection and transfer modules. It will also try remounting one volume on the same device.
- 2026-12-27T11:47Z With generated rows, equal path and folder stamp and no watch event, reusing the current cache showed the old row. Cloned identity bytes also passed the saved selection check.
  - Two modeled disk windows became unavailable on loss. Home stayed open. A new visit after reconnect saw only the replacement.
  - One delayed preview handle closed, one picture was discarded and no late listing appeared. A late copy reply on an interrupted move left the original intact.
- 2026-12-27T11:47Z checked: Identify places that currently assume Home and show how the wrong listing or action could reach a replacement. Test a private alternative on generated data, including two windows and a late transfer reply.
- 2026-12-27T11:49Z The current dialog handed unavailable evidence to a stand-in for Kit. Cancelling aborted the check and ignored a late answer. The current queue refused a transfer with no evidence, preserved a late commit and stopped at otherVolume.
  - In the generated trial, both a running write and a stopping write kept eject from starting. A second drive continued working.
  - Closing released both windows’ readers and the pending chooser. A busy refusal required both windows to read again. A partial failure restored only the confirmed surviving mount.
- 2026-12-27T11:51Z The remaining generated cases passed. A renewed mount on the same device rejected the earlier choice. Its sibling stayed readable. A read-only mount refused save, copy in and move out.
  - Failed or overdue release required a fresh grant. An external closing event released idle work and kept an active write until its producer replied.
  - Only explicit whole-device confirmation reported safe eject. Six ambiguous outcomes gave no such result.
- 2026-12-27T11:51Z Replay and notes are in ignored build/t2033. Run python3 -B build/t2033/run.py on macOS. The locked run passed at normal pressure.
  - Generated data exercised current Files modules and a separate model. Real volumes, native I/O, portal handoff, recovery after service restart, UI and both target architectures remain untested here.
  - Use the opening as well as the attachment when binding a directory. Keep D504 launch limits and D548 move restrictions.
- 2026-12-27T11:51Z checked: Distinguish safe eject, loss, busy and partial failure. Keep the original on interruption and require a fresh choice before sending work to another attachment. Report the replay and limits.
- 2026-12-27T11:51Z Review caught a mismatch between a late committed copy and the phase shown after a busy refusal. Corrected the model and reran successfully.
  - A confirmed copy is final on that attempt with no retry. An interrupted move reports the copy alone and keeps its source.
- 2026-12-27T11:52Z Reviewed the current Files modules and reran the final generated replay. On reuse the control showed the earlier row. After scoping the cache to one mount, no late row or picture appeared and the late handle closed once.
  - All six ambiguous eject cases withheld the safe message. A confirmed copy stayed final on that attempt after a busy refusal. An interrupted move with a published copy kept its source.
- 2026-12-27T11:52Z done

## Result

The replay reproduced reuse of an earlier listing and selection evidence. The model followed each connection and mount separately. A new visit saw the replacement. The old chooser and transfer could not continue on it.

Carry the mount through the browser, chooser and both ends of the shared transfer queue in T2031. The queue currently drops extra fields. T2037 covers items on FAT and exFAT.

These are generated cases and a review of the current modules. Native writes, the document portal, service restart and real ejection still require integration checks.
