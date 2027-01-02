---
id: T2058
title: Cosmos — Compare browser layouts and switch profiles in the sidebar
status: in-progress
owner: apps-coordinator
area: apps
created: 2026-12-27
updated: 2027-01-02T11:23Z
waiting: the owner
parent: T503
preview: canvas kit/t2058-cosmos-2: Prototypes/Cosmos/Cosmos: Try it; Prototypes/Cosmos/Cosmos: Loading; Prototypes/Cosmos/Cosmos: Full screen, the sidebar hidden; Prototypes/Cosmos/Cosmos: The sidebar hidden; Prototypes/Cosmos/Cosmos: Tabs on top; Prototypes/Cosmos/Cosmos: Tabs on the left; Prototypes/Cosmos/Cosmos: The bookmarks menu; Prototypes/Cosmos/Cosmos: One profile; Prototypes/Cosmos/Cosmos: The palette; Prototypes/Cosmos/Cosmos: Many tabs
priority: high
---

## Goal

The owner, 27 December 2026

“Goal is Arc browser replacement + Chrome replacement.”

“Tabs on the left or on top.”

“URL bar or palette type launcher.”

“Profile support in left tab mode will be like arc where profile switching happens with a swipe on the sidebar.”

Compare the four combinations in one interactive window using sample pages. Keep basic navigation and profile changes independent of Kit’s live engine work. Try how a favorite can return to an open tab. Leave that behavior open for review.

## Thread

- 2026-12-27T13:07Z agent, iteration 1: Try the same window with left or top tabs and an address bar or command palette. Use the two switches inside Cosmos to keep your place. Choosing another canvas entry starts a fresh example.
  - From The outer islands, click Next story, then another tab, then the Journal Favorite. It should return to A winter crossing. Click the site name in Palette mode to find Return to Favorite Home, or close the tab and choose Journal again.
  - Swipe across the sidebar to switch between Personal and Studio. The arrows and profile menu work as alternatives. Swipe timing is experimental. Everything here uses local sample pages.
  - your turn: Which combination would you start with? What feels awkward when returning to a Favorite or switching profiles?
- 2027-01-01T20:52Z owner: - Let's use the standard tab control that we've standardized since.
  - We won't provide left/top and address/palette toggles in the app. These will be during onboarding and then in settings. You can use in-canvas controls to allow switching.
  - Top will have address, and left will have palette, these are not two different choices.
  - In left mode, display the URL pill in the sidebar, the content needs to be full height.
  - Check ardia for reference of how this whole things should work.
- 2027-01-01T20:53Z agent, state: Seen, all five points. The next version follows them: top tabs with the address, left tabs with the palette, the standard tabs, and a page of full height.
- 2027-01-01T21:26Z agent, iteration 2: Does this second design of Cosmos feel right in both layouts?
  - It follows what you wrote here and about pinned tabs and bookmarks. In Open Preview, start with “Cosmos: Try it”. You switch between the two layouts with the canvas’s own control “tabs”, outside the browser’s window. The page, the tabs and their history stay.
  - Try this on the left:
  - Press the address in the sidebar. The palette opens with the whole address selected. Command-T opens it empty, for a new tab.
  - Press Journal, one of the pinned tabs at the top, then the button Next story in the page. Journal stays selected, as it is the tab. Close it with Command-W and press it again: it starts from its saved page. The house beside the address goes back to the saved page without closing. A bookmark does all of this too.
  - Swipe with two fingers across the sidebar to change from the profile Personal to Studio. The two names at the bottom of the sidebar do the same.
  - Then switch to the top. The pinned tabs are small icons before the others. Bookmarks are a bar with a menu for each folder, and a press on one opens a new tab.
  - Three choices:
  - Should the sidebar be able to hide? In Ardia, Command-S hides it, and it comes back when the pointer touches the window’s edge. I left it out, as we avoid things that appear only under the pointer. I’d leave it out of the first version.
  - Should the bookmarks bar at the top show from the start? Shift-Command-B hides it. I’d show it: without it, bookmarks are out of sight in this layout.
  - Which layout should a new person start with? I’d preselect the left one at first setup, with the top one beside it, as the left one is what sets Cosmos apart from Chrome.
  - One thing I’m not sure about: a bookmark whose page is open, but not in front, looks like one that is closed. Should it have a small mark?
  - The pages are made up. Downloads and two pages side by side are not in this design yet.
