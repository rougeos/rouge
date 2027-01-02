## 2027-01-02: what the design of Settings adds to the library (T372)

> **Draft** for the coordinator.

For whoever builds Settings to the design ([D286](../../../decisions/D286-settings-areas-and-layout.md)):

| New in the library | What Settings' author does |
| --- | --- |
| `SegmentedControl` with `isCrossFading`: labels and pill cross-fade, the track springs to their width ([entry](2026-12-31-T372-tabs-cross-fade.md)) | Give an area's tabs `isCrossFading`, and keep the control in place from one page to the next |
| A `Sidebar` row's colored `tile` or `initials`, and `SidebarSection.isApart` ([entry](2026-12-31-T372-sidebar-pictures.md)) | A tile for each area, initials for the account, `isApart` between the groups |
| A chosen sidebar row comes wholly into view ([entry](2026-12-31-T372-chosen-row.md)) | Nothing |
| A `SectionRow`'s second line is 2 points under its title ([entry](2027-01-02-T372-row-second-line.md)) | Nothing |
| `backSwipe` and `onBackSwipe` on an element: **a prototype** (T973, [proposal](../proposals/back-swipe.md)), and its arrow is still in `kit/apps/prototypes/back-swipe/`, not in the library | Wait for the swipe to land in the library (T973); until then the header's buttons and the commands Back and Forward are the way |

Not in the library, built in the prototype: the pinned tabs with their progressive blur (`pinnedTabs.tsx`), the page that cross-fades (`settingsPage.tsx`), the status row, the picture choices, the bar chart and the storage bar. The app copies what it needs or asks for it with a task of area `kit`.
