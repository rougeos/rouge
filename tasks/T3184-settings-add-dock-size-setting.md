---
id: T3184
title: Settings: add Dock size setting
status: in-progress
owner: apps-coordinator
area: apps
created: 2027-01-02
updated: 2027-01-02T09:20Z
blocked: Waiting for the owner's answer about the page, in the thread. Kit's part (T3183) is on main with desktop 98
waiting: the owner
parent: T372
preview: canvas kit/t3184-dock-size: Apps/Settings/Dock: the way there; Apps/Settings/Dock: full; Apps/Settings/Dock: the window at its smallest
---

## Goal

Expose a Dock size setting in Settings (Desktop & Dock section, aligned with T372) that reads and writes the live dockSettings database so adjusting the size updates the Dock immediately.

The owner, 2027-01-01: "Needed setting: dock size. Also to check: dock behavior when many items."

Depends on T3183 for the continuous numeric dockSettings.size range in shell-dock (existing regular/small values remain supported).

## Thread

- 2027-01-02T01:56Z agent, iteration 1: The Dock has its own page in Settings, below General: its size, and hiding it automatically.
  - In the Tasks app, click Open Preview and start with “Dock: the way there”. Click Dock in the sidebar and drag the slider. The sample Dock under the window follows, as the real one will. It goes from 32 to 72 points and starts at 48, the size you have now.
  - To see a Dock with too many items, choose Full above the window. Its icons get smaller to fit, and one line on the page says so.
  - Is this right, or would you change something?
  - your turn: Reply in this task’s thread with “yes”, or with what to change.
- 2027-01-02T09:20Z agent: Your yes to the whole Settings design (T372) gives the Dock its place: Appearance, in the tab “Dock & Windows”, and no page of its own.
  - The slider, hiding it automatically and the line for a full Dock stay as in this preview.
  - So only these details are left to answer here: the size from 32 to 72 points, and the line when the Dock is full.

## Done when

- [ ] Settings exposes a Dock size control that live-updates the running Dock and persists across restart
- [ ] Covered by Settings unit/UI checks on both architectures

## Log

- 2027-01-02T01:43Z blocked: Waiting on continuous Dock size schema/support in T3183
- 2027-01-02T01:44Z Settings has no page for the Dock today and writes nothing in the desktop’s store. What it needs is with Kit for T3183: the size as a number with its range, one place to read and write it, and how the dock follows while the slider moves.
  - The page is drawn for the owner first, in the whole Settings window with the way to it: the size, and hiding the Dock, which is only in the Dock’s own menu now.
  - Many items in the Dock is Kit’s part (T3183).
- 2027-01-02T01:44Z Kit has settled it (T3183): 32 to 72 points in whole points, 48 at first. The Dock follows live while the slider moves. Kit gives Settings one import for the size and for hiding, and a value that says the Dock is smaller now because it is full. The page is being drawn on kit/t3184-dock-size.
- 2027-01-02T01:45Z started: Drawing the Dock page (size, hiding) on kit/t3184-dock-size for the owner to look at; design only.
- 2027-01-02T01:46Z Page, controller stand-in, sidebar row (canvas only) and five canvas entries written; German and Korean drafts; types check passes. Next: stills.
- 2027-01-02T01:47Z Design drawn at 886b5fb14f on kit/t3184-dock-size, not wired and not in the running app.
  - Sidebar row Dock after General; Size slider with no words at its ends; Hide the Dock Automatically; one line under the section when the Dock is full.
  - Stills of five entries in English, German and Korean, light and dark, looked at; types check and the Settings unit tests (166) pass. With the coordinator to look at.
- 2027-01-02T01:48Z The page is drawn (kit/t3184-dock-size) and the coordinator has looked at it: a Dock row after General, with Size and Hide the Dock Automatically. Before it goes to the owner: the sample Dock gets smaller when it is full, and the slider, the switch and the sidebar are tried with a real pointer on a hosted runner.
- 2027-01-02T01:56Z Head 85b035c802: with Full, the sample Dock holds twice the apps and draws them smaller; the line shows only when the drawn size is below the chosen one.
  - Walked with a real pointer and keys on a hosted Linux runner (gh-53232196815), in the focused canvas: 22 steps of 22, every picture looked at. Two earlier runs stopped on faults of the walk script.
  - The walk script is not kept on the branch. Types, Settings tests (166) and the component checks pass. With the coordinator.
- 2027-01-02T01:56Z preview: canvas kit/t3184-dock-size: Apps/Settings/Dock: the way there; Apps/Settings/Dock: full; Apps/Settings/Dock: the window at its smallest
- 2027-01-02T01:56Z Posted to the owner: kit/t3184-dock-size, 85b035c802. 22 steps by pointer and keys pass in the preview itself (gh-53232196815), and the coordinator has looked at the pictures. Nothing is wired: that waits for T3183.
- 2027-01-02T04:37Z Kit's part is ready to build on (T3183, kit/t3183-dock-size-number at c674b86578), and goes into desktop 98. Only the owner's answer about the page is missing now.
  - On a yes: dockSettings, setDockSize and setDockHiding from @rouge-kit/system/dock-settings, 32 to 72 in whole points, 48 at first, followed with useSystemValue. isFull gives the one line for a full Dock.
  - The writes answer set, noDock or unknown: the page needs a state for no Dock.
  - The range is the one that the owner sees in the preview. The preview's branch stays as it is.
- 2027-01-02T07:13Z assigned: apps-coordinator
- 2027-01-02T07:13Z blocked: Waiting for the owner's answer about the page, in the thread. Kit's part (T3183) is on main with desktop 98
- 2027-01-02T09:20Z The place is settled by the owner's yes on T372: Appearance, tab Dock & Windows. The page of its own below General is overtaken. The position (left, right) has nothing behind it and is left out.