- 2027-01-02T10:01Z owner: Yes we're much closer to something now.
  - In both modes, let's make sure to hide the profiles if there's only one. In left mode, icons are enough.
  - I don't think we should mix control sizes so much. Let's try with all topbar controls in large size to match the tab bar.
  - Also, no dedicated bookmarks bar. Let's have a button on the same row as the URL bar that opens a menu with the bookmarks (and bookmark folders with submenus).
- 2027-01-02T10:03Z agent, state: Good to hear. I’m changing: profiles only show when there are two or more, as icons on the left; all controls in the top bar in the large size, like the tabs; and a bookmarks button beside the address with a menu and submenus, in place of the bar.
- 2027-01-02T10:08Z agent, iteration 3: All three are in. Is this the top bar you had in mind?
  - Every control in the top bar is large now, like the tabs. On the left I did the same: Back, Reload, the address and the buttons are one height.
  - The bookmarks bar is gone. The last button beside the address opens a menu with your bookmarks; each folder opens as a submenu.
  - That button also took over “Bookmark This Page”, as the menu’s first row. Otherwise two nearly equal signs would stand side by side. It is one press more than before; Command-D still does it at once.
  - With one profile nothing shows that there are profiles. With two, the left shows icons only, and the top keeps the name.
  - In “Try it”, the canvas’s controls switch between top and left, and between two profiles and one.
  - From before, unless you say otherwise: the sidebar can’t be hidden yet, and first setup preselects tabs on the left.
- 2027-01-02T10:16Z owner: Yes much better.
  - We're pretty close to a version we can ship.
  - Small detail: we can't use pin for bookmark and bookmark for bookmarks, it's too confusing which does what. One needs to be a clear action to bookmark/unbookmark, and the other is more like a library kind of icon.
  - Also for the app itself: we need a url resolver so that typing google.com is enough to go to https://google.com, and also default to a search engine when it's not a domain (let's do Google for now).
  - Let's also make sure we support the standard tab shortcuts:
  - In top mode: CMD+Shift+left/right for tabs, CMD+Shift+up/down for profiles.
  - In left mode: CMD+Shift+up/down for tabs, CMD+Shift+left/right for profiles
  - I haven't decided yet if shift or alt is the right modifier for this. Do some research of other browsers and other apps with tabs (terminals). And then we'll decide a common pattern that will apply in all rouge apps.
  - We also need a spinner on the loading tabs. And maybe a cool light animation on the url bar like ardia does.
- 2027-01-02T10:18Z agent, state: Good. I’m drawing: one button that only adds or removes the bookmark, another that opens the library; a spinner on loading tabs; and a light on the address while a page loads. Typing an address or a search comes with it. The shortcuts I’m looking up first, in browsers and terminals, and come back with one proposal for all our apps.
- 2027-01-02T10:32Z agent, iteration 4: All of it is drawn; press Reload in Try it to see a page load.
  - Bookmarks: the bookmark button only adds or removes this page. The library button opens your bookmarks. Pinning is in the palette and on its shortcut now.
  - Loading: a spinner on the tab, and a light that runs along the address. The engine does not say how far a page is, so the light is a guess, as in most browsers.
  - Typing: google.com opens, other words search with Google. In the sample both show a stand-in page; the real app is getting the same.
  - Shortcuts: I propose Option, not Shift.
  - Command-Shift with arrows selects text in every field, so it would do two things in a browser.
  - Chrome, Brave, Firefox, VS Code and Zed use Command-Option with arrows for tabs. Arc is reported to use up and down for tabs and left and right for spaces, as you describe.
  - The arrows turn with the layout as you asked, and you can try that in the sample. In a text field they don’t work yet; that needs a change in our fields.
  - Command-Shift-[ and ] and Control-Tab also change tabs, in both layouts.
  - Three questions:
  - 1. Option for all our apps?
  - 2. Terminal changes tabs with Command-Shift-left and right since yesterday, as you asked. Should it move to Option too? I would say yes.
  - 3. Command-9: the last tab, as in most browsers, or the ninth? I would say the last.
- 2027-01-02T10:46Z owner: Combine bookmark and library as combined button.
  - For left mode, remove the home button and put a sidebar collapse button instead.
  - Left mode also doesn't need a bookmark button.
