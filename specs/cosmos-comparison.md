# Cosmos · Which parts of Arc and Chrome should we keep?

**Design study · 27 December 2026 · [Cosmos](17-first-party-apps.md#cosmos) · T2058, T2059, T2064, T2189 and T2230**

[Cosmos has two layouts](../decisions/D581-two-layouts-for-cosmos.md): tabs on top with an address bar, or tabs on the left with a command palette. A swipe over the sidebar switches profiles. Easels are out. [Pinned tabs and bookmarks](../decisions/D582-pinned-tabs-and-bookmarks-in-cosmos.md) are decided too: this study, which was written before, calls both Favorites. The other choices below remain open in Q543.

## Start with one Favorite

Save the front page of a journal. Follow a link to an article, switch to another tab and click the journal again. Where should you land?

| Possible design | Click the journal | Close the article, then click the journal | Where to find it |
| --- | --- | --- | --- |
| **Shortcut to a live tab** | Resume the article with its Back history. A separate action returns to the front page. | The shortcut opens the saved front page. | The Favorite and its open tab each have a place in the window. |
| **One persistent item** | Resume the article. The same item can reset to its home. | Close releases the page. The item stays put and can reopen the front page. Removing it is explicit. | A single icon or named pin takes the place of the tab row. |
| **Ordinary bookmark** | Open the front page in a new tab on every click. The article has its own tab. | The bookmark still opens the front page. | A collection of saved links, independent of the tab strip. |

In **T2189 → Open Preview**, try the three entries in the order above. Each starts with *Reading the fog* selected and *A winter crossing* open in the background. Choose **Journal** under **Favorites** in the sidebar. Look at the highlighted row and the story title. Close the article with **×**, then choose **Journal** again. The saved front page is *The outer islands*.

**What to weigh in T2064.** One persistent item keeps the article title under Journal and gives the sidebar a single place to resume reading. Switch to **Top** to see the cost. Those items use space even when the page is closed. The shortcut keeps Close on a familiar tab, at the cost of two places to find the same page. Ordinary bookmarks could coexist with either design. The choice is open.

## Compare layouts and profiles

In **T2058 → Open Preview**, choose **Left Tabs and Command Palette**. From *The outer islands*, choose **Next story**, then **Reading the fog** in the sidebar. Choose **Journal** to resume *A winter crossing*. Click the site name to see both addresses. **Return to Favorite Home** visits the front page. Back returns to the article.

Try closing the article instead. The next click on **Journal** opens the front page. In the top layout the same shortcut is in **Favorites**. Switch layouts inside the example to keep its history. Selecting a different canvas entry starts a fresh example. Personal and Studio have their own sample tabs and Favorites.

With tabs on the left, swipe horizontally over the sidebar or use the arrows at its foot to switch profiles. Try the same switch from the profile menu with tabs on top.

In a separate [restart trial](17-first-party-apps.md#cosmos), both profiles were reading *A winter crossing*. Back in Personal led to *The outer islands*. Back in Studio led to *Letters from sea*. For either linked Favorite design, choosing Journal after a restart should keep that distinction.

These examples use local pages and sample state. They show how it feels to switch sets of tabs. They cannot demonstrate separate cookies or logins.

## What the evidence covers

**Arc for Mac and Windows stopped working on 22 December 2026.** This is a reconstruction from [Arc’s shutdown schedule](https://resources.arc.net/hc/en-us/articles/44412972248471-Arc-Sunset-Key-Dates-and-What-to-Expect), [migration FAQ](https://resources.arc.net/hc/en-us/articles/44413577819159-Arc-Sunset-Frequently-Asked-Questions), official tour descriptions and chapters, and indexed excerpts from the original guides and release notes. Some old links now redirect or fail. Dates and shortcuts describe the named releases. The study covers documented workflows. It could not verify live behavior or parity across versions. Independent reports are marked.

## How Arc linked Favorites, pins and temporary tabs

An Arc tab could be both the place to resume work and a saved way back to the beginning. Three levels shared one sidebar. [Official tour](https://www.youtube.com/watch?v=sKUdS1LUzhs) · [Independent walkthrough of the sidebar](https://allthings.how/how-to-use-the-arc-browser/) · [Profiles tour, 3:06–4:08](https://www.youtube.com/watch?v=A5BzkowY_B8&t=186s)

| What you saw | Where it belonged | How you put it there | What lasted |
| --- | --- | --- | --- |
| Favorite, an icon under the address bar | Every Space using that profile | Drag to the top or run *Favorite this Tab* | A saved destination that could double as the active page. Switching between Spaces in one profile kept it handy. |
| Pinned tab, a named row above the divider, optionally in a folder | That Space | Drag up, press ⌘D on Mac or use *Pin to* with a Space name | A saved address plus the page you were visiting. Clearing temporary tabs spared it. |
| Today tab, below the divider | That Space | Follow an ordinary new-tab link or use ⌘T | A working list. Clear it together, let it age into Archive or pin an item to keep it. An [independent Windows walkthrough](https://www.windowscentral.com/software-apps/windows-11/how-to-get-started-with-arc-browser-on-windows-11) describes a 12-hour default for inactive tabs. [Windows](https://resources.arc.net/hc/en-us/articles/22513842649623-Arc-for-Windows-2023-2026-Release-Notes) offered 12 hours to 30 days. |

**What happens when you leave the site?** Apply [Arc’s Favorite and Peek behavior](https://allthings.how/how-do-favorites-work-in-arc-browser/) to the Journal example. Follow a link to an article on the same site and the Favorite shows the article. Follow a link to another site and it can open in Peek over the article. Dismiss it to keep reading Journal. We can keep the saved address and the live article independently of whether we keep Peek.

### Three concrete journeys

1. **Keep a project home and follow a detour.** Pin a project index. Navigate inside the tab to an issue. The pin still remembers the index. Click its icon to return. On Mac 1.31, ⌘-click the icon to return **and leave the issue open in a new tab**. Edit the saved URL separately if the project moves. Windows also documented double-clicking a Favorite to reset it. [Pin tour, 2:50](https://www.youtube.com/watch?v=7nPoxsYUvTY&t=170s) · [Mac 1.31](https://resources.arc.net/hc/en-us/articles/20498293324823-Arc-for-macOS-2024-2026-Release-Notes) · [Windows](https://resources.arc.net/hc/en-us/articles/22513842649623-Arc-for-Windows-2023-2026-Release-Notes)

   Closing and removing are separate choices. An [independent Mac account from 2025](https://tidbits.com/2025/07/11/do-you-use-it-revisiting-websites-with-windows-bookmarks-tabs-and-pinned-tabs/) says ⌘W closed a pin’s open page but left its sidebar entry. Removing that entry took a different action. This does not establish that a closed page preserved unsaved input.
2. **Two projects, one work login.** Assign Research and Shipping to Work. Mail is a Favorite in both, the project index is pinned only in Shipping, and a temporary search in Research stays there. Switch to a Home Space assigned to Personal and the mail login, Favorites, history and extensions can change together. Giving Home its own color alone would leave the shared login intact. [Space setup](https://www.youtube.com/watch?v=kVZZv1ygNP8) · [Profiles across Spaces](https://resources.arc.net/hc/en-us/articles/20498417809815-Arc-for-macOS-2022-Release-Notes) · [Extensions by profile](https://www.youtube.com/watch?v=A5BzkowY_B8&t=432s)
3. **Read, discard, recover.** From a pinned inbox, a link that would open a new tab could first open as a Peek overlay. Dismiss it to stay in the inbox, promote it to a tab for later or open beside the inbox. Clear Today (⇧⌘K on Mac), then search Archived Tabs in Library and reopen the item. Mac ⇧⌘T reopened even a recently closed Peek. [Reopening a recently closed tab](https://resources.arc.net/hc/en-us/articles/20498463803799-Arc-for-macOS-2021-Release-Notes) could restore its Back history. Browsing history instead lists visits. [Peek tour](https://www.youtube.com/watch?v=OOKMLMTroMo) · [Windows controls](https://resources.arc.net/hc/en-us/articles/22513842649623-Arc-for-Windows-2023-2026-Release-Notes) · [Mac Library and Archive](https://resources.arc.net/hc/en-us/articles/20498377604887-Arc-for-macOS-2023-Release-Notes)

## What a swipe changes

Arc’s [Spaces](https://www.youtube.com/watch?v=kVZZv1ygNP8) organized work. The [profile](https://www.youtube.com/watch?v=A5BzkowY_B8&t=186s) supplied the login. A swipe could change both, or change the project while keeping the login.

| Gesture or action | What stays | What changes |
| --- | --- | --- |
| Cosmos trial, swipe Personal → Studio | Personal’s tabs and histories wait for you. | The current page, tabs, pins and Favorites come from Studio. No actual accounts are connected. |
| Arc, switch between two Spaces using one profile | The same accounts and Favorites remain available. | Each Space has its own pinned and temporary tabs. |
| Arc, switch to a Space using another profile | The old Space keeps its organization. | The visible tabs and the account context both change. |

A second layer would let someone separate two projects without signing in again. It would also require a way to show which projects share an account. A horizontal gesture over page content must stay separate from switching profiles in the sidebar.

## Getting around

- **Sidebar and Spaces.** Switch sidebars by [swiping with two fingers over the sidebar](https://allthings.how/how-to-use-spaces-in-arc-browser/) or [Mac ⌥⌘← and ⌥⌘→](https://www.hongkiat.com/blog/arc-browser-keyboard-shortcuts/). Give each a name, icon and color, and organize pins in nested folders. The bottom + created a Space. Hide or show the sidebar with ⌘S. Keeping a full URL and pinned extensions continuously visible was a separate toolbar option. [Space tour](https://www.youtube.com/watch?v=kVZZv1ygNP8) · [Mac toolbar](https://resources.arc.net/hc/en-us/articles/20498377604887-Arc-for-macOS-2023-Release-Notes) · [Windows themes](https://resources.arc.net/hc/en-us/articles/22513842649623-Arc-for-Windows-2023-2026-Release-Notes)
- **Organize by dragging.** On Mac, resize the sidebar from its edge or double-click to reset its width. Drag a tab across to another Space, search inside a folder from its magnifier, or use the Library’s Space Viewer to move tabs into an empty Space. [Sidebar sizing](https://resources.arc.net/hc/en-us/articles/20498463803799-Arc-for-macOS-2021-Release-Notes) · [Folders and Spaces](https://resources.arc.net/hc/en-us/articles/20498417809815-Arc-for-macOS-2022-Release-Notes) · [Space Viewer](https://resources.arc.net/hc/en-us/articles/20498377604887-Arc-for-macOS-2023-Release-Notes)
- **Search, switch, act.** ⌘T on Mac or Ctrl+T on Windows opened a command bar for a new address, a web query, an existing tab or an action such as adding a split. ⌘L or Ctrl+L offered the current address. Mac site search accepted a shortcut then Tab. Search engine choice lived in profile settings. [Command bar tour](https://www.youtube.com/watch?v=sKUdS1LUzhs) · [Mac site search](https://resources.arc.net/hc/en-us/articles/20498377604887-Arc-for-macOS-2023-Release-Notes) · [Search settings](https://resources.arc.net/hc/en-us/articles/20498293324823-Arc-for-macOS-2024-2026-Release-Notes) · [Windows](https://resources.arc.net/hc/en-us/articles/22513842649623-Arc-for-Windows-2023-2026-Release-Notes)
- **Commands only.** Type a slash followed by a space in the Mac command bar to narrow results to browser actions. Someone looking for “split” could find the command even with several open pages about splits. This filter is a separate choice from where the address goes. [Mac 2022](https://resources.arc.net/hc/en-us/articles/20498417809815-Arc-for-macOS-2022-Release-Notes)
- **Back to your place.** A long press on Back or Forward revealed that tab’s history on Windows. On Mac, middle-click a history arrow to branch into a new tab. ⌘Y opened browsing history. Library collected downloads, media and searchable archived tabs. Ctrl+Tab switched among the five most recent tabs. Mac ⌘1–8 selected sidebar positions, with Favorites optionally excluded. Shortcuts could be reassigned and a conflicting site command given priority. [Windows](https://resources.arc.net/hc/en-us/articles/22513842649623-Arc-for-Windows-2023-2026-Release-Notes) · [Mac 2023](https://resources.arc.net/hc/en-us/articles/20498377604887-Arc-for-macOS-2023-Release-Notes) · [Mac 2022](https://resources.arc.net/hc/en-us/articles/20498417809815-Arc-for-macOS-2022-Release-Notes) · [Switcher FAQ](https://resources.arc.net/hc/en-us/articles/44413577819159-Arc-Sunset-Frequently-Asked-Questions) · [Shortcut tour](https://www.youtube.com/watch?v=zcOysbiQd2A) · [Independent shortcut list](https://www.hongkiat.com/blog/arc-browser-keyboard-shortcuts/)
- **Peek or split.** Shift-click could request Peek directly. Windows offered separate controls for automatic Peek from saved tabs and the Shift gesture. Ctrl+O expanded a Peek. To keep two pages together, drop a tab next to another, then revisit or pin the resulting split. Side-by-side and stacked layouts let someone keep a brief and editor together. Windows also accepted Ctrl+Shift+Plus. [Peek](https://www.youtube.com/watch?v=OOKMLMTroMo) · [Keeping a split, 2:08–2:34](https://www.youtube.com/watch?v=GwvHZgF_fWY&t=128s) · [Windows controls](https://resources.arc.net/hc/en-us/articles/22513842649623-Arc-for-Windows-2023-2026-Release-Notes) · [Drag on Mac](https://resources.arc.net/hc/en-us/articles/20498293324823-Arc-for-macOS-2024-2026-Release-Notes)

## Which window, which account?

- **Mac windows.** ⌘N opened another normal window, Ctrl+⌘N a blank one and ⇧⌘N an incognito window. Normal windows briefly had distinct unpinned tabs in May 2023. Version 1.5 in August restored sharing. November’s Tab Handoff let the same live page follow the user between windows, keeping form input, scroll and playback. To compare two positions independently, duplicate a tab. Nothing here promises transfer of live forms across devices. [Mac changes](https://resources.arc.net/hc/en-us/articles/20498377604887-Arc-for-macOS-2023-Release-Notes) · [Option-drag to duplicate](https://resources.arc.net/hc/en-us/articles/20498417809815-Arc-for-macOS-2022-Release-Notes) · [Independent shortcut list](https://www.hongkiat.com/blog/arc-browser-keyboard-shortcuts/)
- **External links on Mac.** With Arc as the default browser, a mail link could open in a small, separate Little Arc window. The feature could be disabled. ⌥⌘N started a lookup from another app. *Open In* let you choose a Space, [⇧⌘O and arrow keys](https://resources.arc.net/hc/en-us/articles/20498417809815-Arc-for-macOS-2022-Release-Notes) selected a destination and ⌘O moved the page into the main browser. Little Arc remembered a profile per domain and had its own six-hour archive setting. [Original behavior](https://resources.arc.net/hc/en-us/articles/20498463803799-Arc-for-macOS-2021-Release-Notes) · [Later changes](https://resources.arc.net/hc/en-us/articles/20498377604887-Arc-for-macOS-2023-Release-Notes) · Independent accounts of [Open In](https://blog.warrenweb.net/arc-little-arc/) and the [Set as Default Browser command](https://defaultbrowser.org/mac/set-arc-as-default/).
- **Routing.** Air Traffic Control could direct incoming links to a Space using the URL or originating app. A colleague’s link could go to Work while an unrelated link went elsewhere. The migration FAQ limits which rules could move to Dia. This is separate from the system choice of which browser gets the link. [Link rules FAQ](https://resources.arc.net/hc/en-us/articles/44413577819159-Arc-Sunset-Frequently-Asked-Questions) · [Mac routes, including restored tabs](https://resources.arc.net/hc/en-us/articles/20498377604887-Arc-for-macOS-2023-Release-Notes)

## Work beside the page

- **Extensions and page controls.** Arc supported [Chrome Web Store extensions](https://resources.arc.net/hc/en-us/articles/44413577819159-Arc-Sunset-Frequently-Asked-Questions). Pin extensions near the URL, cycle through them with ⌘E, or switch profile to change the set. On Mac, Reader Mode simplified a page. Developer Mode turned on automatically for localhost and could be enabled per site. [Extensions tour](https://www.youtube.com/watch?v=A5BzkowY_B8&t=432s) · [Mac extension keys](https://resources.arc.net/hc/en-us/articles/20498417809815-Arc-for-macOS-2022-Release-Notes) · [Site controls and modes](https://resources.arc.net/hc/en-us/articles/20498377604887-Arc-for-macOS-2023-Release-Notes)
- **Live items.** Making Google Calendar a Favorite could give you an upcoming meeting and a Join button at the right time. A GitHub Live Folder followed pull requests without filing tabs manually. [Mac Live Calendar](https://resources.arc.net/hc/en-us/articles/20498293324823-Arc-for-macOS-2024-2026-Release-Notes) · [Windows countdown](https://resources.arc.net/hc/en-us/articles/22513842649623-Arc-for-Windows-2023-2026-Release-Notes) · [GitHub tour](https://www.youtube.com/watch?v=x1TV6rBi_jM)
- **Media.** Switch tabs while video plays and it could follow in a floating Mini Player. A site control disabled the automatic switch. On Windows, dismissing the video still let you play audio from the sidebar. [Original Mac player](https://resources.arc.net/hc/en-us/articles/20498463803799-Arc-for-macOS-2021-Release-Notes) · [Windows audio controls](https://resources.arc.net/hc/en-us/articles/22513842649623-Arc-for-Windows-2023-2026-Release-Notes)
- **Copy and share.** On Mac, ⌘⇧C copied the page address and dropped known tracking parameters ([Supercopy](https://resources.arc.net/hc/en-us/articles/20498463803799-Arc-for-macOS-2021-Release-Notes)). With several tabs selected, the same shortcut copied their addresses together. Capture a selected region for editing, copying or saving in Library. Anyone with the link to a shared Space, folder or split could view it. Arc users could add a copy. A Windows release removed the unavailable folder action. [Copy and Capture](https://resources.arc.net/hc/en-us/articles/20498417809815-Arc-for-macOS-2022-Release-Notes) · [Shared Collections](https://resources.arc.net/hc/en-us/articles/20498377604887-Arc-for-macOS-2023-Release-Notes) · [Windows limits](https://resources.arc.net/hc/en-us/articles/22513842649623-Arc-for-Windows-2023-2026-Release-Notes)
- **Customize a site.** Boosts offered a visual editor and a per-site switch. This was distinct from coloring a Space or installing an extension. [Boosts V2](https://resources.arc.net/hc/en-us/articles/20498377604887-Arc-for-macOS-2023-Release-Notes)

## What crossed a boundary

- **Coming in.** The [Mac import tour](https://www.youtube.com/watch?v=sXzHXHzJMmU) covers bookmarks, history, passwords, autofill and extensions from Chrome, Safari and Firefox, with different steps and coverage for each. Imported bookmark folders could become Spaces. Mac later pinned extensions that had been pinned in the source browser. Windows added cookie import separately. [Mac import updates](https://resources.arc.net/hc/en-us/articles/20498293324823-Arc-for-macOS-2024-2026-Release-Notes) · [Windows updates](https://resources.arc.net/hc/en-us/articles/22513842649623-Arc-for-Windows-2023-2026-Release-Notes)
- **Sync.** At Windows 0.14.2, enabling Arc Sync under the same account on Mac and Windows carried Spaces, folders and tabs. History, passwords, extensions, Favorites and profiles were excluded then. A synced work tab did not guarantee a signed-in site or its Favorite shortcut. [Windows sync launch](https://resources.arc.net/hc/en-us/articles/22513842649623-Arc-for-Windows-2023-2026-Release-Notes)
- **Phone.** The [early iPhone companion](https://www.youtube.com/watch?v=s8nqm8lefwM) and later Arc Search had different capabilities. [Mac 1.40](https://resources.arc.net/hc/en-us/articles/20498293324823-Arc-for-macOS-2024-2026-Release-Notes) described managing synced tabs and pinning from a phone. Sign-in, sync and mobile AI ended on 23 November 2026. The iOS browser and existing Android installs retained basic browsing and open-tab export. Android left Google Play. [Mobile FAQ](https://resources.arc.net/hc/en-us/articles/25482329571479-Arc-for-iOS-Android-Arc-Search)

### What could come with you? (T2230)

Imagine moving five items. Personal and Studio each have **Journal** saved to the front page and open at *A winter crossing*. Back goes to the front page in Personal and to *Letters from sea* in Studio. In Personal you also saved the same **Chart** under both **Islands → Notes** and **Books → Notes**. *Reading the fog* is open for today.

These are generated examples. Import is still an open choice in T2064.

| Starting point | What the example tells us |
| --- | --- |
| **Arc links** | The [desktop export guide](https://resources.arc.net/hc/en-us/articles/25583851606039-How-Do-I-Export-My-Data-from-Arc) describes a Markdown section per Space. The [shutdown FAQ](https://resources.arc.net/hc/en-us/articles/44413577819159-Arc-Sunset-Frequently-Asked-Questions) promises a list of links. Neither specifies which address survives a detour. Keep any Space headings for review. Ask which profile should receive each set. |
| **Chrome bookmarks** | [Chrome exports HTML](https://support.google.com/chrome/answer/96816?hl=en). [Chromium’s writer](https://chromium.googlesource.com/chromium/src/%2B/HEAD/chrome/browser/bookmarks/bookmark_html_writer.cc) preserves named subfolders but moves the contents of Other and Mobile up a level. Two bookmark trees, one per profile, keep all four saved entries, including both placements of Chart. They give no Back destination for Journal. |
| **A collection with live tabs and history** | If the source identifies the profile, saved address, open tab and history, a shortcut or a persistent item can resume the article with the right Back destination. An ordinary bookmark opens the front page separately. Closing the article leaves the saved front page in all three designs. This row assumes the extra information is available. |

Merging by URL shrinks five links to **three**. That loses a profile’s Journal and one placement of Chart. Copying one Favorite per Space can cause the opposite problem. If Weekend and Travel both use Personal, importing Journal from both gives Personal two copies.

**Proposal.** Show each collection, let the person choose its destination and leave the links unopened. Keep today’s reading separate from saved items when the source tells them apart. Only combine placements or resume a live tab when the source identifies the relationship.

[Direct migration to Dia](https://resources.arc.net/hc/en-us/articles/44413129117591-Move-from-Arc-to-Dia) has access to richer data. Dia’s [November release notes](https://www.diabrowser.com/release-notes/1-57-find-your-flow) confirm nested groups and importing unpinned Arc tabs. The migration guide and shutdown FAQ disagree on whether nested folders stay nested during import. Group capacity alone cannot tell us which paths survive.

## Optional and retired tools

[Arc Max at launch](https://www.youtube.com/watch?v=y7koAGLf0EE) offered short link previews, clearer pinned titles, suggested download names, Ask on Page and ChatGPT from the command bar. [Later Mac releases](https://resources.arc.net/hc/en-us/articles/20498293324823-Arc-for-macOS-2024-2026-Release-Notes) added Tidy Tabs to organize Today and Instant Links to open search results directly with Shift+Enter. Tidying and clearing were separate buttons. Ask on Page was subsequently removed. Arc Notes was separately retired with export. [Desktop AI ended on 3 December 2026](https://resources.arc.net/hc/en-us/articles/44412972248471-Arc-Sunset-Key-Dates-and-What-to-Expect).

The owner excluded [Easels](https://www.youtube.com/watch?v=ukquBSOpmTk). The [FAQ](https://resources.arc.net/hc/en-us/articles/44413577819159-Arc-Sunset-Frequently-Asked-Questions) also lists Boosts, Little Arc, TypeTravel and Instant Links as missing from Dia. An [independent comparison](https://byearc.com/how-we-score/) identifies TypeTravel with pressing Tab in an empty command bar to find actions. The FAQ only names it. The release notes document the slash and space filter above. The relationship between these shortcuts remains uncertain.

## What Chrome already covers on desktop

| Task | Chrome’s documented route | The Arc choice |
| --- | --- | --- |
| Save a page and keep using it | [⌘D saves a bookmark](https://support.google.com/chrome/answer/157179?hl=en) in a [separate collection](https://support.google.com/chrome/answer/188842?hl=en). [Pinning a tab](https://support.google.com/chrome/answer/2391819?co=GENIE.Platform%3DDesktop&hl=en) makes it icon-sized. | Keep a saved URL on a named tab, allow a reset after navigating, and choose what closing means. |
| Organize work | [Vertical tabs, hover expansion, tab search and saved groups](https://support.google.com/chrome/answer/2391819) already exist. [Profiles](https://support.google.com/chrome/answer/2364824?hl=en) separate history, bookmarks, settings and passwords. | Decide whether several project sidebars share one login and the same Favorites. |
| Compare pages | [Split view](https://support.google.com/chrome/answer/16971124?hl=en) pairs two sites side by side or stacked. History can restore a split. | Decide if the pair itself deserves a named, persistent pin or should be temporary. |
| Reuse muscle memory | [Mac ⌘S saves a page, ⌘N opens a window](https://support.google.com/chrome/answer/157179?hl=en). | Arc kept ⌘N, used ⌘S for the sidebar, and offered a separate blank window. |

## Five choices for the next round

1. Should the Favorite and tab share one place in the window? When resetting a Favorite, should the detour stay in Back history or open in a separate tab?
2. Should Spaces with one login share Favorites, all pins, or neither?
3. Should temporary tabs wait for manual cleanup or move to a searchable archive on a timer?
4. Should another window resume the same live page or open an independent copy?
5. Should links open immediately, in a dismissible preview, or in a chosen Space based on their source?

These are independent choices. A top bar or a sidebar can be tried separately from them.
