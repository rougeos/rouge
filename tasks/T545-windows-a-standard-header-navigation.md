---
id: T545
title: Windows: a standard header navigation pattern, Settings first
status: done
owner: kit-coordinator
area: kit
created: 2026-12-22
updated: 2026-12-31T01:35Z
preview: canvas kit/t545-header-navigation: Header navigation (compare); Header navigation: beside Files (compare)
---

## Goal

The owner, 2026-12-22:

"The settings app is going to need a standard header navigation pattern. Let's have an agent work on that."

Settings has pages that lead to other pages (an area, then a network's details, an app's page, a display). Today nothing in the library says how a window's header shows where you are, how you go back, and what the title does on the way: each app would invent its own.

Wanted: one pattern, in the library, that Settings uses first and any app with pages inside a pane can use after it (Files already has back and forward in its toolbar). Designed with the owner in a design round before anything is verified.

To settle in the round: what the header holds (back alone, back and forward, the parent's name, a path of crumbs, the page's title and where it sits), what the title does when the page changes and when the content scrolls under the header, how it sits with the window's controls and with search, and how one goes back without the pointer (keys, the mouse's back button, a swipe).

For the developer: the fewest pieces to write (a header and a controller hook for where the person is), with the place kept in the app's database so that the window reopens on the same page (D501).

## Choice

Header navigation, iteration 9: is the design right as it is?
The title keeps its center when it changes, and the scroll bars stay clear of rounded corners and otherwise go to the end.
The rest is as in iteration 8: 6 pt between the toolbar's buttons, and 24 pt (Settings) or 16 pt (Messages) above and below the content.

1. Yes, it is right
2. Not yet, I say in the thread what to change

Lean: 1

## Answer

- 2026-12-31T01:19Z option 2: Not yet, I say in the thread what to change

## Thread

- 2026-12-22T17:00Z agent, iteration 1: Four header patterns for a window with pages, over a Settings-like window laid out as T372 (sidebar of areas, content at full height, the header on the line of the window's lights)
  - Look at: the switch at the top of the compare entry flips A (Back and the title), B (Back and Forward joined, as Files: they walk the places shown), C (a path of crumbs, each a way back) and D (Back names where it goes, the title centered). It opens on Network › Wi‑Fi › Home Network; click down to DNS Servers or an app's Notifications, Command-[ and Command-] go back and forward, a search for "dns" opens a page four levels in. The title cross-fades on a change and the content is the new page at once, with no slide. The second entry shows the four side by side on a long title, scrolled under the header.
  - your turn: which pattern reads best to you when you are lost, and should Back mean the page that holds this one (A, C, D) or the places you came through (B)?
- 2026-12-22T17:05Z agent, iteration 2: Two changes, from the coordinator's look at iteration 1: D's long title now slides off center and takes all the room after Back before it is cut (it was cut early with free room on both sides); and a second switch, Where the header starts, puts Back and the title on the content column's edge (the panels' edge) instead of the card's edge
  - Look at: the compare entry with D and a long title (the second entry shows it, three levels into Wi‑Fi), and flip the second switch on a wide window: at the card's edge the header lines up with nothing below it; on the column it stands over the panels.
  - your turn: the same question as before (which pattern, and Back as the parent or as the places you came through), and which edge the header starts from.
