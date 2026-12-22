# The app grid launcher: research and candidates

Status: **a proposal, nothing decided** (task T204, first two items; written 2026-12-18). This covers the launcher that shows every installed app as a grid of icons, in the manner of Launchpad and GNOME's app grid. The quick launcher with search (T143, D174) is the sister piece, and its form is open too (Q168). This document reviews how the main systems do it, sets out four candidates now in the canvas, recommends one, and proposes one question for the owner. Nothing is built into a real shell.

What binds this from decisions already made:

- **The layout (D80):** a global menu bar at the top and a dock at the bottom, macOS's way.
- **Behavior follows the classic macOS guidelines (D63)** where they speak. On launchers they say little: Launchpad is not covered by the old Human Interface Guidelines.
- **Frame-perfect, no entrance animation (D70 and the owner's 2026-12-15 rule):** the launcher appears complete in its first frame and is gone in the frame after.
- **Hover:** nothing changes on hover, as a general design principle rather than a strict rule (the owner, 2026-12-18: "No-hover is not a 100% rule. More of a general design principle"). Each use of hover here is named, with its reason (see "Hover" below).
- **The guarantees (D84 to D88, spec 15):**
  - The way back to the desktop always works, and the user is never stuck in a full-screen surface.
  - The desktop's own pieces take priority over any app.
  - So every candidate says how it is left, and none can be held open by an app.
- **Speed first (D174, D175, carried over from T143):**
  - The list on screen when a key is pressed is the list that key acts on.
  - Filtering here is synchronous: the grid that Return acts on is the grid drawn.

## 1. How the main systems do it

Sources were read on 2026-12-18; each item gives its source's date. Sizes marked "est." are our own estimates; no system publishes its icon sizes in points.

### macOS Launchpad (OS X 10.7 to macOS 15)

- **Shape:** full screen, over a blurred and dimmed desktop. It covers the menu bar and the Dock.
- **Opening:** the Dock's Launchpad icon, F4 on older keyboards, a pinch with the thumb and three fingers, or an optional hot corner.
- **Leaving:** Escape, a click on empty space, the reverse pinch, or opening an app.
- **Grid:** 7 columns by 5 rows, 35 a page, whatever the screen. The icons scale with the screen; est. 80 to 100 pt at 1440 by 900. Hidden settings once changed the counts; one guide reports they have done nothing since macOS 12, another disagrees.
- **Pages:** horizontal pages with dots at the bottom, turned by a swipe or the arrow keys.
- **Folders:** made by dragging one app onto another, as on iOS. The folder takes an automatic name, which can be renamed. Open, it shows a plate over the dimmed grid.
- **Search and typing:** a small field at the top. Typing anywhere starts a search with no click. The grid filters in place, gathering matches from every page; names match by the start of a word. The arrows move the selection and Return opens.
- **New apps:** they take the next free place at the end, often on a new last page, with no "new" mark.
- **Sources:** Cult of Mac on Mountain Lion's keyboard filter (2012); OSXDaily (2016) and Dr. Buho (2025) on the grid settings; TechWiser on the ways to open it.

**Right:** one gesture or key shows everything; typing works at once; the keyboard can do it all.

**Wrong:**
- Pages fill up in the order apps were installed, and the arrangement decays into a pile.
- Folders cost a drag that few people make.
- Nothing helps with a hundred apps except search.

### macOS 26: Launchpad replaced by the Apps view in Spotlight

- **What replaced it:** Launchpad is gone. The Dock's icon, now "Apps", opens Spotlight full screen in its Applications mode.
- **Opening:**
  - Command-Space then Command-1. Command-2, 3 and 4 switch to files, actions and the clipboard.
  - The Dock's icon.
  - An optional shortcut and an optional hot corner.
- **Grid:** by default it groups tiles by automatic categories under a "Suggested" section. It can show a list instead, grouped by category or by name.
- **Categories:** the App Store's, as in the iPhone's App Library: Utilities, Productivity and Finance, Social, Creativity, Information and Reading, Entertainment, Other.
- **Filtering:** a row of category tags filters the view and can be combined with typed text. Typing filters in place on the start of any word ("ca" finds "Image Capture").
- **Keys:** the arrows move, Return opens, Escape goes back to Spotlight.
- **No folders and no manual order:** pages, folders and the user's arrangement were all dropped.
- **Sources:** MacMost (2025-09-18); MacRumors (2025-06-09); heise (2025-07-09); Cult of Mac.

**Reception:**
- Loud. Apple's forums and a long MacRumors thread ask for Launchpad back. The complaints are lost folders, lost arrangement, the categories, and a first version with no visible field.
- Some reviewers called the changes sensible.
- Power users mostly launch by typing anyway.

**What we take:**
- The arrangement people built is what they miss most, more than the grid itself.
- Automatic categories are only as good as the metadata behind them.

### GNOME's app grid in the overview (GNOME 40 and later)

- **Opening:**
  - Super, the top-start hot corner, or Activities opens the overview, which shows the windows.
  - The dash's last button ("Show Apps", nine dots) or Super+A opens the grid in the overview.
  - A three-finger swipe up does the same, in two steps.
- **Leaving:** Escape goes back one step, then out. Super toggles it, and opening an app closes it.
- **Search:**
  - The search field sits at the top of the overview, and typing anywhere in the overview starts a search.
  - The grid (or the windows) is *replaced* by results: apps as the first row, then rows from other providers (files, settings, calculator and so on).
- **Grid:**
  - Pages of fixed size, chosen from 8 by 3, 6 by 4, 4 by 6 and 3 by 8 by the screen's aspect ratio, with icons scaled to fit. A 16:10 screen gets 6 by 4; 1920 by 1080 was seen as 8 by 3.
  - Icon sizes in the code are 96, 64 and 48 px; the designers' guidance is never under 64 in the grid.
- **Pages:** horizontal since GNOME 40, with dots at the bottom; vertical before that.
- **Order and folders:**
  - Alphabetical until the user moves something. After that, new apps go at the end.
  - Folders are made by drag (since 3.38); distributions ship "Utilities" and "System" folders.
  - There is no built-in "sort A to Z" again; an extension for it is popular.
- **Sources:** GNOME Help; OMG! Ubuntu (2021-03, 2020-11); the gnome-shell commits on the grid's shapes (2020-06) and icon sizes (2022-05); GNOME Discourse (2023); DebugPoint (2020-11).

**Right:**
- Search and the grid are one surface with one key, so there is no choice to make between "launcher" and "app grid".
- Escape walks back one step at a time.
- The top bar stays, so the desktop is visibly still there.

**Wrong:**
- Horizontal pages read badly with a vertical mouse wheel; this is a recurring complaint, and an extension makes it vertical.
- 8 by 3 is wide and shallow on a 16:9 screen, and the shape changes when monitors change.
- The arrangement once moved is hard to restore.

### iPadOS home screen and App Library (iOS 14 and iPadOS 15 onward)

- **Home screen:** pages of a grid, est. 6 by 5 on an iPad in landscape, with folders made by drag.
- **App Library:**
  - It sits after the last page, and in the iPad's Dock.
  - It sorts every app into automatic categories, each a folder-like tile of three large icons and a cluster of four small ones.
  - "Suggestions" and "Recently Added" come first. The user cannot move apps between categories.
- **Search:** a field at the top. Tapping it, or pulling down, shows every app in one alphabetical list with an A to Z index at the edge; typing filters that list.
- **New apps:** Settings decides whether they go to the home screen or the Library only.
- **Sources:** Apple's iPad User Guide (iPadOS 15); TidBITS (2020-09-09).

**Right:**
- The long tail lives somewhere automatic, away from the arranged pages.
- The alphabetical list is one gesture away.

**Wrong:** the categories cannot be edited, and some apps land in surprising ones.

### Windows 11's Start menu

- **2021 to 2025 design:**
  - A floating panel centered over the taskbar, about 640 by 720 px at 100%.
  - Opened by the Windows key, Control-Escape or the Start button. Left (est.) by Escape, a click outside, the key again, or opening an app.
  - A search box at the top; typing (also straight after the key) turns the panel into search results.
  - Under the box: "Pinned", 18 apps a page in 6 columns, vertical pages with arrows at the side, folders since 22H2. Then "Recommended" (recent installs and files).
  - An "All apps" button leads to an alphabetical list with letter headings, whose letters open an A to Z jump grid.
- **The 2025 redesign:**
  - One vertically scrolling surface: Pinned (which expands), Recommended (which can be hidden), then "All".
  - "All" has three views, and the menu remembers the last one used:
    - Category, the default: a category needs three apps, and the rest go to "Other".
    - Grid, alphabetical.
    - List, alphabetical with letter headings.
  - It adapts: 8 pinned columns on a large screen, 6 on a small one.
- **Reception:** reviewers called it "so big it's basically a Start screen again", and size presets followed. Category view puts most third-party apps in "Other".
- **Sources:** Thurrott's field guide (24H2); Pureinfotech; Windows Central (2025-11-01); The Register (2025-06-10); PCWorld; Windows Latest (2026-01-14).

**Right:**
- A panel leaves the windows visible and is left with a click anywhere else.
- Pinned on top with everything below is a fair split between "mine" and "all".

**Wrong:**
- Every redesign grows the panel toward full screen and draws the Windows 8 comparison.
- Automatic categories with a fixed list misfile the long tail.

### Windows 8's Start screen: the cautionary tale

- **What it was:** a full-screen grid of live tiles that replaced the menu in 2012.
- **Nielsen's study:** 12 experienced users found it "weak on tablets, terrible for PCs" (Nielsen Norman Group, 2012-11-19). The findings:
  - Two environments to keep in mind.
  - Flat tiles that did not read as pressable.
  - Live tiles that made the screen "an incessantly blinking, unruly environment".
  - Low density.
  - Hidden commands nobody found.
- Windows 8.1 and 10 went back to a menu.

**What we take:**
- A full-screen surface must not feel like a second environment: it should be visibly the desktop's, and be left by any obvious means.
- Tiles do not animate.

### ChromeOS's launcher (the 2022 redesign)

- **Shape:**
  - On a laptop, a panel at the bottom start, above the shelf, not full screen.
  - In tablet mode, a full-screen home grid.
- **Opening and leaving:** opened by the Launcher key or the shelf's circle button. Left (est.) by the key again, Escape or a click outside.
- **Search:** the field on top has the focus when the panel opens, so typing searches. Results replace the content and cover apps, files, settings and the web.
- **Content:** "Continue where you left off" (recent files), a row of recent apps, then the whole app grid, scrolling vertically (est. 5 columns).
- **Order:** the user's own arrangement; new apps go at the end. A right-click sorts by name or by color. Folders are made by drag.
- **Sources:** 9to5Google (2022-03-30); Google's Chromebook help; Chrome Unboxed (2021 to 2022).

**Right:** reviewers found the smaller panel quicker and "mature" next to the full-screen launcher it replaced; the keyboard and search come first.

**Wrong:** sorting by color is a novelty.

### KDE Plasma

- **Kickoff (the default):**
  - A panel from the start button or the Meta key; the field has the focus, so typing searches.
  - It searches names and descriptions, so "browser" lists every browser.
  - Categories run down a sidebar. Favorites show as a grid or a list; All Applications is an A to Z list.
- **Application Dashboard:**
  - Full screen since Plasma 5.4, with favorites and power buttons at the start, the grid of the chosen group in the middle, and a column of groups (All, Recent, the categories) at the end.
  - Typing searches with no click, and the keyboard moves through it in two dimensions. A click on empty space closes it.
  - It was reported broken in Plasma 6, and a full-screen Kickoff was proposed to replace it.
- **Sources:** KDE UserBase, Kickoff (2023-01) and Application Dashboard; KDE's issue tracker.

**What we take:** a categorized list beside a sidebar is the dense, scrollable answer for many apps. Typing must work the moment the launcher opens.

### Android's app drawer (the Pixel launcher)

- **Opening:** a swipe up from the home screen.
- **Layout:**
  - One vertical, alphabetical list of icons, 5 columns, with no pages and no folders.
  - A search bar on top, then one row of suggested apps.
  - Typing filters into results: apps first, then the web and other sources.
- **What it lacks:** an A to Z fast scroller, which critics count as a gap.
- **Sources:** 9to5Google (2021-02-18); Android Authority (2025, 2026).

**What we take:** one alphabetical, scrolling list is the most predictable arrangement and needs no upkeep.

### Others

- **elementary OS's Applications Menu:** a popover from the top start. It switches between a grid and a categorized view, and typing searches apps, settings and actions at once. It has no user folders (elementary's blog, 2021-11; its docs).
- **Deepin:** full-screen and windowed modes; free, category and alphabetical sorts (deepin 25).
- **macOS's Applications stack in the Dock:** a grid, fan or list of the Applications folder, now suggested as Launchpad's stand-in.