- 2027-01-02T10:48Z agent, state: On it: one joined button for bookmark and library, and on the left a button that hides the sidebar, without home and bookmark.
- 2027-01-02T10:55Z agent, iteration 5: Bookmark and library are one joined button now. On the left, home and bookmark are gone, and a button hides the sidebar.
  - With the sidebar hidden, the page has the whole window. Move the pointer to the left edge and the sidebar comes back over the page, with the window’s buttons. Press its button there to keep it open.
  - The palette has Show Sidebar too, for the keyboard.
  - On the left, a page is now bookmarked with ⌘D or from the palette.
  - Is this right? The three questions about the tab shortcuts from the last round are still open.
- 2027-01-02T10:58Z owner: The bookmark icon shouldn't stay enabled. The icon already changes to indicate the change of state.
  - And let's use CMD+S to toggle the sidebar.
  - Also one detail: when in fullscreen mode (not just maximize, but actuall full screen), the window without sidebar should not show the border around itself.
- 2027-01-02T10:58Z owner: Yellow loading bar is cool.
- 2027-01-02T10:59Z owner: But a little buggy. Watch the animation frame by frame to see how the highlight doesn't go all the way down.
- 2027-01-02T11:00Z agent, state: On it: the bookmark button without its darker state, ⌘S for the sidebar, no border in full screen, and the loading light. I’m going through that one frame by frame.
- 2027-01-02T11:11Z agent, iteration 6: All four are done. Is it right now?
  - The bookmark button is no longer darker on a bookmarked page. Only its icon changes.
  - ⌘S shows and hides the sidebar. That is for Cosmos only; the other apps keep their keys.
  - In full screen with the sidebar hidden, the page goes to the very edge of the screen, with no border and no round corners. In Try it, choose left tabs and the switch isFullScreen.
  - You were right about the light: it went behind the yellow line at the bottom, and it was cut off where the yellow ended. Now it goes over the line and across the whole address. I checked it frame by frame.
- 2027-01-02T11:17Z owner: The floating sidebar is good, but the animation to hide the sidebar shouldn't show it transforming into the floating sidebar. These are two different things.
  - Grouped buttons shouldn't show separators when pressed (around the pressed button). This must be a core Kit issue.
  - In top mode, try using the non white style on the new tab + previous/next + reload + bookmark controls. That way the selected tab or pinned tab in white stands out more.
- 2027-01-02T11:19Z agent, state: On it: the sidebar hides as what it is, without turning into the floating one; the bar’s buttons without white; and the lines beside a pressed button.
- 2027-01-02T11:23Z agent, iteration 7: The sidebar now slides out as it is, together with the page. The floating one only appears at the left edge, and it leaves as a floating one.
  - In top mode, the buttons for new tab, back, forward, reload, home and bookmarks are gray now. Only the selected tab or pinned tab is white. I prefer it this way too.
  - The lines beside a pressed button: you’re right, that belongs to the shared buttons. It is a task for Kit now (T3249), so you will still see them here until that is repaired.
  - Is this right? The three questions about the tab shortcuts are still open.

## Done when

- [x] Show both tab positions with either address control, preserving the page, tabs and history as the layout changes.
- [ ] Try profile switching with a sidebar swipe and an accessible alternative. Make the effects on Favorites and open tabs visible.
- [ ] Review the layout and the example interactions with the owner in Open Preview. Record what to carry forward.

## Log

- 2026-12-27T12:53Z started: Comparing a single window with four starting layouts and generated pages. I will check which gestures the current sidebar can receive.
- 2026-12-27T12:55Z Kit supplies horizontal scrolling and pointer tracking. It reports the scroll offset without a separate gesture end or cancellation event for a trackpad. I will try a paging sidebar, with named profiles and arrows as alternatives.
- 2026-12-27T12:55Z T2061 asks Kit for sidebar paging with gesture cancellation and separate page history navigation. Keep profile switching available by keyboard and pointer too.
- 2026-12-27T12:59Z The sample keeps Personal and Studio separate. Each tab owns its history. A Favorite remembers a home and an optional tab. Following another story keeps that link, while closing the tab clears the link and keeps the home.
  - I am trying both a field and a searchable palette over the same example journal.
- 2026-12-27T13:03Z The four starting layouts now draw in both themes. Address shows the path in place. Palette opens from the host and shows the current path and, if different, the saved Favorite home.
  - A second set of drawings shows Studio, a Favorite after following a link, the open palette and fourteen tabs. I am checking how drafts and palette choices reset across profiles.
