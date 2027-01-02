## 2026-12-31: a sidebar row can have a colored tile or initials, and a section can stand apart (T372)

In `Sidebar`, `SidebarItem.tile` (a `SidebarHue`) draws the row's icon in white on a tile of that color,
and `SidebarItem.initials` draws a person's initials on a disc in the icon's place. A sidebar with such a
row gives every row's picture a wider column. `SidebarSection.isApart` puts a 12 pt gap over a section.
A sidebar that uses none of the three looks as before. Nothing to change in an app.
