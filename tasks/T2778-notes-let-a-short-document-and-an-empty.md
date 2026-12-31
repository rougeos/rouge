---
id: T2778
title: Notes — Let a short document and an empty sidebar stretch and spring back
status: in-progress
owner: kit-coordinator
area: kit
created: 2026-12-30
updated: 2026-12-30T23:24Z
parent: T496
---

## Goal

The owner approved the scrollbar in T496. They also asked for the note and its sidebar to bounce even when everything fits.

Open a one-line note with DocumentEditor, drag vertically and release. The editor needs the same optional behavior as List with shouldBounce, on its own scrolling area. Repeat in List with no rows. Its empty content currently takes a separate path around the scrolling area.

## Done when

- [x] With bounce requested, a short note, a short list and an empty list stretch on a drag and return on release. Check focus, text selection and the scrollbar on a long note.
- [ ] Tell Apps which public options and which checked Mac module the T496 preview can use. Keep current defaults elsewhere.

## Log

- 2026-12-30T10:57Z assigned: Kit agent (short bounce)
- 2026-12-30T10:58Z started
- 2026-12-30T10:58Z Started on kit/t2778-short-bounce. List first: the empty state goes around the scrolling area, so shouldBounce does nothing there; Table has the same path. Then DocumentEditor.
- 2026-12-30T11:43Z DocumentEditor shouldBounce works on the branch (d22b8e15a7): a one-line note stretches like the long list, red without it, selection by drag and the long note's bar unchanged (hosted run 52740262529).
  - The empty List and Table do not stretch yet: my check caught it, looking for why. The first pushed List commit is not ready to take.
- 2026-12-30T13:52Z Both halves are green on hosted runs, each red without the change.
  - List part alone, for kit/joint-81: commit f0de9b5632 (local in the shared repository, patch in the worktree's build folder), on kit/joint-81 at 61bede27ca. A last run on that head is going (52763862188).
  - Both halves, for the Notes preview: kit/t2778-short-bounce at 979c6ec5f9 (run 52744138291).
  - Mac module for that branch: run 52739581701, built at d22b8e15a7; no Rust changed since.
- 2026-12-30T13:57Z The List part is joined to Build 81 (f0de9b5632). The editor's part follows in desktop 82, with the editor.
- 2026-12-30T14:03Z List part is green on kit/joint-81 at 61bede27ca (run 52763862188): typecheck, 303 component tests, empty and short lists stretch. Ready to take: commit f0de9b5632.
  - In these hosted runs the whole scroll-bar suite stops at scroll-bar.horizontal and a snapshot error, with and without this change. The bounce checks were run on their own, so in the whole suite they are never reached there.
- 2026-12-30T15:30Z Editor half on kit/t791-land at cebc2bee0d: scrolling and document checks started on hosted runners, arm64 52781226229 and x86_64 52781245570.
- 2026-12-30T15:33Z What is built of this is on main with the desktop's 81st build (c0b80c9d85) and reaches a computer with image 33. Open until its last points are seen there.
- 2026-12-30T15:44Z kit/t791-land at cebc2bee0d: all six bounce checks and the document parts (lists, tab) pass on arm64 (52781226229) and x86_64 (52781245570). Each run ends red only on the whole scroll-bar suite: scroll-bar.horizontal and a snapshot error, as on the other bases.
- 2026-12-30T15:44Z checked: With bounce requested, a short note, a short list and an empty list stretch on a drag and return on release. Check focus, text selection and the scrollbar on a long note.
- 2026-12-30T15:44Z The editor's half passes on both processors (52781226229, 52781245570) and is joined into the branch of desktop 82; Apps has the head.
- 2026-12-30T18:52Z assigned: kit-coordinator
- 2026-12-30T23:24Z What is built of this is on main with the desktop's 82nd build (3fe5ae3bbe), checked on both processors. It reaches a computer with the image that takes this build, which OS decides. Open for the points left under "Done when".