- 2026-12-27T13:05Z The address draft and the palette now belong to one profile, tab and history entry. Switching discards both together. Enter ignores an absent result. The top Favorites menu stays in place while the tabs scroll.
  - Scoped types and sixteen offscreen drawings completed. The four layouts share one tab and history model. Live pointer, keyboard and trackpad behavior remain for design review, including the pause used to approximate the end of a swipe until T2061.
- 2026-12-27T13:05Z checked: Show both tab positions with either address control, preserving the page, tabs and history as the layout changes.
- 2026-12-27T13:06Z The palette listed Letters twice as both an open tab and a Favorite. I combined those actions, labelled which shortcut takes you to an open tab, and added Return to Favorite Home for a detour.
- 2026-12-27T13:07Z preview: canvas kit/t2058-cosmos: Apps/Cosmos/Left Tabs and Command Palette; Apps/Cosmos/Top Tabs and Address Bar; Apps/Cosmos/Left Tabs and Address Bar; Apps/Cosmos/Top Tabs and Command Palette
- 2026-12-27T13:07Z I reviewed the four layouts and the examples of Studio, the saved and live pages, the palette and fourteen tabs. The updated palette now has a single Letters result. Its Favorite Home action goes to the saved address and leaves the detour in Back history.
  - Scoped types and both sets of light and dark drawings passed at c96a871e2. The sidebar estimates the end of a swipe after a 150 ms pause. The gesture, keyboard and a live engine still need separate checks.
- 2026-12-27T13:07Z blocked: Waiting for the owner to review the first Cosmos window in Open Preview.
- 2026-12-27T13:17Z Branding offered the cobalt Cosmos icon from T1663 as a candidate. The app icon remains open.
  - After the window design is approved, coordinate 2× light and dark captures with Branding and Kit using the chosen layouts and sample pages. Those captures are separate from the runnable build in T1959.
- 2026-12-27T15:39Z The T2112 packaging trial found that the sample folder needs a workspace manifest and corresponding lock entries before installation. Add them when moving the selected UI into the app. The current preview is unchanged.
- 2026-12-27T17:31Z T2147 used a recording host with the draft WebView. The four layout choices kept the same page without duplicate navigation when the first address remained fixed. Keeping separate tabs alive still needs Kit.
  - Kit T2061 now has the sidebar example. Its swipe should follow the fingers and finish or return like the page gesture under review in T973. The current preview still uses the experimental pause and remains unchanged.
- 2026-12-27T22:02Z The T2216 manifest patch worked with both Cosmos samples. Recheck the dependencies when adding the live web view, persisted profiles and the launch entry. No change to either preview.
- 2026-12-28T02:17Z Apply the first-click rule to both ways to remove a Favorite, the toolbar star and a custom palette result (T2281). Check that clicking a tab switches to it. Kit T2239 covers a click inside the page. No change to the active preview.
- 2026-12-28T02:51Z assigned: apps-coordinator
- 2026-12-29T03:42Z Branding shared Ardia as a reference. Its demo keeps the page visible and points to one tab to try. For a Cosmos walkthrough, start on A winter crossing and change the tab position or open the palette in that same window so the reader can see the article stay put.
  - This is a suggestion for showing the existing preview. The layout and Favorite behavior remain open.
- 2026-12-30T11:10Z In the installed Cosmos trial on both processors, losing the network showed the browser engine’s own error page. Review how Cosmos should explain that failure and let the person try again in the next design round. T503 and T2777 cover keeping the address available to correct. This does not hold image 33 or change the current preview.
- 2026-12-31T07:05Z blocked: Which combination would you want when you first open the Cosmos browser? Choose tabs above the page or down the side. Should the address bar stay visible, or appear when you click the site name?
- 2026-12-31T22:31Z priority: high
- 2027-01-01T20:53Z Settled by the owner in the thread, 2027-01-01, in the owner's words:
  - “Let's use the standard tab control that we've standardized since.”
  - “We won't provide left/top and address/palette toggles in the app. These will be during onboarding and then in settings. You can use in-canvas controls to allow switching.”
  - “Top will have address, and left will have palette, these are not two different choices.”
  - “In left mode, display the URL pill in the sidebar, the content needs to be full height.”
  - “Check ardia for reference of how this whole things should work.”
