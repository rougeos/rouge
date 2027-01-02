---
id: T3163
title: SplitView: double-clicking a separator equalizes the two adjacent panels
status: in-progress
owner: kit-coordinator
area: kit
created: 2027-01-02
updated: 2027-01-02T08:47Z
parent: T3162
---

## Goal

In SplitView (kit/packages/components/src/splitView.tsx), double-clicking a separator between non-collapsible panes (such as Terminal's split panes) should make the two panels on each side of that separator the same size (splitting their combined share/width 50/50, respecting min/max constraints, and reporting the updated sizes through onResize so the app persists them).

Today splitView.tsx:371 binds onDoublePress={hide}, which only acts on collapsible sidebars and does nothing on regular split panes.

The owner, 2027-01-01: "Also, double-clicking a separator should make the panels on each side the same size."

Preserve existing collapse behavior on collapsible sidebars (canCollapse), and make sure this works seamlessly with Terminal's ratio-based SplitView panes (T3162) — both horizontal and vertical splits where dividers exist.

## Done when

- [ ] Double-clicking a SplitView separator between non-collapsible panes sets the panels on both sides to equal size (50/50 of their combined share/width, respecting min/max) and persists via onResize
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