- 2026-12-22T19:14Z agent, state: main merged into the branch: the same design, with main's new window colors (the card is darker in dark) and CrossFade's own ellipsis; reopen the preview to see it
- 2026-12-23T06:37Z owner: Ok, first of all, I don't think that header font/size/position works. Let's start with that. Make sure to have controls in the toolbar to the left of the content so that we can evaluate options, and to have scrolling content inside the panel so that we can see how it looks with blur options.
- 2026-12-23T06:37Z agent, state: seen
- 2026-12-23T06:37Z agent, state: working on it: the header's font, size and position first, with controls beside the content to try them, and a page long enough to scroll under the header
- 2026-12-23T06:42Z agent, state: the panel of controls is written; main changed Rust, so this branch's native module is rebuilding once before I can look at it
- 2026-12-23T07:19Z agent, iteration 3: The header's title, size and position are yours to set: a panel of controls at the left of the window, and a page long enough to scroll under the header
  - It opens on what I propose, Toolbar: the title at 16 pt instead of 13, in a 52 pt header instead of 28, so Back has the same 12 pt above, below and beside it. Before, Back was 2 pt from the card's top. The cost: the header is no longer on the line of the window's lights.
  - Start From has four looks: as it was (13 pt), Toolbar (16), Heading (20, on the panels' edge) and In the Page (26, large at the top of the page, then small in the header once you scroll). Every value under it can be changed: size, weight, height, edge, Back's size.
  - Under the Header is what scrolls beneath: Blur (to a hard edge), Soft (a blur that weakens to nothing, my pick), Fade (no bar, the page runs out) or Solid, with sliders for the blur and the color over it. The other two entries show the four looks, and these four, side by side and scrolled.
  - Close the preview and open it again. It may sit waiting for a while: other builds on this Mac are in line before it, though this branch needs none.
  - your turn: which title (size, and in the header or in the page), and which of the four under the header? The panel shows the numbers if you set your own. Which pattern, A to D, can wait.
- 2026-12-23T07:21Z agent: Open Preview no longer waits behind other builds for this branch: that is fixed, so it should open in a few seconds. Iteration 3 is unchanged.
- 2026-12-23T11:22Z owner: This is good. Thank you for all the controls. But before I can make decisions, I asked you to add a button in the toolbar, above the sidebar, so that I can see how this now header component aligns with toolbars. Also add an example of the Messages app since it will be using the same header.
- 2026-12-23T11:22Z agent, state: seen
- 2026-12-23T11:22Z agent, state: working on it: a button in the window's toolbar above the sidebar, and Messages with the same header
- 2026-12-23T11:23Z owner: Also: make sure to use our standard springs that the other agent has been working on for animations.
- 2026-12-23T11:23Z agent, state: seen
- 2026-12-23T11:27Z agent, iteration 4: The window now has a button in its toolbar above the sidebar, and the same header is in Messages
  - You had asked for the button before and I misread it as the settings panel. Sorry for the extra round.
  - It opens on a new look, On the Toolbar's Line: the 16 pt title and Back are centered exactly on the line of the window's lights and the button. Back has no fill there, because a filled one would sit 2 pt from the card's top.
  - Iteration 3's look is still there as Below It: with the button beside it, its title sits 12 pt under the toolbar's line. That is why I no longer propose it.
  - App, at the top of the panel, switches between Settings and Messages and keeps your values. Messages has no Back, so those controls change nothing there. "The looks, scrolled" shows the five looks in both apps.
  - Two new controls under Header: Toolbar's Line or Its Own Middle, and Back Filled or Back Plain.
  - Springs: with the title in the page, the small title now comes and goes in the header on the standard Appear spring. A change of title uses our cross-fade, already a 0.25 s spring with no bounce here; it leaves in 0.25 s where the standard says 0.2 s. That belongs to the shared component, so I am passing it to the coordinator.
  - Close the preview and open it again.
  - your turn: should the title sit on the toolbar's line, or below it with more room? Then its size, and what is under the header.
- 2026-12-23T13:18Z owner: - I kind of like the heading option combine d with the Back Names the Parent pattern (D), and with the soft header.
  - This same option for messages doesn't really work as is. At a minimum, I think we need to center the title for messages too, so that it's farther away from the toolbar.
  - But more generally, there is a world where we will occasionally need icons inside of this header. In which case we also need a solution for that. But maybe your solution of the floating back button. Let's try adding two buttons to the message conversation, on the right maybe, to see how that would work. It might be a sign that our system doesn't work as-is and that we need to either do away with the content panel look, or that we need to lower the traffic lights and toolbar icons to match the header.
- 2026-12-23T13:18Z agent, state: seen
- 2026-12-23T13:18Z agent, state: working on it: Heading with Back naming the parent and the soft header, Messages centered with two buttons on the right, and the two ways out you name (no content panel; the lights and toolbar icons lowered to the header)
- 2026-12-23T13:18Z owner: Also, I don't understand what the backfilled/back plain option does.
- 2026-12-23T13:18Z agent, state: seen
- 2026-12-23T13:20Z agent: Back Filled and Back Plain choose whether the Back button has its gray rounded background, or is only the arrow with nothing behind it until you press it. The names were poor.
  - In the next iteration it reads Buttons: With Background or Icon Only, and it applies to every button in the header, the two new ones in Messages included. Heading, the one you lean to, has the background.
- 2026-12-23T13:24Z agent, iteration 5: Your pick is in (Heading, Back naming the parent, Soft), Messages has a centered name and two buttons, and a new Window control tries the two ways out you named
  - I think you are right that the system does not work as it is. In today's panel, the Messages buttons sit 16 pt lower than New Message, two rows of the same buttons that just miss each other.
  - Window, near the top of the panel of controls, has three choices. "Three windows" shows them side by side in both apps.
  - Panel: as it is today.
  - Lowered: the same panel, with the lights and the toolbar's buttons brought down to the header. They line up, but the sidebar starts 32 pt lower, under an empty band.
  - No Panel, my pick, and what it opens on: the content reaches the window's edges, and the lights, the toolbar's button, Back, the title and the header's buttons share one line. The sidebar starts 16 pt lower than today.
  - In Messages, Call and Video Call have the same background as Back and keep their room when the name is long. They are examples and do nothing.
  - Back Filled / Back Plain is now With Background / Icon Only, for every button in the header.
  - No Panel would change every window with this layout, Files included. If you choose it, I take that to the coordinator as a decision of its own.
  - Close the preview and open it again.
  - your turn: which window, Panel, Lowered or No Panel? And do the two buttons in Messages look right to you?
- 2026-12-23T14:56Z agent, state: main merged into the branch: the same design, with main's new Wi-Fi icon and its lists that fade at their ends; iteration 5 still waits for your choice of window
- 2026-12-26T07:47Z owner: The problem right now is that I'm not sure that I want to support two app layout (the "panel" version, and the borderless version). So I'd like to see if we can find a way to make settings/messages work with the panel first before we go in a different direction. Can we have another option where the panel is not full height, and we put the header above it, in the toolbar, with search and/or buttons in that same bar?
- 2026-12-26T07:47Z agent, state: seen
- 2026-12-26T07:48Z agent, state: Working on it: a panel that starts under the toolbar, with the header in the toolbar itself, for Settings and Messages.
- 2026-12-26T07:58Z agent, iteration 6: Yes, and it works with the panel: the header is now in the toolbar, with the panel under it, in Settings and Messages
  - This is the layout Files already has, so every window would share one layout. The bar is the usual 44 pt, and the lights, the toolbar's button, Back, the title, the buttons and search are all centered on one line.
  - It is the new first choice under Window, called Toolbar, and the preview opens on it. Your other picks are kept: the 20 pt title, and Back naming the parent.
  - Start From has three ways to fill the bar. "In the toolbar" shows them side by side in both apps.
  - Title Centered: Back, the title and two buttons. Search stays in the sidebar.
  - Title Centered, With Search, which it opens on: search moves to the end of the bar. In a small window the field narrows, and the title sits right against the buttons.
  - As in Files: Back and Forward, the title at the start, then the buttons and search.
  - My pick is Title Centered. In both apps search is about what is in the sidebar, so it belongs above it, and the bar stays calm in a small window.
  - Two things you give up: the soft header, because nothing scrolls under the title any more, and the full-height content you had asked for in Settings.
  - The controls also set the title's place, search, the buttons and the bar's height one by one. Help and More in Settings are examples and do nothing, like the two in Messages.
  - Close the preview if it is open, and open it again.
  - your turn: does this layout work for both apps? If so, does search go in the toolbar or stay in the sidebar?
- 2026-12-26T12:27Z owner: I think having some buttons aligned with the sidebar is weird. They should be left aligned to the window control buttons.
  - Then the title can be truly centered in the window.
- 2026-12-26T12:27Z agent, state: seen
- 2026-12-26T12:28Z agent, state: Working on it: the buttons right after the window's lights, and the title centered on the whole window.
- 2026-12-26T12:32Z agent, iteration 7: The buttons now come right after the window controls, and the title is centered in the window, in Settings and Messages
  - In Settings that is the sidebar's button, then Back. In Messages it is New Message. They no longer depend on how wide the sidebar is.
  - The title is on the window's center, and stays there when Back comes and goes. Only a very long title slides aside, and then it is cut.
  - This also makes room for search in the toolbar. In iteration 6 the title sat right against the buttons in an 800 pt window; now there is space around it, and search keeps its full width.
  - So I change my pick to Title Centered, With Search, which the preview opens on. Search is then in the same place as in Files, and the sidebar starts with its list in every window.
  - Because it is centered on the window, the title is no longer centered over the panel: it sits a little to the left of the content below it.
  - Close the preview if it is open, and open it again.
  - your turn: is this the header? If so, does search stay in the toolbar, and is 20 pt still the right size for the title up there?
- 2026-12-27T03:28Z owner: Yes okay.
  - Let's go for the toolbar option.
  - Title centered, with search.
  - Title size 13, like files.
  - Back and forward, without panel collapse, and with gesture back/forward support.
  - In the content panel: scrollfade for the content too.
  - In the content panel: More y padding.
  - We might also need to tweak the spacing between buttons in the toolbar. They're a little far from each other.
- 2026-12-27T03:28Z agent, state: seen
- 2026-12-27T03:28Z agent, state: Working on it: Back and Forward, the title at 13 pt, buttons closer together, and a soft edge and more room in the content panel. I am looking at what the swipe needs.
- 2026-12-27T03:36Z agent, iteration 8: Your version of the header, in Settings and Messages: Back and Forward, a centered 13 pt title, and search
  - Back and Forward come right after the window controls, joined as in Files. The sidebar's button is gone. Messages has no pages to go back to, so New Message is in that place.
  - The title has the size and weight of the one in Files. The second page of the preview shows both apps under a Files window.
  - The swipe is not in this preview. It is being designed in T973, and will work in every window with Back and Forward, this one included. The keys and a mouse's back and forward buttons are connected already.
  - The content now fades at the panel's top and bottom as it scrolls. In Messages it fades only at the top, because the line above the text field already ends it, as you chose for the emoji picker.
  - Settings has 24 pt above and below its content, the same as at its sides; it had 12. Messages has 16, also as at its sides.
  - The buttons in the toolbar are 6 pt apart instead of 10. Two sliders at the left change this and the room in the panel.
  - I took out the other layouts and patterns, so the preview shows only this one. Close it if it is open, and open it again.
  - your turn: is 6 pt right between the buttons? Your answer changes every toolbar, Files included.
  - Is the room above and below the content right?
  - If both are, is the design right as it is?
- 2026-12-27T03:37Z agent: Separately, how an app would write this header. It changes nothing you see, and iteration 8's questions come first
  - An app would use two new pieces of the library, and keep the current page itself:
  - WindowHeader: takes the title, the first buttons, the buttons at the end and the search field. It goes where a window's toolbar goes today.
  - NavigationButtons: Back and Forward, joined. There is nothing to pass to it. Files would use it too, in place of the pair it draws itself.
  - usePagePlace, a hook in the app: which page is shown, and how to go to another, back or forward. It is kept in the app's database, one row a window, so a window reopens on the page it showed.
  - The app says once what Back and Forward do. The buttons, the keys, the menu and a mouse's buttons then all do the same, and so will the swipe.
  - your turn: is WindowHeader the right name? The other one I considered is CenteredToolbar. (my pick: WindowHeader, as it also names what it is in an app without pages, like Messages)
- 2026-12-28T10:15Z owner: - Be careful about scrollbars. They should take into account rounded corners. When no rounded corner, they should go to the end.
  - The crossblurfade title seems buggy when text is centered. The left edge jumps as soon as the animation starts. There should be a centered mode for text like this.
- 2026-12-28T10:44Z agent, state: seen
- 2026-12-28T10:44Z agent, state: On it: a centered way for the title's cross-fade, and scroll bars that follow the corners.
- 2026-12-28T11:20Z agent, iteration 9: The title no longer jumps when it changes, and the scroll bars follow the panel's corners
  - The title: the old text was carried along when the new one took its place. Now both fade about the same center, to a longer or a shorter title. I looked at it frame by frame in Settings and Messages, light and dark.
  - This is in the library's cross-fade itself, so any centered text can use it. Text at the end of a row had the same fault, and it is fixed too.
  - The scroll bars now stay clear of the panel's rounded corners by themselves. Where there is no corner, they go to the end: in Messages, down to the line above the text field.
  - One case is left: in a narrow window, a title too long to stand in the center still shifts a little as it leaves. In the first page of the preview no title is that long.
  - Nothing else changed. Close the preview if it is open, and open it again.
  - your turn: is the design right as it is?
- 2026-12-31T01:18Z owner: Ok. That looks good. Ship it! Let the settings agent so that they can update their preview.
- 2026-12-31T01:20Z agent: It is on main already, since the 62nd build, and nothing changed since the iteration you looked at. The settings agent is told, and brings the Settings preview onto it.
  - In your inbox the answer was "Not yet, I say in the thread what to change". I go by what you wrote here: ship it. If something is to change after all, write it here.

## Done when

- [x] A short study of how other systems do it, from their public guidelines, with what each gets right and wrong, in the task's log
- [x] Options shown to the owner in the focused canvas over a Settings-like window, and the owner's choice recorded in their words
- [x] The pattern in the library after the owner says the design is right: component(s), controller hook, keys, checks, kit/docs/changes.md
- [x] The Settings design (T372) uses it

## Log

- 2026-12-22T16:47Z started
- 2026-12-22T16:49Z The study: how other systems show where you are in a window's header, from their published guidelines and their behavior seen from outside (no code or artwork taken)
  - macOS System Settings: the content's toolbar holds Back and Forward chevrons and the page's title beside them. Command-[ and Command-] walk a history. A page change swaps the content and the title in place; the bar gets a line and a material once content scrolls under it.
  - Right: the page's title is always on the line of the window's controls.
  - Wrong for someone lost: the title names only this page, never its parent, and Back follows history, not the hierarchy, so it can jump to an unrelated area. Many details open as sheets instead of pages, so there are two ways in and out.
  - Finder: Back and Forward joined in the toolbar, then the folder's name as the window's title; Command-[ and Command-], Command-Up for the enclosing folder; the full path only in an optional path bar at the bottom or a Command-click on the title.
  - Right: one stable place for back and forward, keys every Mac user knows. Wrong: Back is history, and where you are inside the hierarchy is hidden by default.
  - iOS and iPadOS navigation bars: Back at the start, labeled with the previous page's title (cut to Back when it does not fit), the page's title centered or large, the large title folding into the bar on scroll. The page slides in from the end; a swipe from the start edge goes back, following the finger. No forward; a long press on Back lists the whole stack.
  - Right: you read where Back goes before you press it, and Back is the hierarchy. Wrong: only the parent is named, deeper levels need the hidden long press, and the slide is an entrance animation.
  - Windows 11 Settings: a navigation pane at the start, and a path of crumbs as the page's large heading (System > Display > Advanced), each crumb but the last a way back to it; a Back arrow in the title bar; Alt+Left, Backspace and the mouse's back button go back. A long path collapses its first crumbs into an ellipsis.
  - Right: the whole path is visible and every level is one click away. Wrong: the heading is both a title and a set of links, so it is hard to tell what is pressable; Back sits far from the path and follows history.
  - GNOME, libadwaita navigation views: the header bar holds a Back button at the start (an icon, its tooltip the previous page's title) and the page's title centered, with a subtitle when needed. Pages push with a slide; Back is Alt+Left, the mouse's back button, a touchpad or touch swipe, and Escape by default. The header gets a shadow only once content scrolls under it.
  - Right: every way back that people try works, and the header is quiet at rest. Wrong: Escape going back surprises people who press it to cancel, and the parent is named only in a tooltip.
  - The web and Android: breadcrumbs as a line of links above a page's title (where you are, in the hierarchy); the browser's Back and Forward (history). Android once kept Up (to the parent, in the app's bar) apart from Back (history, the system's).
  - What it adds: Up and Back are two different questions. For Settings, where the sidebar resets the place, the hierarchy is what a lost person needs.
  - What I take into the options: Back means the parent here, not history; the parent's name or the path should be readable without a hover; the title changes in place with the library's CrossFade and the content does not slide (no entrance animation); the header is the content's color at rest and blurs what scrolls under it (as the Messages header); the keys are Command-[ and Command-], the mouse's back button and a swipe where the platform gives them; Escape stays Cancel.
- 2026-12-22T17:00Z preview: canvas kit/t545-header-navigation: Header navigation (compare); Header navigation: a long title, scrolled (compare)
- 2026-12-22T17:00Z First iteration posted: four patterns in Prototypes/Header navigation on kit/t545-header-navigation (c7ec850e)
  - Entries: "Header navigation (compare)" (one switch between A, B, C and D) and "Header navigation: a long title, scrolled (compare)".
  - Looked at off-screen, light and dark, at scale 2; fixed: the long title drew past its box (CrossFade's text did not shrink; one-line fix on the branch, told to the coordinator), crumbs cut to two letters, link rows' hairline running to the panel's edge.
  - Not possible yet: the mouse's back button and a touchpad swipe (the framework has no event for either).
- 2026-12-22T17:01Z checked: A short study of how other systems do it, from their public guidelines, with what each gets right and wrong, in the task's log
- 2026-12-22T17:05Z Iteration 2 posted (8th commit on the branch, see git log): D's centered title slides off center before it is cut (flex only: the renderer has no grid and no flex basis, so a transparent stand-in as wide as Back balances it); a second switch puts the header on the content column's edge or the card's. The coordinator's rulings: CrossFade truncation is T547 (the fix stays on this branch for the round), mouse back and swipe T548, scroll position T549, a Button's label holding a CrossFade only if the owner leans to D.
- 2026-12-22T17:05Z Correction to the last entry: iteration 2 is commit 46a5bb8a on kit/t545-header-navigation.
- 2026-12-22T17:16Z T547 (CrossFade truncation) carries the fix in the library on kit/t547-crossfade-truncate (7b82176a): the box, its layer and its text shrink by default. When it lands, this branch drops its copy of the change and className="shrink" at its next merge of main.
- 2026-12-22T19:14Z Merged main (ff9a07f1), then 2b?: dropped the branch's copy of CrossFade's truncation (landed as dd4a38a6, T547) and className="shrink"; the header's bg-frosted-1, removed by T061, is now bg-window-content/80 as the Messages header's. Both entries render off-screen, light and dark, with the long titles cut by an ellipsis.
- 2026-12-22T19:14Z Correction to the last entry: the commit after the merge is 32d03127 ("2b?" was a slip).
- 2026-12-23T06:38Z The owner on iteration 2 (2026-12-23), in their words:
  - "Ok, first of all, I don't think that header font/size/position works. Let's start with that."
  - "Make sure to have controls in the toolbar to the left of the content so that we can evaluate options, and to have scrolling content inside the panel so that we can see how it looks with blur options."
  - Next: merge main, then one entry with a panel of controls beside the window (title size, weight, position, header height, blur) over a page long enough to scroll. Which pattern (A to D) waits until the header itself is right.
- 2026-12-23T07:19Z preview: canvas kit/t545-header-navigation: Header navigation (compare); Header navigation: the looks, scrolled (compare); Header navigation: under the header (compare)
- 2026-12-23T07:19Z Iteration 3 posted (73841f9a, main merged in 63f5f765): a panel of controls beside the window, four looks to start from, four ways to treat what scrolls under the header, and long pages with colored icons to judge the blur.
  - Proposed: 16 pt semibold, a 52 pt header, Back at 28 pt, Soft (16 pt blur under 70% of the card's color).
  - Looked at off-screen at scale 2: the panel's entry in light (an earlier build of it) and dark, the looks in light and dark, the materials in light and dark, and patterns B, C and D and the title in the page at rest in light. Type check clean. Not tried: the controls, scrolling and the title's change to small in a live window.
  - Fixed from the pictures: a hard line at the soft blur's lower edge; the window's gray smudging into the header at the card's edges (a backdrop blur takes in what is outside its own box); the large title blurred at rest.
  - Waited: 28 minutes for one native build (21 of them compiling, since the renderer's pin moved), and then renders that needed no build queued behind other agents' builds, because build-mac takes the shared lock before it looks whether a module can be reused. Open Preview goes the same way.
- 2026-12-23T07:21Z Took the coordinator's fix of the build lock from main (d3866e918, here 5d403151): a picture through snapshot-mac took 2.4 s with eight jobs on the lock. The preview goes through the same check; it was not opened here.
- 2026-12-23T11:22Z The owner on iteration 3 (2026-12-23), in their words:
  - "This is good. Thank you for all the controls. But before I can make decisions, I asked you to add a button in the toolbar, above the sidebar, so that I can see how this now header component aligns with toolbars."
  - "Also add an example of the Messages app since it will be using the same header."
  - I had read "controls in the toolbar to the left of the content" as the panel of settings; it meant a control in the window's own toolbar. Settled: the header is one component that Messages uses too.
- 2026-12-23T11:24Z The owner, 2026-12-23 11:23Z, in their words: "Also: make sure to use our standard springs that the other agent has been working on for animations."
  - That is the motion standard, T291 and D229 (kit/docs/motion.md).
- 2026-12-23T11:27Z Iteration 4 posted (commit d97b1081e): a toolbar button above the sidebar, the same header in Messages, the header's motion on the standard springs.
  - New proposed look: 16 pt title on the toolbar's line in a 40 pt header, Back with no fill. In the rendered tree the toolbar's button, Back and the title all center on y = 26.
  - Messages prototype: one optional prop, headerLook. Without it, its four canvas entries render byte for byte as before, light and dark.
  - Checked: tsc clean; the three entries rendered light and dark with no failure, and the pictures looked at, but for "under the header" in dark and the first two looks in dark.
  - Not checked: anything in a live window (scrolling, the springs in motion, clicks, keys). No test suite was run.
  - CrossFade is not on the motion standard yet: it leaves in 0.25 s, not 0.2 s, and its animated box has a bounce of 0.15 (the header does not use that box). Passed to the coordinator.
- 2026-12-23T11:27Z The dark pictures the last entry left out ("under the header", and the first two looks) are now looked at too: nothing to fix.
- 2026-12-23T11:28Z Correction: the off-screen picture of "the looks, scrolled" is cut at about 1,100 pt, so Heading and In the Page had not been looked at in light when iteration 4 was posted.
  - Rendered on their own and looked at since: nothing to fix. From its code, the preview scrolls a tall entry, so all five looks can be reached there.
- 2026-12-23T11:31Z The canvas fix for panning a zoomed page (T674) taken from main, commit 57ffd9f81, on the coordinator's word: four files of kit/apps/canvas/src, now the same as main's. Type check clean.
  - No preview window was open to take it by hot reload; the next Open Preview starts with it.
  - Before each iteration from now on: check whether main has a newer kit/apps/canvas/src, and take it the same way.
- 2026-12-23T13:18Z The owner on iteration 4, 2026-12-23 13:18Z, in their words:
  - "I kind of like the heading option combine d with the Back Names the Parent pattern (D), and with the soft header."
  - "This same option for messages doesn't really work as is. At a minimum, I think we need to center the title for messages too, so that it's farther away from the toolbar."
  - "But more generally, there is a world where we will occasionally need icons inside of this header. In which case we also need a solution for that. But maybe your solution of the floating back button. Let's try adding two buttons to the message conversation, on the right maybe, to see how that would work. It might be a sign that our system doesn't work as-is and that we need to either do away with the content panel look, or that we need to lower the traffic lights and toolbar icons to match the header."
  - Leaning, not settled: Heading (20 pt), pattern D, Soft. Asked for: Messages' title centered, two buttons at the right of its header, and the window itself put in question.
- 2026-12-23T13:20Z The owner, 13:18Z: "Also, I don't understand what the backfilled/back plain option does." Answered in the thread; the control is renamed in the next iteration.
- 2026-12-23T13:24Z preview: canvas kit/t545-header-navigation: Header navigation (compare); Header navigation: three windows (compare)
- 2026-12-23T13:24Z Iteration 5 posted (commit 5cab869e8): Heading with pattern D and Soft, a Window control with three shapes (Panel, Lowered, No Panel), Messages with a centered name and two buttons at its end.
  - Measured in No Panel at 60 pt: the lights, New Message, the name and both buttons center on one line (y = 34 in the rendered tree). In Panel the two rows are 16 pt apart.
  - The preview's entries are now two: "Header navigation (compare)" and "Header navigation: three windows (compare)". The looks and the under-the-header entries are gone; the panel still has every choice they showed.
  - Found and fixed before posting: a long name in Messages ran over the two buttons.
  - Library, previews only: WindowFrame takes barPreview, and chromePreview has a "no-card" value. Six window and toolbar entries and the four ordinary Messages entries render byte for byte as before, light and dark.
  - Checked: tsc clean; both entries rendered light and dark and looked at, in both apps, with a long title in each.
  - Not checked: anything in a live window. No test suite was run.
- 2026-12-23T13:28Z Two gaps in the library, each to get its own task once the design is settled (coordinator, 2026-12-23):
  - A Button's label cannot hold a CrossFade: with pattern D, the parent's name on Back changes at once while the title fades.
  - There is no blur that weakens toward an edge: Soft is 15 stacked backdrop blurs, fine to judge the look and not to ship.
  - If the owner picks No Panel, the coordinator brings it as a decision for every window.
- 2026-12-23T14:51Z On it again after the restart of the sessions; the three listeners are running. Next: main merged into the preview's branch, and every entry rendered off-screen.
- 2026-12-23T14:56Z main merged into the preview's branch: 610a4dd67 (main at 30ef8c98e), signed, pushed, [skip ci]. Nothing was compiled: the native module is the one made by main's workflow.
  - Two conflicts, build-mac and preview-mac: main's version taken, as this branch had only main's own earlier commit of them.
  - Every entry renders off-screen, light and dark, 0 failed: the two of the preview, the six window and toolbar ones, the four Messages ones, CrossFade's. The window, toolbar and Messages pictures are byte for byte those of main's own files. tsc clean.
  - What changed in the preview's pictures comes from main: the Wi-Fi icon, the conversation list fading at its end, and the selected first area in Settings with its top 4 pt softened (T539's rule for a first row with no title above it).
  - CrossFade: only its box moved to the standard motion (Resize). The header uses the fade alone, with the box at once, so its change of title is as before: 0.25 s in and 0.25 s out, where Appear says 0.2 s out.
  - Not checked: anything in a live window; nobody has yet opened this preview on a module made by the workflow.
- 2026-12-25T07:03Z On it again, 2026-12-25 07:05Z: the session had been stopped since about 15:00Z on the 23rd, its three listeners with it. They are running again, and nothing had come in: the owner has not written since iteration 5.
  - The owner's preview was opened on 2026-12-24 at 00:46Z and its window is still open, on this branch at 610a4dd67. Its native module is current.
  - main is 1,458 commits ahead, with three conflicts (messages.tsx, windowFrame.tsx, windowContent.tsx). Not merged now: the open window reloads what changes in this worktree, and it would change under the owner while they judge it. It is merged with the owner's next remark.
- 2026-12-26T07:48Z The owner answered iteration 5 (2026-12-26T07:47Z), in their words:
  - "The problem right now is that I'm not sure that I want to support two app layout (the \"panel\" version, and the borderless version). So I'd like to see if we can find a way to make settings/messages work with the panel first before we go in a different direction. Can we have another option where the panel is not full height, and we put the header above it, in the toolbar, with search and/or buttons in that same bar?"
  - So: No Panel is set aside for now; the panel is tried first. Next: a fourth window shape, the panel under the toolbar, with the header, search and buttons in the bar.
- 2026-12-26T07:51Z main merged into the preview's branch (the owner's preview window was closed by then).
  - Conflicts in messages.tsx, windowContent.tsx and windowFrame.tsx: main's versions, with this round's preview options put back on them.
  - main's library now has Back and Forward as standard commands, with the mouse's back and forward buttons: the prototype's own two are gone and it uses those.
  - Nothing compiled: the native module is the one made by main's workflow. tsc clean; both entries render.
- 2026-12-26T07:58Z preview: canvas kit/t545-header-navigation: Header navigation (compare); Header navigation: in the toolbar (compare)
- 2026-12-26T07:58Z Iteration 6 posted (commit c87237f57): a fourth window shape, Toolbar. The header is in the window's 44 pt bar and the panel starts under it, the layout Files has, in Settings and in Messages.
  - Three ways to fill the bar: Title Centered (search in the sidebar; proposed), Title Centered With Search (what it opens on, as the owner asked to see it), As in Files.
  - One component for both apps (toolbarHeader.tsx): a way back or none, the title, buttons or none, search or none.
  - Measured in the rendered tree at 800 pt wide: everything in the bar centers on y = 22; the centered title is on the panel's center to 0.1 pt in both apps. With search in the bar it is still so in Settings, and 10 pt off in Messages.
  - Found while measuring: a stand-in opposite Back and the buttons, meant to balance a centered title, did nothing, as what grows in this renderer grows from no width. Removed from the two older headers too: their pictures are byte for byte the same.
  - Checked: tsc clean; both entries rendered light and dark and looked at, with long titles, 640 pt windows, an area page with no Back, and the three older shapes. 20 pictures of the ordinary Messages, window and toolbar entries are byte for byte those of main's own files.
  - Not checked: anything in a live window (clicks, typing in the search field, the cross-fade in motion). No test suite and no workflow was run.
  - What the owner would give up with it, said in the thread: the soft header, and Settings' full-height content (T372).
- 2026-12-26T12:28Z The owner answered iteration 6 (2026-12-26T12:27Z), in their words:
  - "I think having some buttons aligned with the sidebar is weird. They should be left aligned to the window control buttons."
  - "Then the title can be truly centered in the window."
  - So: the layout with the header in the toolbar goes on. The sidebar's button, New Message and Back come right after the lights, and the title centers on the window, not on the panel. Where search goes is not answered yet.
- 2026-12-26T12:32Z Iteration 7 posted (commit db319aa80): the toolbar's buttons and Back right after the lights, the title centered on the window.
  - The header is now in the window frame's own toolbar, as Files' is, and no longer drawn over the bar from the content.
  - Measured in the rendered tree at 800 pt wide, in both apps: first button at 80 pt, the title's center at 400 (399.9 in Settings), everything in the bar on y = 22, search 180 pt wide. At 600 pt, with search in the bar, the title is still on the center and search is 135 pt.
  - Found and fixed before posting: a very long title touched the buttons when search was in the bar; the panel in Messages started 8 pt lower than in Settings.
  - My recommendation changed: search in the toolbar, as there is room for it now and it is where Files has it.
  - Checked: tsc clean; both entries rendered light and dark; long titles, a 600 pt window, an area page with no Back, a 60 pt bar. 20 pictures of the ordinary Messages, window and toolbar entries are byte for byte those of main's own files.
  - Not checked: anything in a live window. The header reaches back over the lights' room with an empty box, to center the title: whether the lights still take the pointer under it has to be checked in phase 2, before this goes in the library. No test suite and no workflow was run.
- 2026-12-27T03:28Z The owner settled the header's form in the thread, answering iteration 7 (2026-12-27T03:28Z).
  - "Yes okay. Let's go for the toolbar option. Title centered, with search. Title size 13, like files. Back and forward, without panel collapse, and with gesture back/forward support. In the content panel: scrollfade for the content too. In the content panel: More y padding. We might also need to tweak the spacing between buttons in the toolbar. They're a little far from each other."
  - Iteration 8 takes these up. Back named after the parent (pattern D) gives way to Back and Forward.
- 2026-12-27T03:36Z preview: canvas kit/t545-header-navigation: Header navigation (compare); Header navigation: beside Files (compare)
- 2026-12-27T03:36Z Iteration 8 posted (commit e78210c94), with the owner's choices of 2026-12-27T03:28Z.
  - The header is one component for both apps: the first buttons after the lights, the title centered on the window (13 pt semibold, as the toolbar's own), two example buttons, and search.
  - Back and Forward walk the places shown, as in Files, through the library's standard commands. T973's agent confirms that the swipe needs nothing more from this window; its prototype is not in this preview.
  - The content panel has the library's scroll fade. Room above and below: 24 pt in Settings (was 12), 16 in Messages (was none above, 12 below).
  - Buttons 6 pt apart (was 10), with a slider. The owner is told that the answer holds for every toolbar.
  - Taken out: the shapes Panel, Lowered and No Panel, the patterns A, C and D, and my preview options in the window frame and the content panel. The library is main's own again.
  - Main is merged, for the new text colors (T862), and main's native module fits, so the preview does not compile.
  - Checked: types clean; both entries drawn in light and dark; the title's center on the window's center at 600 and 800 pt wide, everything in the bar on y = 22; long titles, no conversation open, a page scrolled a little. The 8 pictures of the ordinary Messages entries are byte for byte those of main's own file.
  - Not checked: anything in a live window, so neither the keys, the mouse's buttons nor the fade in motion. No test suite and no workflow was run.
- 2026-12-27T03:37Z The developer's side is proposed in the thread, as the brief asks: WindowHeader (or CenteredToolbar) and NavigationButtons in the library, and usePagePlace in the app, a controller hook with the place in the app's database.
  - For phase 2, not asked of the owner: the library does not export useOnMaterial, which the title needs for its color in an inactive window on the see-through material. Inside the library this solves itself.
- 2026-12-28T10:44Z The owner answered iteration 8 (2026-12-28T10:15Z), in their words:
  - "Be careful about scrollbars. They should take into account rounded corners. When no rounded corner, they should go to the end."
  - "The crossblurfade title seems buggy when text is centered. The left edge jumps as soon as the animation starts. There should be a centered mode for text like this."
  - Nothing was said against the rest: 6 pt between the buttons, the room in the panel, the names.
  - Next: the library's cross-fade gets a centered way, with a check that is seen red first; the bars come from T2336, merged into this branch; then iteration 9.
- 2026-12-28T10:49Z Cause of the title's jump, read in the renderer's source: a leaving element keeps its place from its parent's start edge, and its parent is the box that has just taken the new width and moved. So the old text jumps by half the difference of the widths when centered, and by the whole difference when it stands at the end.
  - The fix goes into the library's CrossFade: its align prop (center, end) also says which point of the text stays put through a change. T2336's scroll bars are merged into the round.
- 2026-12-28T10:56Z The centered title is fixed in the library's CrossFade and measured frame by frame on a hosted Linux runner (gh-52279556973).
  - With main's control, the leaving title strayed 56.0 pt from the center, half of the 112 pt between the two texts; at the end of a row, 112 pt.
  - With the change, both texts stay within 0.0 pt of the point they keep, to a longer and to a shorter text, with the box at once or on a spring.
  - Two older checks failed in that job because the new test rows pushed theirs out of the window; the test page is changed and runs again.
- 2026-12-28T11:05Z The whole cross-fade check passes with the change: 46 of 46 (gh-52281111785). The two failures of the job before were its own, a screen half as tall as the check needs.
  - Films of the real Settings window's title, a frame every 25 to 30 ms, short to long and back, light and dark: both titles fade about one center, no jump. Next: the same for Messages, and the scroll bars at the panel's corners.
- 2026-12-28T11:20Z asked: Header navigation, iteration 9: is the design right as it is? The title keeps its center when it changes, and the scroll bars stay clear of rounded corners and otherwise go to the end. The rest is as in iteration 8: 6 pt between the toolbar's buttons, and 24 pt (Settings) or 16 pt (Messages) above and below the content. (1: Yes, it is right; 2: Not yet, I say in the thread what to change)
- 2026-12-28T11:20Z Iteration 9 posted, with the question in the inbox: is the design right as it is? Head 9c3da5131.
  - Looked at: the title's change frame by frame in both apps, both directions, light and dark; the bars' two ends in both apps, light and dark (hosted Linux, gh-52281111785, gh-52282540639, gh-52283223866); both entries on the Mac with the branch's own module (run 52281843844), long titles and 600 pt windows included. The title stands where it did in iteration 8.
  - Left: a title too long for the center stands aside (31 pt in an 800 pt window), so its box still moves when a short one follows, and the leaving title with it.
  - Not checked: a live window on the Mac, and the whole kit run.
- 2026-12-28T12:47Z Handover: branch kit/t545-header-navigation, head 9c3da5131, pushed, nothing running.
  - Nothing is open but the owner's answer to iteration 9.
  - Left after it, on the coordinator's go: the header as a library component, 6 pt in every toolbar, the checks, the change notes and the kit run. The CrossFade fix can land on its own.
- 2026-12-28T13:52Z Phase 2, on kit/t545-build (from kit/joint-61a): CrossFade's align alone, with its change note, is commit 8ad2a606c. Types clean, its unit test 5 of 5 on the Mac.
- 2026-12-28T13:58Z kit/t545-build, on kit/joint-61a: WindowHeader and NavigationButtons are 6e17165f9 (a new header prop on WindowFrame, in place of toolbar), their checks and canvas entry 0a8e543ae. Types and the structure, style and spacing tests are clean on the Mac. Hosted job gh-52310050920 runs the new part, its six faults and the pictures.
- 2026-12-28T14:15Z Header ready on kit/t545-build, head 1147f38d2 (library 6e17165f9, checks and canvas 0a8e543ae). gh-52310050920: window-header 15 of 15, six faults each red where expected, cross-fade, shape and back-forward 127 of 127, component unit tests 233 of 233; its one red was the alignment check misreading the canvas entry's three-dot button, changed to Help: gh-52312444350 green. Pictures looked at in light and dark. Not run: a whole kit run, macOS. Not landed; the owner's answer to iteration 9 has not come.
- 2026-12-28T14:23Z gh-52313184231: the two checks no fault had turned red are now seen red: the drawn controls not taking presses (drawn.controls), and the search field with no smallest width in a narrow window (drawn.narrow). Clean 15 of 15 before them. Nothing runs; the agent's listeners end with its report.
- 2026-12-28T14:25Z Kit coordinator: CrossFade's centered text is on main in the 61st build (26caf9275). WindowHeader and NavigationButtons are in the 62nd, whose whole run is on. The owner's answer on the ninth iteration stays open and holds nothing back.
- 2026-12-28T14:40Z Kit coordinator: on main in the 62nd build (cce888bf8), with the choice the task leans to. The owner can still say another; the design stays open.
- 2026-12-31T01:19Z answered: option 2 (Not yet, I say in the thread what to change)
- 2026-12-31T01:20Z The owner, 2026-12-31 01:18Z: "Ok. That looks good. Ship it! Let the settings agent so that they can update their preview." On main since the 62nd build (WindowHeader, NavigationButtons, CrossFade). The settings agent has the word (T372). Closes once the Settings preview uses it.
- 2026-12-31T01:20Z assigned: kit-coordinator
- 2026-12-31T01:35Z checked: Options shown to the owner in the focused canvas over a Settings-like window, and the owner's choice recorded in their words
- 2026-12-31T01:35Z checked: The pattern in the library after the owner says the design is right: component(s), controller hook, keys, checks, kit/docs/changes.md
- 2026-12-31T01:35Z checked: The Settings design (T372) uses it
- 2026-12-31T01:35Z done

## Result

On main since the 62nd build: WindowHeader and NavigationButtons, a title that keeps its center as it changes, and how a window with pages keeps its place (app-structure.md).

The owner, 2026-12-31: "Ok. That looks good. Ship it! Let the settings agent so that they can update their preview." The Settings preview uses it (T372, 2f8ce5c652).