- 2027-01-01T20:53Z Started the second design on branch kit/t2058-cosmos-2. First the standard tabs and Ardia.
- 2027-01-01T20:56Z started
- 2027-01-01T20:56Z The second design is being made on today's main (kit/t2058-cosmos-2): two layouts, the standard tabs, the address as a pill in the sidebar, a page of full height. The two layouts are recorded as D581, which replaces D555.
- 2027-01-01T20:56Z unblocked
- 2027-01-01T21:05Z Built the second design on kit/t2058-cosmos-2: two layouts, pinned tabs and bookmarks as decided in T2064. Stills drawn in light and dark; style, structure and motion tests pass. Next: one hosted run with real keys and presses.
- 2027-01-01T21:24Z Second design ready on kit/t2058-cosmos-2 at cb96686a7e. Driven with real keys and presses on hosted runners: back and forward, layout switch keeps history, palette, profiles by keys, press and swipe, pinned tab and bookmark closed and opened again. Types, style and prototype tests pass; stills drawn in light and dark.
- 2027-01-01T21:26Z preview: canvas kit/t2058-cosmos-2: Prototypes/Cosmos/Cosmos: Try it; Prototypes/Cosmos/Cosmos: Tabs on the left; Prototypes/Cosmos/Cosmos: Tabs on top; Prototypes/Cosmos/Cosmos: The palette; Prototypes/Cosmos/Cosmos: Many tabs
- 2027-01-01T21:26Z The second design was looked at by the coordinator: every entry in pictures at double size, and the runs with real keys, presses and swipes on Linux (gh-53200182333, gh-53200610575, gh-53201438531, gh-53201681710). Repaired after that: letters such as g and p were cut off in the palette, the address and the cards.
  - Not tried: a swipe on a Mac, and how the swipe looks while it moves.
  - What the library lacks for this design goes to Kit once the owner has seen it: a pinned tab with only a picture, window buttons in a sidebar, and a sidebar that swipes between pages (T2061).
- 2027-01-02T10:03Z The owner, 2027-01-02T10:01Z: “Yes we're much closer to something now. In both modes, let's make sure to hide the profiles if there's only one. In left mode, icons are enough. I don't think we should mix control sizes so much. Let's try with all topbar controls in large size to match the tab bar. Also, no dedicated bookmarks bar. Let's have a button on the same row as the URL bar that opens a menu with the bookmarks (and bookmark folders with submenus).”
  - Not answered, so my proposals stand for now: the sidebar does not hide, and first setup preselects the left layout.
- 2027-01-02T10:08Z preview: canvas kit/t2058-cosmos-2: Prototypes/Cosmos/Cosmos: Try it; Prototypes/Cosmos/Cosmos: The bookmarks menu; Prototypes/Cosmos/Cosmos: One profile; Prototypes/Cosmos/Cosmos: Tabs on top; Prototypes/Cosmos/Cosmos: Tabs on the left; Prototypes/Cosmos/Cosmos: The palette; Prototypes/Cosmos/Cosmos: Many tabs
- 2027-01-02T10:08Z Third design on kit/t2058-cosmos-2 at e8da71dd16: bookmarks in a menu with submenus, controls of one size in both layouts, profiles hidden when there is one. Types pass; pictures looked at, light and dark. Not pressed through by an agent.
- 2027-01-02T10:18Z The owner, 2027-01-02T10:16Z: “Yes much better. We're pretty close to a version we can ship.
  - Small detail: we can't use pin for bookmark and bookmark for bookmarks, it's too confusing which does what. One needs to be a clear action to bookmark/unbookmark, and the other is more like a library kind of icon.
  - Also for the app itself: we need a url resolver so that typing google.com is enough to go to https://google.com, and also default to a search engine when it's not a domain (let's do Google for now).
  - Let's also make sure we support the standard tab shortcuts: In top mode: CMD+Shift+left/right for tabs, CMD+Shift+up/down for profiles. In left mode: CMD+Shift+up/down for tabs, CMD+Shift+left/right for profiles.
  - I haven't decided yet if shift or alt is the right modifier for this. Do some research of other browsers and other apps with tabs (terminals). And then we'll decide a common pattern that will apply in all rouge apps.
  - We also need a spinner on the loading tabs. And maybe a cool light animation on the url bar like ardia does.”