### Patterns across them

| | Full screen or panel | Pages or scroll | Arranged by | Typing |
| --- | --- | --- | --- | --- |
| Launchpad | Full | Pages (7×5) | User, folders | Filters in place |
| macOS 26 Apps | Full (Spotlight) | Scroll | Categories, fixed | Filters in place |
| GNOME | Full (overview) | Pages (6×4, 8×3) | Alphabetical, then the user's; folders | Replaced by results |
| iPad App Library | Full | Scroll | Categories, fixed | Alphabetical list |
| Windows 11 (2021) | Panel | Pages (pinned 6×3) and a list | Pinned by the user, list A to Z | Replaced by results |
| Windows 11 (2025) | Large panel | Scroll | Pinned; categories, grid or list | Replaced by results |
| ChromeOS | Panel (laptop) | Scroll | User's order, folders, sort | Replaced by results |
| KDE Kickoff | Panel | Scroll | Categories, favorites | Replaced by results |
| Android | Full (drawer) | Scroll | Alphabetical | Replaced by results |

- **Typing is everywhere, with no click, and it is how power users launch.** Some systems filter the grid in place (Launchpad, macOS 26, Android); others replace it with results (GNOME, Windows, ChromeOS, KDE).
- **Arrangement:**
  - Manual order and folders: Launchpad, GNOME, the iPad's home screen, ChromeOS, Windows' pins.
  - Automatic categories: iOS's App Library, macOS 26, Windows' 2025 view. These draw "wrong category" and "everything is Other" complaints.
  - Taking away manual arrangement (macOS 26) drew the loudest reaction of any system here.
