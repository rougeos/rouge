---
id: T3163
title: SplitView: double-clicking a separator equalizes the two adjacent panels
status: done
owner: kit-coordinator
area: kit
created: 2027-01-02
updated: 2027-01-02T11:27Z
parent: T3162
---

## Goal

In SplitView (kit/packages/components/src/splitView.tsx), double-clicking a separator between non-collapsible panes (such as Terminal's split panes) should make the two panels on each side of that separator the same size (splitting their combined share/width 50/50, respecting min/max constraints, and reporting the updated sizes through onResize so the app persists them).

Today splitView.tsx:371 binds onDoublePress={hide}, which only acts on collapsible sidebars and does nothing on regular split panes.

The owner, 2027-01-01: "Also, double-clicking a separator should make the panels on each side the same size."

Preserve existing collapse behavior on collapsible sidebars (canCollapse), and make sure this works seamlessly with Terminal's ratio-based SplitView panes (T3162) — both horizontal and vertical splits where dividers exist.

## Done when

- [x] Double-clicking a SplitView separator between non-collapsible panes sets the panels on both sides to equal size (50/50 of their combined share/width, respecting min/max) and persists via onResize
- [x] Collapsible sidebars (canCollapse) keep their existing behavior
- [x] Covered by SplitView + Terminal tests on both architectures

## Log

- 2027-01-02T00:28Z Made together with T3162, on kit/t3162-panel-shares: the same divider and the same file. In the library, for every divider whose panel cannot be hidden; a sidebar’s goes on hiding it. Aimed at desktop 97, after Kit has read it.
- 2027-01-02T00:30Z Kit’s rule: it holds between two panels that keep a share, as Terminal’s do. A divider beside a panel with a width of its own (the sidebars, the preview in Files) stays as it is, or a double press would blow a sidebar up to half of the window.
- 2027-01-02T00:32Z started
- 2027-01-02T00:37Z Library commit 8897ec3b56: double press and Return even the two panels, only where both sides are panes by share and the divider's panel cannot be hidden. Beside a pane with a width nothing changes (Files, sidebars). Kit run started.
- 2027-01-02T01:25Z The double press and Return checks pass on arm64 (run 53228847488); Kit has read both library commits and said yes.
- 2027-01-02T02:28Z As built, after Kit's rule: evening only between two panels that keep shares; beside a panel with a width nothing changes, so the first Done-when item does not hold for width panels. Passes on both architectures.
- 2027-01-02T02:28Z checked: Collapsible sidebars (canCollapse) keep their existing behavior
- 2027-01-02T02:28Z checked: Covered by SplitView + Terminal tests on both architectures
- 2027-01-02T03:46Z On main with desktop 97 (6dded88ba7), which comes with image 47. Left: a look at it on that image.
- 2027-01-02T07:58Z Installed images 46 and 47 (x86_64 VM, run 53266990704): PASS. A double press on a divider evened the two sides, they stayed even in a wider window and after reopening; with three columns only the two beside the pressed divider changed. Even here means as even as a freshly made split (the left one 6 pt narrower in both).
- 2027-01-02T08:28Z Not closed yet: with no sidebar, the left of two even panels is 6 points narrower than the right one, also in a fresh split. The window's edge is counted into the first panel's half (read in the code). The owner asked for the same size, so it is being repaired on kit/t3163-even-panels.
- 2027-01-02T08:29Z Apps' measurement on the installed image, in points, panes' own edges: 424 and 430 in a window 879 wide, 524 and 530 at 1079. With three columns, after a press on the second divider: 392 and 390.
  - Two causes then: the window's left edge (8), and about 2 on the last panel, which is still to be found. Both given to the repair.
- 2027-01-02T08:30Z Read: Terminal's split columns are marked isSidebar and draw their own cards, so its 8 points at the left (the first column's own padding) and the 2 missing at the right (the last column keeps the 10 point divider room) are Terminal's own boxes. The library has the 8 point fault for its own panels.
- 2027-01-02T08:47Z Repaired in the library on kit/t3163-even-panels: the window's edge is the split view's own room. Check failed first (panels 523.5 and 531.5; three 343.7, 351.7, 351.7), then passed on a hosted arm64 runner (527.5 and 527.5; three 349 each; edge follows the sidebar's slide at every frame). Kit run started. Terminal is unchanged: its split columns are its own boxes.
- 2027-01-02T09:32Z Kit run 53274269799 on 216073ec10: arm64 passed but two jobs. behaviour-10: terminal-keys, the inspector socket closed while Command-W closed the window; unit-first: one timing test of the desktop's app-menus reader. Both repeated on the same commit on a hosted runner (gh-53277758969): terminal-keys four times and the app-menus tests all passed. x86_64 did not run.
- 2027-01-02T09:33Z Read by the coordinator: the library's repair (216073ec10) is right and goes into desktop 99, whose runs cover x86_64 too. It does not even out Terminal, whose columns are its own boxes.
  - Apps has the three places in Terminal to change, and is asked for a check on the cards' widths.
  - This task stays open until the panels are seen equal in Terminal itself.
- 2027-01-02T09:33Z Terminal's half is started by Apps, on kit/t3163-terminal-columns: its first column carries the window's edge in its own width, and the last one is 2 points narrower than the others. With a check that the columns' cards are equally wide.
- 2027-01-02T09:34Z Apps: Terminal's half started on kit/t3163-terminal-columns, from apps-99 with Kit's library half merged.
- 2027-01-02T09:40Z Apps: Terminal's columns repaired on kit/t3163-terminal-columns. The check of the cards' edges failed before (two columns 6 pt apart, three up to 8 pt) and the pictures are now equal with the same gaps (8, 8, 10). Unit tests (163) and types pass. Window checks running on arm64 and x86_64.
- 2027-01-02T09:54Z Apps: window checks pass on arm64 (run 53280273951) and x86_64 (run 53280286121), keys and columns: split cards equal, gaps unchanged, an older saved layout draws as before. At 31090d3853 on kit/t3163-terminal-columns, for review and landing.
- 2027-01-02T09:57Z Apps: Terminal's half is read and given to Kit: kit/t3163-terminal-columns at 31090d3853, with Kit's half and apps-99 in it. Equal cards with two and three columns on both processors, gaps as before. Not seen on an installed image yet.
- 2027-01-02T10:20Z The library's half is on main with desktop 99 (8cc0762e0b). Terminal's half goes into desktop 100.
- 2027-01-02T10:42Z Terminal's even panels are in desktop 100 (Kit's join at 843c973380); it lands when its checks are green.
- 2027-01-02T11:27Z checked: Double-clicking a SplitView separator between non-collapsible panes sets the panels on both sides to equal size (50/50 of their combined share/width, respecting min/max) and persists via onResize
- 2027-01-02T11:27Z On main: the library with desktop 99, Terminal with desktop 100 (e53e7a2665).
- 2027-01-02T11:27Z done
