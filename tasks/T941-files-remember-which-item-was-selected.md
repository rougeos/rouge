---
id: T941
title: Files — Remember which item was selected in an Open dialog
status: done
owner: Files dialogs agent
area: apps
created: 2026-12-23
updated: 2026-12-23T17:45Z
parent: T659
---

## Goal

Files can display a folder for a long time before someone confirms a selection. If an item changes under the same name, the chooser needs to know that before handing it to the desktop.

Try the identity supplied by Kit when a person selects a row. Compare with identifying every item as the folder opens. Keep the trial separate from real grants, window design and the policy in T929.

## Done when

- [x] Check the identity of a folder and each selected item under the Kit T935 contract. Distinguish a confirmed change, an unavailable folder, an unsupported item and a file system without stable identities.
- [x] In a generated folder with 10,000 entries, compare identifying a single item, 1,000 items and the entire listing. Measure time and open handles while the person waits.
- [x] Exercise a replacement under the same name, a second selection, cancellation and an out-of-order reply. Report what Files can pass to Kit before applying the choice in T929.

## Log

- 2026-12-23T17:32Z Kit confirmed the initial handoff in T935. Each request owns its pending choice. A retry or cancellation releases the old one. A late answer from a previous attempt cannot replace a newer selection.
  - Record identity at selection and compare its cost with reading the whole folder. The prototype issues no grants.
- 2026-12-23T17:33Z started
- 2026-12-23T17:33Z Reading the two current Kit proposals. Files observeSelection already checks an accepted listing and reopens ancestors, but reduces missing, failed and unavailable item answers to the same empty slot. It also drops non-identified parents.
  - The existing Linux build machine has the pinned Rust sources cached. Trying just Kit’s identity code and Node binding offline in build/t941, with no renderer or service.
- 2026-12-23T17:34Z Built just the kit-core identity source and the Node Identify task in an isolated release module with the pinned offline dependencies. The real Kit wrapper reported a 33-byte identity for a generated item on Linux arm64 tmpfs, and missing for an absent name. No full host, renderer or service.
- 2026-12-23T17:35Z On Linux arm64 tmpfs with 10,000 generated rows and 21 measured rounds, listing alone took a median 7.136 ms and sorting and indexing took 1.876 ms.
  - Files observeSelection took median and p95 times of 0.365 and 0.494 ms for one, 1.180 and 1.408 ms for 1,000, and 7.738 and 9.357 ms for all 10,000. One batch and two folder checks per observation. Zero generated Home handles remained open while choosing.
  - The identity bytes alone totalled 66, 33,033 and 330,033, including the folder. This supports observing selected rows only.
- 2026-12-23T17:35Z checked: In a generated folder with 10,000 entries, compare identifying a single item, 1,000 items and the entire listing. Measure time and open handles while the person waits.
- 2026-12-23T17:36Z The controlled RequestTurn simulation distinguished replaced rows, missing items, renamed or replaced folders and unsupported links. In-place edits kept their identities. A real shared volume returned unavailable/fileSystem, which the simulation kept separate from changed or a failed lookup.
  - The delayed observation and pin probes covered reselect, supersession, explicit release, a second independent chooser and abort. No request retained a generated directory handle after release.
  - Files labels links as symlinks and refuses Open on a link. The real folder cache rejected a folder link with ENOTDIR. Walking through links as proposed in T935 is not supported.
- 2026-12-23T17:36Z checked: Check the identity of a folder and each selected item under the Kit T935 contract. Distinguish a confirmed change, an unavailable folder, an unsupported item and a file system without stable identities.
- 2026-12-23T17:36Z checked: Exercise a replacement under the same name, a second selection, cancellation and an out-of-order reply. Report what Files can pass to Kit before applying the choice in T929.
- 2026-12-23T17:38Z Second comparison with 10,000 plain names, measured through sorted rows ready. The median was 6.049 ms with no identity scan and 16.287 ms with a scan before sorting. This is serialized work in memory, without rendering. Ten repeat runs passed after waiting for asynchronous descriptor closes.
  - Recommendation for T935 is one batch on selection, keeping the full typed folder and item answers through the same listing checks. The current restore projection loses failures and unavailable reasons. A real RequestTurn, grants and T929 remain separate. Findings and repeat commands are in the isolated build report.
- 2026-12-23T17:44Z Reviewed the selection comparison and replay with Kit. A single batch at selection avoids work on unrelated rows. Selection and restoration need different information.
  - Retain all typed results until the choice ends. File links and folder navigation are tracked separately in T943. The T935 request object is still a proposal.
- 2026-12-23T17:45Z done

## Result

Recorded the trial on main in ff6505ba2. A batch at selection took 0.37 ms for one item and 1.18 ms for 1,000. No handles stayed open while choosing.
Linux arm64 used generated folders in memory and a simulated confirmation. T946 covers the real Files logic, T935 the bridge and T929 the response to replacement.