- **Recent and new:** a "recently added" or "suggested" area is common.
- **Full screen or panel:** desktops with a laptop focus moved to panels (Windows, ChromeOS, KDE, elementary). Full screen stays where the launcher is part of an overview (GNOME) or a tablet's home.
- **Pages or scroll:** the field is moving to one scrolling surface. Paging with a vertical wheel is GNOME's most repeated complaint.

## 2. The candidates in the canvas

All four are under Prototypes / Desktop, over the desktop prototype at 1440 by 900 (the menu bar 28 pt, the dock's top 76 pt above the bottom, its dots included). The code is in `kit/apps/prototypes/app-grid/`.

**The entries:**
- "Desktop: app grid launcher (compare)" is live. It has switches for the design, the set of apps, open or closed, and the pointer highlight. The dock's Apps button, the keys and the pointer all work, and the app "opened" is named under the screen.
- Twenty-one entries, "Desktop: app grid launcher, …", lay out the cases one screen each, in light and dark (the canvas's pictures take both):
  - each candidate with each set;
  - a group open, in A and B;
  - a filtered grid, in all four;
  - no match, in C;
  - a very long name, in A;
  - A on a screen with 16 pt rounded corners.

**The apps** (`apps.ts`) are made-up names, each drawn as a glyph of our icon set, white, on a tile of one of ten colors, because we have no app icons yet. There are three sets:
- **A new machine (12):** our starting apps (spec 17), with Settings, Terminal and Software.
- **Everyday (42):** thirty more, among them one very long name, "Pemberton Household Accounts and Budget Planner".
- **Loaded (148):** fifty-one more invented names and fifty-five prefix-and-kind names ("Cobalt Mixer").

**Icons:** no glyph was missing for the apps. Our set has no musical note (`music` is not an export), so Music uses `fileMusic`. The Apps button uses `layoutGrid`.

**The order in the grid, in every grid candidate:**
- The system's apps first, in their own order, then the rest alphabetically, then one group.
- The group, "Utilities", is made by the system from nine utilities once there are six or more, as GNOME's distributions ship one; a new machine has none.
- A new app takes its alphabetical place. There is no user arrangement in this round (see section 4).

### A: full screen, after Launchpad

**Look:**
- The whole screen, menu bar and dock included, under the material (`bg-material` over `backdrop-material`; it was `frosted-1` and a 40 pt blur until T061). It follows the appearance, so it is light over a light desktop and dark over a dark one, where Launchpad was always dark.
- A 240 pt search field, large size (28 pt), 48 pt from the top.
- 7 by 5 cells a page. A cell is 136 by 124 with an 80 pt icon and a 13 pt name on one line, cut with an ellipsis; cells are 16 pt apart across and 12 down.
- Page dots under the grid.
- The grid is 1048 by 668; with the field and the dots, everything sits within 816 pt of the top.

**Typing:** filters the grid in place, gathering every page, with the first match selected.

**Leaving:**
- Escape, which first closes an open group, then clears the text, then leaves.
- A press on any empty space, between cells included.
- The dock's button or its key again; the backdrop lies over the button, so the same press leaves.
- Opening an app.

### B: a panel over the dock, after Windows 11's Start and ChromeOS's launcher

**Look:**
- A 544 by 476 plate of the material (`bg-material` over `backdrop-material`, a line-1 hairline, the floating shadow, radius 18, the dock's), 8 pt above the dock and centered on the screen as the dock is.
- The rest of the screen is untouched.
- A field across its top at the regular size.
- 5 by 4 cells a page, each 96 by 88 with a 48 pt icon (the dock's tile), 8 pt apart.
- Page dots.

**Typing:** filters in place.

**Leaving:** as A, except that a press anywhere outside the plate leaves, and a press on the plate between its parts does nothing.

### C: an overview where the field and the grid are one surface, after GNOME

**Look:**
- The screen under the menu bar, which stays: the desktop's bar is not covered. The overview lies under A's material (the material, as A; GNOME's is always dark, ours follows the appearance, since dark names on the scrim could not be read in the light appearance), over the dock too; a real shell would keep the dock above it, as GNOME keeps its dash.
- A 320 pt field, large size, with the placeholder "Type to Search", over the grid as one column.
- 6 by 4 cells a page, GNOME's choice for a 16:10 screen, at A's cell size and 40 pt apart across.

**Typing:** replaces the grid with the results, headed "Apps", in the same place and the same cells. With no match, a line says so and says that files, arithmetic and units are the quick launcher's (T143). The field here is a stand-in for T143's: it filters the made-up apps by name with a plain function (`filterApps`) and ranks nothing. What C needs from T143 to become one surface with it is in section 5.

**Leaving:** as A; a press on the empty space leaves.

### D: a list with automatic categories, after KDE's Kickoff and macOS 26's list

**Look:**
- A 720 by 560 plate of the same material over the dock.
- The field across its top, at the large size, with the keyboard in it from the start.
- Under it, the automatic categories in the library's `Sidebar` (All, then eight categories with their counts) beside every app in the library's `List`. The list's rows are 28 pt, with the app's glyph, its name and its category.

**Typing:** filters within the chosen category.

**Keys and leaving:**
- Return opens the list's selection, which is the first match until the arrows move it.
- Escape clears the text, then leaves.
- Tab goes to the sidebar and the list; in the list, Up and Down move, Return opens and Escape leaves.
- A press outside the plate leaves.

### What every candidate does with the keyboard

- **Opening gives the keyboard a place at once:** in A, B and C, the grid has the focus and the first app is selected (a fill-3 rounded behind the cell); in D, the field has it.
- **Moving:**
  - Left and Right walk the reading order, row after row, and on from a page's last cell to the next page.
  - Up and Down move within the column and stop at the first and last rows. Down onto a short last row lands on its last cell.
  - Page Up and Page Down turn pages; Home and End go to the first and last cells.
  - The rules are one plain function (`gridNavigation.ts`) with a unit test.
- **Return** opens the selected app, or the selected group. In a group, the arrows move among its apps.
- **Typing filters;** Backspace takes a letter back.
- **Focus rings and the selection:** the grid draws no focus ring, because the selection shows where the keyboard is, as the owner ruled for lists that show it. The cells are not Tab stops.
- **The pointer:** a press on an app opens it. The pointer never moves the selection, so a resting pointer cannot steal it from the keyboard.
- **The search field:** a press on it puts the caret there for editing. Return then opens the selection and Escape clears, then leaves. The arrows stay in the field: the library's text field has no way yet to hand Up and Down to the grid (section 6).

### Groups

- **The design:** a group's tile is the fill-3 tile with up to nine of its apps' icons, small, in a 3 by 3 grid. Its accessible name is "Utilities, folder, 9 apps".
- **Opening:** Return or a press opens it on a plate of the popup material, centered over the grid. The plate has the group's name in 18 pt semibold and its apps in 4 columns (3 in B). The grid behind is dimmed by the scrim.
- **Closing:** Escape or a press on the dimmed grid closes it, and the selection goes back to the group's tile.
- **While typing:** a group's apps are found by the filter, and the group itself is not shown.

**Are user-made folders worth having?** Not in the first version, and probably later, in a limited form. Here are the costs, then the case for them.

What they cost:
- Drag to reorder across pages, drag onto an app to make a folder, naming, emptying, and where a new app goes once the order is the user's.
- The layout has to be kept per user and per screen shape. GNOME's grid changes shape with the monitor, and restoring an arrangement is a known pain there.
- Every one of these steps needs to be built and tested frame-perfect.

The case for them:
- macOS 26 removed them and drew the loudest complaint of any system reviewed. People who arranged their pages miss them.

What we would do: start from an order that needs no upkeep (the system's apps, then alphabetical, a system-made Utilities group) and search, which is how most launching is done. Keep the data model ready for a user order, and add drag-to-arrange and folders if the owner or users miss them. Pinning, as Windows has, is cheaper and may be enough.

### Pages or scroll, and 150 apps

- **A, B and C page.** Only the page in view is built: at most 35 tiles in A, 20 in B and 24 in C, whatever the number of apps. So 148 apps need no virtualized list, and a page turn builds the next page in the frame that shows it.
- **Why pages rather than one scrolling grid:**
  - Our lists are one-dimensional. A grid of rows in the library's template list would need each cell's color and glyph bound by field, which a template can do but which no list in the library offers yet.
  - Pages keep every tile in the same place, which predictability asks for.
  - Pages carry GNOME's complaint about a vertical wheel: a real shell turns a page per wheel notch (not built here).
- **D scrolls** a template list, so a thousand apps cost the rows in view.
- **If the owner prefers one scrolling grid** (ChromeOS, Android, macOS 26), it is a library piece to build: a two-dimensional template list.

### Hover

- **Default: no change under the pointer.** The tiles are large, unambiguous targets with their own shape, and a hover fill beside the keyboard's selection would show two highlighted tiles.
- **One knob, "Pointer", off by default:** it shows a tile under the pointer with a fill-1, never on the selected tile, so that the owner can judge. If kept, it is the one use of hover in the launcher. Its reason is that on a large full-screen grid the pointer's tile is easy to lose.
- The pointer never moves the selection either way.

### No motion

All four appear and go without motion. A short fade or zoom (Launchpad's zoom, GNOME's slide from the overview) was not added: nothing here explains a change the user caused. It can be shown as a knob if the owner wants to see one.

## 3. Judgment

1. **C, the overview with search as one surface.**
   - One key and one place for every app and for search, so the choice between "the launcher" and "the app grid" disappears.
   - The menu bar stays, so the desktop is visibly there and its pieces keep priority.
   - Escape steps back predictably.
   - It is the GNOME kind the owner named for the quick launcher, so the two tasks converge.
   - It costs a full-screen surface for a quick launch, but typing straight away makes a quick launch as short as in a panel.
2. **A, full screen.** Launchpad as it was, which Mac users know and macOS 26's users asked back for. It covers the menu bar, so it is a second environment in the Windows 8 sense, softened by being left with any press. Best if the quick launcher takes the Spotlight form and the grid is a separate thing.
3. **B, the panel.** The least disruptive and closest to how Windows and ChromeOS settled. It is small for 150 apps: seven pages of 20, so it leans on typing. Good as a second way in from the dock.
4. **D, the list.** The densest and the best with very many apps. It is a list, not a grid; worth keeping as a view inside the winner (Windows' Grid and List switch) rather than as the launcher itself.

## 4. Recommendation

**C, the overview, with the quick launcher's search as its field**, if the owner chooses the GNOME kind for the quick launcher (Q168).

If the owner chooses Spotlight for the quick launcher, then **A**, with the same keys and order, and typing in it handing over to the Spotlight panel's results.

In either case:
- Pages of a fixed shape: 6 by 4 on 16:10, and GNOME's rule for other shapes.
- The system's apps first, then alphabetical, with a Utilities group made by the system.
- No user folders in the first version.
- No hover change on tiles.
- No motion.
- Every way out (Escape, a press outside, the same key, opening an app).
- The dock's Apps button and one key to open it.

The list (D) is kept as an alternate view if the owner wants one.

## 5. What C needs from the quick launcher (written early in T204's log)

So that C's field and T143's results can become one surface later:

1. **Results are synchronous for the text they are given.** The results list takes its query as a prop and returns rows for that text. Each row carries the number of the answer it came from (D175: the list on screen when a key is pressed is the list the key acts on).
2. **App rows are the grid's records:** an id, a name, an icon and a tint. One Return then opens the same app whether it is shown as a tile or a row.
3. **Two layouts of the same answer:** "apps only, as tiles" (the grid) and "every kind, as rows" (the results). Typing in C then swaps the grid for the results in place, without moving the field.
4. **The keyboard's place is passed in and out** (the selected id). Up from the first row can then return to the field, and Escape clears the text before it closes.

T143's log, read before this was finished (2026-12-18): its candidates build a results list of their own on the library's template list, "so T204's overview can host it", with a state hook that keeps the late-answer rule. That is the piece C would host in place of its filtered grid. Two things remain to agree with the launcher's agent: whether its app rows can be laid out as tiles (item 3), and how the keyboard's place is shared (item 4).

## 6. Library gaps found

- **A grid that moves a selection in two directions** is not in the library. It is built in the prototype's folder (`appGrid.tsx`, `appTile.tsx`, `gridNavigation.ts`) to the component rules.
- **`SearchField` passes no Escape on:** it always clears and keeps the key, so a launcher whose field is empty could not be left with Escape from the field. The candidates use `TextInput` with the search glyph, the clear button and an `onCancel`, which is exactly what `SearchField` draws. Proposed: an `onCancel` on `SearchField` (and an `onKeyDown` or `keys` pass-through for Up and Down, so the grid can take them from the field).
- **`List` has no open action** (Return or a double press). D catches Return around it.
- **Paging by the wheel** and swipes are not built in the prototype.

## 7. For the OS coordinator: what it needs from the base system

- **The installed apps, from each Flatpak's exported desktop entries:** name, icon, categories and keywords. Also a notification when one is installed or removed, so a new app appears at once in its place.
- **Their categories,** from the desktop entry's `Categories` key, mapped to our eight. Apps with none go to "Other". This is the automatic-category quality problem every system has.
- **A key** for the shell to open it (the Super key, or another, the owner's to choose). Opening must keep working while an app is busy or full screen (the guarantees).
- **Where the arrangement lives, if user arrangement is ever added:** per user, under `~/config`.

## 8. Not checked

- No system's icon sizes in points were measured. Launchpad's, Windows' and ChromeOS's sizes above are estimates; GNOME's grid shapes and icon sizes come from its code.
- Whether macOS 26 marks new apps, and Super pressed twice in GNOME, were not confirmed in a source.
- The candidates' pictures were read in the workflow's snapshots at the canvas's scale, light and dark. Nothing was tried on a real screen or with a real pointer wheel.
- The canvas cannot send a system key, so opening by key is not shown.

## 9. The combined launcher (T219)

After seeing the four candidates above and the quick launcher's three (`launcher.md`), the owner asked for one more, on 2026-12-18: "Let's maybe try a combined app launcher + quick launcher. A little bit like the windows start menu. Essentially, Option B of the app grid launcher, always centered above the dock (or in the middle of the screen of opened from a keyboard shortcut, or if the dock in auto-hiding). But with the big search of the quick launcher instead of a small textbox. When opened, the search is selected so the user can just start typing."

It is in the canvas under Prototypes / Desktop: "Desktop: combined launcher (compare)", live, and eleven cases titled "Desktop: combined launcher, …". The candidates above and the quick launcher's are unchanged.

**What it is made of.** Nothing is written twice. The field (`LauncherField`, the quick launcher's A: 56 pt, 22 pt text), the search with its rules and its late answers (`useLauncher`), and the results list (`LauncherResults`, A's 32 pt rows with section titles) are the quick launcher's. The grid, its pages, the page dots and the Utilities group are B's (`AppGrid`, `PageDots`, `FolderPanel`). The new code is `app-grid/combinedLauncher.tsx`, which hosts them, `combinedApps.ts`, which gives the search the grid's own apps so that typing finds the apps the grid shows, and `combinedScreen.tsx` with the canvas file. To reuse them, five parts gained an optional prop whose default keeps what they did, so no picture the owner has seen changes: the apps that `appSection` and `useLauncher` search (default the launcher's catalog), the keys `LauncherField` takes before its editing (default the launcher's), a fixed height for `LauncherResults` (default its design's), and `hasDock` on the desktop (default true).

**Size: 560 by 488 pt,** the same with the grid and with the results, so the panel never changes size while typing (`launcher.md`: a panel that jumps under the eye is what people complain about). From the top: the field, 56 pt; a hairline; a body of 432 pt that holds either the grid (5 by 4 cells of 96 by 88 with 48 pt icons, 8 pt apart, 512 by 376; 16 pt above it, the page dots 12 pt under it, 12 pt below) or the results list at the full 432 pt, which scrolls past 13 rows. B's 544 by 476 grew by 16 pt across (24 pt margins either side of the grid, so the results' rows are not cramped) and 12 pt down (the large field is 56 pt, B's was 28). The popup material, an 18 pt radius, the floating panel's shadow, as B.

**Place.** Opened from the dock's Apps button: centered on the screen's width, its bottom 8 pt above the dock's top (as B). Opened by a key, or with a dock that hides itself: in the middle of the screen (top 206 pt on a 900 pt screen). The live entry has a switch for each: the dock's button, a key, a key with the dock hidden; the desktop prototype has no hiding dock, so the last is drawn without the dock. A press on the dock's button sets the switch back to the dock.

**The keyboard.** The field has the focus from the panel's first frame, with its caret, and keeps it: the grid's and the results' selections are drawn, never focused, so typing works whatever was last selected.

- *Nothing typed, on open:* nothing is selected (the coordinator's lean, which I share): the caret says where the keyboard is, and Return on an empty field opens nothing, so a Return that was meant for something else (a stray press, a key held down from the app before) cannot start an app. The other way, the first app selected as in B, saves one key for the person who opens the grid to pick the first app and costs a launch for a stray Return; it is behind the entry's **Selection** switch, as the one real toss-up.
- *Into the grid and back:* Down, Left, Right or Home select the page's first app (End the last); then the arrows move over rows and columns as in B, and Up from the top row gives the selection back to the field (nothing selected), as Windows' Start does. Page Up and Page Down turn pages, with or without a selection (a selection keeps its slot). Return opens the selected app or the group; inside a group the arrows and Return act on its apps.
- *Typed:* the first character replaces the grid with the results, their first row selected, by the quick launcher's rules: the list on screen when a key is pressed is the list the key acts on (an answer that comes late joins under the rows shown and never moves the selection), and one character finds apps only. Up and Down move in the results, Tab and Shift-Tab jump between sections; Left, Right, Home and End are the caret's, as in any field with text. Page Up and Page Down do nothing yet (the results are at most 40 rows, and scroll with the selection).
- *Escape:* closes an open group; with text, clears it, back to the grid with nothing selected; then closes the launcher.
- *The pointer:* a press on a tile or a row opens it; a press on a page dot turns the page; a press outside the panel closes it. Nothing changes under the pointer.

**What it settles, if the owner takes it.** It answers Q168's choice between a Spotlight kind and a GNOME kind with a third, the Start menu kind: one panel and one key for apps and files, the grid for browsing and the field for finding, which is what Windows 11 and ChromeOS ship. It makes candidates A to D and the quick launcher's A to C alternatives that are no longer needed, and it puts the launcher in one place in the shell (the dock's Apps button and one key) rather than two.

**What it leaves open.**
1. What is selected on open (the Selection switch).
2. Whether the empty field's body should lead with something other than the whole grid: Windows' Start leads with pinned apps and recommended files, ChromeOS with recent apps above the grid. Here it is the grid alone, as B.
3. Which key opens it, and whether the same key closes it.
4. The results' size inside a smaller panel: at 560 pt a file's folder is often cut at the row's end; the quick launcher's own panels were 640 and 680 pt.
5. Where it goes on a screen narrower or shorter than 1440 by 900, and on a second screen: the panel's place is fixed for the prototype's screen.
6. User folders and arrangement, and pages against scroll, as in sections 2 to 4.

**Checked.** `combined_checks` in the prototypes' behaviour tests (19 checks): the field has the focus on open and on reopen; nothing is selected and Return opens nothing; Down enters the grid and the arrows match the picture, Up from the top row returns to the field; Return opens the selected app; one character finds apps only; typing shows the results in place of the grid, apps then files, the first selected; Left is the caret's; Down and Return act on the results; Escape clears, back to the grid, then closes; Page Down turns the page and End reaches the group, which Return opens and Escape closes first; a press opens an app and a press outside leaves; the roles and names (a dialog "Launcher", a text field "Search", a grid "Apps", a list "Results"). A unit test checks that the search reads the grid's apps with the launcher's ranking and that the launcher's own catalog is still its default.

**Not checked.** Anything on a real screen, and opening by a key (the canvas cannot send one). The tint of an app's tile in the results comes from eight hues rather than the grid's ten (purple shows as violet, indigo as blue, yellow as orange), visible only side by side.
