---
id: T1981
title: Files — Check what a stopped folder can report after reopening
status: done
owner: Files transfer reviewer
area: apps
created: 2026-12-27
updated: 2026-12-27T06:42Z
parent: T1170
---

## Goal

Compare the stopped folder shown in T1935 with what the current transfer queue and database can prove on reopening (D549). Use generated files and an isolated database. Leave the active T797 and T1689 designs alone.

Try a stop after one file finishes, a result arriving after Stop and a restart before a result is committed. Keep unrelated work at the destination intact. Identify what belongs in Files and what requires an answer from Kit.

## Done when

- [x] Trace the current queue and replay what a second reader and a reopened database can see. Distinguish a known completed file from an uncertain one. State which part uses a stand-in.
- [x] Review the gap against D549 and the existing Kit work. Record the smallest next step without claiming support for a real folder producer.

## Log

- 2026-12-27T06:36Z started: Tracing a pending stop in the current transfer queue and journal. I will compare the final count and uncertain outcomes across readers and process restart with generated data.
- 2026-12-27T06:36Z Files rejects a directory selection for Copy. Kit returns an open folder from createFolder on supported Linux volumes and a final answer for each regular copy. The walk belongs in Files.
  - I will compare one simulated folder request with a group of existing file requests. A zero-byte second file will make a late success indistinguishable by bytes alone.
- 2026-12-27T06:38Z Ten generated cases passed with two shared readings, another SQLite connection and a fresh process. After a stopped simulated folder request, one and two completed children both gave 3 bytes live and just canceled on disk.
  - Separate file rows retained A as copied and C as canceled. B became copied even when its zero-byte result arrived after Stop. Exiting before or after publishing B left it uncertain in both cases. A rejected answer stayed uncertain too. No replays ran on reopen.
- 2026-12-27T06:40Z The generated originals, copies and unrelated work kept their contents and file identities through reopen. A same-name folder replacement did not change the journal. The journal has no created-folder identity for Show in Files.
  - Recommend a Files trial linking child answers to one folder attempt and its verified destination. Count confirmed copies once, including late zero-byte successes. Keep unanswered claims uncertain.
  - The optional native file control stopped before launch at elevated memory pressure. The ten controlled cases and replay are ready for review. No real folder producer was exercised.
- 2026-12-27T06:42Z I repeated the ten isolated database cases and ran the additional native control at normal pressure. The first file shared storage. The second was empty and its answer was held past the Stop request. Both real copies wrote zero measured bytes and reopened as two successful results.
  - Kit identified the original folder after reopening and distinguished its replacement. The test kept that identity outside the journal. This Mac cannot use Kit’s Linux folder creation, so the example supplied a generated folder. No automatic replay or actual folder walk.
- 2026-12-27T06:42Z checked: Trace the current queue and replay what a second reader and a reopened database can see. Distinguish a known completed file from an uncertain one. State which part uses a stand-in.
- 2026-12-27T06:42Z D549 needs the count of confirmed child answers tied to the folder attempt. A general batch and a byte count cannot supply it. Try the existing Kit operations with a private parent record first. Recheck the parent and folder identities before offering to show a destination. Keep unresolved answers uncertain under D529.
- 2026-12-27T06:42Z checked: Review the gap against D549 and the existing Kit work. Record the smallest next step without claiming support for a real folder producer.
- 2026-12-27T06:42Z done

## Result

The journal preserves individual file answers, including a late zero-byte success. A single canceled result cannot tell one completed child from two. Files still needs a folder producer and a way to associate its answers with the original folder.
