---
id: T1965
title: Software — Check what a fresh session knows about a completed install
status: done
owner: Software installation agent
area: apps
created: 2026-12-27
updated: 2026-12-27T05:45Z
parent: T508
---

## Goal

T1777 compared the source after Install within the same session. Check which evidence survives when the last window closes before the service reports completion. Compare with leaving one window open.

Exercise the current controllers with generated replies. Keep the service contract in T1773 and leave live installs alone.

## Done when

- [x] Observe the same and changed source across a restart with a retained and a missing job. Track an intervening reinstall and a missing installation identity. Separate the job outcome from proof of the reviewed source.
- [x] Count writes and check cancellation rights after reopening. Identify the minimum evidence a future caller would need and what it cannot infer. Keep the replay and any experimental change private.

## Log

- 2026-12-27T05:40Z started: Comparing a fresh session with one window left open when the install finishes. Using generated job and inventory replies.
- 2026-12-27T05:41Z The final Watch reader clears the shared request map. A new Watch can still show a job, so the replay will record the visible job separately from its acknowledgement, Cancel and the reviewed source.
  - The first local reading matches by build until an installation identity is available. Comparing reinstalls before and after that reading.
- 2026-12-27T05:42Z All 18 fresh process cases showed no inherited request, Cancel, automatic write or source comparison. The job rows showed a retained result or an active download when supplied.
  - One surviving window kept Done and compared the marks. A new installation identity after a known one gave unknown. With no first identity, a later reinstall of the same build inherited the comparison. Checking the case where Done was missed during a move.
- 2026-12-27T05:43Z The comparison also returned for an unrelated reinstall after a List with no copy at all. The earlier Done was genuine. With no recorded identity, the first same-build copy was treated as its own even after a known gap.
  - A missed end during a move kept the old request pending through a local reread. Selecting the current supplier cleared that state without a write.
- 2026-12-27T05:44Z Final offline replay at fd8cea679 used two Node processes. The first sent one Install in each of 17 independent starts. The 18 fresh cases sent no writes. Neither process sent Cancel, Remove or Update.
  - Six intermediate renders exposed an Install callback as a live job finished. Each belonged to a retired page and sent nothing when invoked.
  - The job row cannot tie a later copy to its completion. Keep evidence of the reviewed build, source mark, acknowledgement and outcome separate from the identity of today’s copy. Handed the trace to the coordinator.
- 2026-12-27T05:45Z I repeated the 35 cases in two processes and read the source. The 18 fresh sessions sent no writes. After an observed absence, a known installation identity prevented a new copy from inheriting the result. Without one, the comparison could return for a different copy.
  - The service can report an unknown installation for an account copy if it cannot read the branch folder’s metadata. That is separate from an app which came with the image. A missed completion during a change of source kept the request pending until a fresh selection.
- 2026-12-27T05:45Z checked: Observe the same and changed source across a restart with a retained and a missing job. Track an intervening reinstall and a missing installation identity. Separate the job outcome from proof of the reviewed source.
- 2026-12-27T05:45Z checked: Count writes and check cancellation rights after reopening. Identify the minimum evidence a future caller would need and what it cannot infer. Keep the replay and any experimental change private.
- 2026-12-27T05:45Z done

## Result

A fresh session can list a retained job. It inherits no cancellation right or proof of the reviewed source. A live peer can attach a comparison to a reinstall after an observed gap. Correct that case separately. The service replies here were generated.
