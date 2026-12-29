---
id: T2613
title: Desktop: the dock is reached by the keyboard
status: in-progress
owner: kit-coordinator
area: kit
created: 2026-12-29
updated: 2026-12-29T17:48Z
blocked: waiting for the owner's answer
waiting: the owner
parent: T2602
---

## Goal

No key leads to the dock. Whoever works by the keyboard alone, with a screen reader or without, cannot reach its folders, its menus and what is only there (T2602, row 3).

macOS uses Control-F3 for it, and the arrows, Return and Escape from there. Our behaviour follows macOS (D63), so that is the start of the design.

## Choice

Control-F3 now brings the keyboard to the dock, and the arrow keys move a ring from icon to icon. The ring is amber and drawn just inside each icon's edge, so on the yellow Downloads folder it can hardly be seen.

Where should the ring be drawn? It is only seen while the keyboard is in the dock.

1. Around the icon, with a small gap: it shows on the dock's own background, whatever the icon's color
2. Inside the icon's edge, as it is now: the folder's name above it still says where you are

Lean: 1

## Done when

- [x] A key brings the keyboard to the dock, arrows go through it, Return opens, a key opens an item's menu and Escape leaves
- [x] The key is one that no app of ours uses, and it stands in the list of shortcuts

## Log

- 2026-12-29T15:47Z started
- 2026-12-29T15:47Z Started on branch kit/t2613-dock-keys: reading the dock, the bar's keyboard way and the compositor's keys.
- 2026-12-29T15:59Z Built and pushed to kit/t2613-dock-keys (compositor dock_keys.rs, dock walk, launcher entry, docs; TS checks green). Hosted arm64 jobs running: compositor tests and steps, and the dock/launcher/bar/lock behaviour parts.
- 2026-12-29T16:23Z Arm64 hosted runs: compositor unit tests 746 and menus 23 green, menu, system-key, launcher, dock, lock, reader steps green, dock/launcher/bar/lock parts green; dock_key and dock-keys had failures in the checks themselves (ring color, a race in the test, hidden-dock setup, desktop press semantics T560), fixed and rerunning (gh-52558826261, gh-52558844689).
- 2026-12-29T17:02Z Green on arm64 and x86_64 hosted runners: compositor unit tests (746) and menus (23), dock_key and the menu, system-key, launcher, dock, lock and reader steps (gh-52565308659, gh-52564212333), the dock-keys, dock, folders, launcher, bar-walk, app-menus, switcher and lock parts (gh-52565338490, gh-52565268608). Ten compositor faults each seen red (gh-52565385291). Dock UI faults running (gh-52565449307).
- 2026-12-29T17:14Z checked: A key brings the keyboard to the dock, arrows go through it, Return opens, a key opens an item's menu and Escape leaves
- 2026-12-29T17:14Z checked: The key is one that no app of ours uses, and it stands in the list of shortcuts
- 2026-12-29T17:14Z Done on kit/t2613-dock-keys (97b8c73029). Ten dock UI faults each seen red (gh-52565449307). Not marked done; for the coordinator: review and land. Pictures: hosted run gh-52565268608 files (light and dark, bottom dock; there is no side dock).
- 2026-12-29T17:19Z Read by the coordinator and in the seventy-fifth's joint branch, with Control-F3 in the desktop's spec.
  - One repair at the join: the ring's classes stand one a line, as the structure check asks. The dock's checks run again there on both processors.
- 2026-12-29T17:20Z asked: Control-F3 now brings the keyboard to the dock, and the arrow keys move a ring from icon to icon. The ring is amber and drawn just inside each icon's edge, so on the yellow Downloads folder it can hardly be seen. Where should the ring be drawn? It is only seen while the keyboard is in the dock. (1: Around the icon, with a small gap: it shows on the dock's own background, whatever the icon's color; 2: Inside the icon's edge, as it is now: the folder's name above it still says where you are)
- 2026-12-29T17:25Z The two jobs on the joint branch judged nothing: no compositor was built there, and a job of parts that are skipped ends green. Started again with everything built.
- 2026-12-29T17:45Z On the joint branch, with everything built: the dock's keys all pass on x86_64. On arm64 the dock lost the keyboard after a folder opened as a list, and three later checks fell with it.
  - On both, one check of an app that ends under another name does not see its mark (dock.a-crash-under-another-id, dock.no-window-under-another-id); it was green before the join. Both go back to the piece.
- 2026-12-29T17:48Z Merged kit/joint-75. Repair pushed (4182c962f7): a folder shown as a list kept the focus on a removed element when the view was stored after its menu closed; the mark check now waits for the picture. Proving both in gh-52578705307 (arm64) and gh-52578721435 (x86_64).