- 2027-01-02T10:32Z preview: canvas kit/t2058-cosmos-2: Prototypes/Cosmos/Cosmos: Try it; Prototypes/Cosmos/Cosmos: Loading; Prototypes/Cosmos/Cosmos: The bookmarks menu; Prototypes/Cosmos/Cosmos: One profile; Prototypes/Cosmos/Cosmos: Tabs on top; Prototypes/Cosmos/Cosmos: Tabs on the left; Prototypes/Cosmos/Cosmos: The palette; Prototypes/Cosmos/Cosmos: Many tabs
- 2027-01-02T10:32Z Fourth design pushed on kit/t2058-cosmos-2: bookmark and library buttons, spinners and the address's light while loading, typed addresses and searches in the sample, arrows that turn with the layout.
  - Checked: types, the sidebar's 11 tests, pictures of every entry, a film of a page loading.
  - Not checked: the new shortcuts and typing in a real window.
  - The library's sidebar row has a new field, isLoading, that goes to Kit with the design.
- 2027-01-02T10:48Z The owner, 2027-01-02T10:46Z: “Combine bookmark and library as combined button. For left mode, remove the home button and put a sidebar collapse button instead. Left mode also doesn't need a bookmark button.”
  - The three questions about the tab keys are not answered yet.
- 2027-01-02T10:54Z preview: canvas kit/t2058-cosmos-2: Prototypes/Cosmos/Cosmos: Try it; Prototypes/Cosmos/Cosmos: Tabs on the left; Prototypes/Cosmos/Cosmos: The sidebar hidden; Prototypes/Cosmos/Cosmos: Tabs on top; Prototypes/Cosmos/Cosmos: The bookmarks menu; Prototypes/Cosmos/Cosmos: Loading; Prototypes/Cosmos/Cosmos: One profile; Prototypes/Cosmos/Cosmos: The palette; Prototypes/Cosmos/Cosmos: Many tabs
- 2027-01-02T10:55Z Round 5 is with the owner (607e5aae4a): bookmark and library joined, and on the left a button that hides the sidebar.
  - All nine entries drawn and looked at, in light and dark. Hiding was filmed: the first film showed the sidebar staying under the pointer after its button was pressed, and see-through on its way. Both are repaired and filmed again.
  - Not tried in a real window: the sidebar coming back at the left edge.
- 2027-01-02T11:00Z The owner, 2027-01-02 10:58Z, on iteration 5: "The bookmark icon shouldn't stay enabled. The icon already changes to indicate the change of state."
  - "And let's use CMD+S to toggle the sidebar."
  - "Also one detail: when in fullscreen mode (not just maximize, but actuall full screen), the window without sidebar should not show the border around itself."
  - "Yellow loading bar is cool." And at 10:59Z: "But a little buggy. Watch the animation frame by frame to see how the highlight doesn't go all the way down."
- 2027-01-02T11:11Z preview: canvas kit/t2058-cosmos-2: Prototypes/Cosmos/Cosmos: Try it; Prototypes/Cosmos/Cosmos: Loading; Prototypes/Cosmos/Cosmos: Full screen, the sidebar hidden; Prototypes/Cosmos/Cosmos: The sidebar hidden; Prototypes/Cosmos/Cosmos: Tabs on top; Prototypes/Cosmos/Cosmos: Tabs on the left; Prototypes/Cosmos/Cosmos: The bookmarks menu; Prototypes/Cosmos/Cosmos: One profile; Prototypes/Cosmos/Cosmos: The palette; Prototypes/Cosmos/Cosmos: Many tabs
- 2027-01-02T11:11Z Round 6 is with the owner: the light goes over the whole address and its lower line, Command-S for the sidebar, no border in full screen with the sidebar hidden, and a bookmark button that is not drawn as on.
  - All ten entries drawn and looked at in light and dark. The light was filmed over 2.5 seconds and looked at frame by frame, and hiding the sidebar was filmed again.
  - Not tried: the keys, and the change between window and full screen, in a real window.
  - The branch is from before the shared sidebar command on main. It takes main once the design is right.
- 2027-01-02T11:19Z The owner, 2027-01-02 11:17Z, on iteration 6: "The floating sidebar is good, but the animation to hide the sidebar shouldn't show it transforming into the floating sidebar. These are two different things."
  - "Grouped buttons shouldn't show separators when pressed (around the pressed button). This must be a core Kit issue."
  - "In top mode, try using the non white style on the new tab + previous/next + reload + bookmark controls. That way the selected tab or pinned tab in white stands out more."
- 2027-01-02T11:23Z Round 7 is with the owner: the sidebar hides as itself, and the bar's buttons are gray in top mode. Filmed and drawn, looked at in light and dark.
  - The lines beside a pressed button are a task of Kit (T3249).
  - The gray buttons are a trial that reaches into the library (material-context.ts). If the owner keeps them, Kit is asked for a proper way for a bar to say so.
