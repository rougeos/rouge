---
id: T1085
title: Files — Try creating the destination folder during Save
status: done
owner: Files dialogs agent
area: apps
created: 2026-12-23
updated: 2026-12-23T22:38Z
parent: T659
---

## Goal

A person saving an attachment may need a new folder before choosing the final name. Try using the existing Files folder creation operation from the Save controller in a disposable trial.

Keep the draft and filter, enter only the intended folder and verify where confirmation goes. This trial uses generated files. It leaves the design and desktop route unchanged.

## Done when

- [x] Show what happens when a person creates a folder while Save has a draft and an existing picture selected. Check the new listing and the precise destination the caller would receive.
- [x] Check name conflicts, changing folders, caller cancellation and late replies. Keep existing entries intact. No automatic deletion or grant from creating a folder.
- [x] Report a repeatable trial and the smallest integration step for T659. Keep the current preview, permissions and production tree unchanged.

## Log

- 2026-12-23T22:31Z started
- 2026-12-23T22:32Z createFolder opens the listed parent, uses mkdir without replacement and refreshes the parent before returning. The refreshed listing can invalidate the Save snapshot even in a successful operation. Comparing a direct update with a request-local operation that can survive its own refresh and retire on a new visit.
- 2026-12-23T22:33Z Reproduced the stale initiating snapshot after a successful mkdir. A request-local trial preserved the name and filter while entering twelve empty children and a byte-named parent’s child. A second Save saw the new listing and retained its selection, but an unchanged draft stopped reaching pinChoice after that refresh. Checking this separately from a real replacement.
- 2026-12-23T22:36Z Three replays entered a different directory when the created folder was renamed and its name reused before mkdir returned to Files. Comparing two real observations caught later substitutions only. Highlighting the refreshed row instead prevented confirmation on that folder and kept the draft through an explicit Open. Extending that route to the final checked destination.
- 2026-12-23T22:37Z Five Linux replays of the smaller route stayed in the parent and highlighted the displayed folder in 0.465–0.527 ms. Explicit Open via useDialogLinks and useNavigation took 1.646–1.821 ms on generated tmpfs data.
  - Cover.svg and the picture filter survived. Only explicit Save sent the precise folder identity, bytes and missing leaf to the controlled host. A successor with an existing file required Replace. Interrupted Open retried without another mkdir. Changed selection or navigation superseded late Open.
  - Every run recorded 22 chosen answers, one abandoned pin released and zero open requests. Conflicts preserved existing entries. No grants or automatic deletion. Replay with bash build/t1085/check. Recommend highlight and separate Open. T1087 covers the unchanged draft on shared refresh.
- 2026-12-23T22:37Z checked: Show what happens when a person creates a folder while Save has a draft and an existing picture selected. Check the new listing and the precise destination the caller would receive.
- 2026-12-23T22:37Z checked: Check name conflicts, changing folders, caller cancellation and late replies. Keep existing entries intact. No automatic deletion or grant from creating a folder.
- 2026-12-23T22:37Z checked: Report a repeatable trial and the smallest integration step for T659. Keep the current preview, permissions and production tree unchanged.
- 2026-12-23T22:37Z blocked: Waiting for Apps review of the explicit Open trial and the limit on proving creation identity.
- 2026-12-23T22:38Z unblocked: Compared the trial source with c02cc60c3, reviewed the chooser handoff and repeated the isolated run. My 13 outcome records matched all five previous runs apart from timings.
- 2026-12-23T22:38Z done

## Result

Highlighting the listed folder and waiting for Open preserved the name and filter. Only a separate Save handed off the checked destination. A file already present there required a new Replace. The controlled host received 22 answers and released one abandoned attempt. No request remained open.

An automatic visit by name entered a different folder after a rename and immediate reuse of the old name. Checking a folder after creation cannot prove the identity of the one created before that check. The trial made no live grants or changes to the app.
