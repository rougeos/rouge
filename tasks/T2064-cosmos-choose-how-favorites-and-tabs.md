---
id: T2064
title: Cosmos — Choose how Favorites and tabs work together
status: done
owner: apps-coordinator
area: apps
created: 2026-12-27
updated: 2027-01-01T20:57Z
parent: T503
preview: canvas kit/t2189-favorites: Apps/Cosmos/Shortcut to a live tab; Apps/Cosmos/One persistent item; Apps/Cosmos/Ordinary bookmark
priority: high
---

## Goal

The owner, 27 December 2026

“Easels for example we won't need, but the fact that favorites and tabs interact more closely than in Chrome might be something we want.”

Use T2059 to help choose which browser workflows to keep. Give people a way to mark individual features for the next design round. A choice in a local worksheet remains a draft until the owner gives it to us.

## Choice

How should a Favorite work with open tabs in the Cosmos browser?

You suggested that Favorites and tabs could work more closely together. Use this task’s Open Preview button to compare three options.

Imagine you saved the Journal front page, followed a link to “A winter crossing” and switched tabs. Click Journal in each example. Then close the article and click Journal again.

Closing the article never removes the Favorite. In the first two examples, the house button beside the address takes you to the front page while the article is open.

1. Keep Journal and the article’s tab separate. Click Journal to bring that tab forward. After you close the tab, Journal opens the front page.
2. One persistent item shows the article title under Journal, with no separate tab. Click Journal to resume the article. After you close it, Journal stays and opens the front page next time.
3. Ordinary bookmark opens the front page in a new tab every time. The article keeps its own tab, but repeated clicks add tabs.

Lean: 1

## Answer

- 2027-01-01T20:55Z wrote: Wrote feedback.

## Thread

- 2026-12-31T00:26Z agent: Consolidated the 3-way preview from T2189 onto this card (Open Preview above):
  - Choose Journal under Favorites in the sidebar of each example (A winter crossing is open in the background).
  - Compare: Shortcut brings its tab forward; One persistent item shows the article inside Journal; Ordinary bookmark opens The outer islands in a fresh tab.
  - Try closing the article with × and choosing Journal again, and switching to Top tabs.
- 2026-12-31T07:05Z agent: How should a Favorite work with open tabs? Use Open Preview on this task to compare all three options. Choose Journal with the article open, then close the article and choose Journal again.
- 2027-01-01T20:55Z owner: - The wording needs to be different: the pinned tabs are the little cards at the top of left mode.
  - Bookmarks are the full bookmark tree.
  - We might expose this as a setting, but by default: in left mode, I want bookmarks and pinned tabs to behave as persistent items. Whereas in top mode the pinned tabs behave as persistent items and the bookarmks behave as ordinary bookmarks.
- 2027-01-01T20:56Z agent, state: Seen. Pinned tabs and bookmarks go into the next version of the Cosmos design (T2058), with your words and your defaults for each layout.

## Done when

- [x] Offer a short comparison of what happens to a Favorite after browsing, closing and reopening it. Keep the choice independent of tab placement.
- [x] Record the owner’s choice or a requested comparison and update the browser plan.

## Log

- 2026-12-27T12:59Z started: Compare a saved address, a living tab and a shortcut that returns to its tab while it is open. Include an offline way to mark choices without changing any settings.
- 2026-12-27T13:01Z Arc’s saved tab can have both an original address and a different live page. The first Cosmos example keeps that distinction. Closing a live tab and removing a Favorite are separate actions.
  - Preparing an offline worksheet for individual features, including profile sharing, Peek and tab cleanup. No choice is preselected.
- 2026-12-27T13:09Z The study compares a shortcut that finds its live tab, a single persistent item and a bookmark. The local worksheet has 46 individual choices. It includes the six Favorite questions first, then Spaces, tabs, site tools and migration.
  - Checked the form labels, local links and JavaScript syntax. The form sends nothing. The owner can copy any subset of choices into a reply.
- 2026-12-27T13:09Z checked: Offer a short comparison of what happens to a Favorite after browsing, closing and reopening it. Keep the choice independent of tab placement.
- 2026-12-27T13:09Z asked: When you choose Journal after following a link, should you return to the article or open the saved front page? Try T2058 in Open Preview. Close the article and choose Journal again. All three versions keep the saved address until you remove it. The Arc and Chrome study is in specs/cosmos-comparison.md. You can add any other features you want from the worksheet to your reply. (1: Resume the article in its open tab. Keep a separate shortcut that opens the front page after Close.; 2: Use one persistent item for both the Favorite and its tab. Closing the page leaves that item in place.; 3: Always open the saved front page like a bookmark. Keep the article independent.)
- 2026-12-27T13:14Z The worksheet logic preserved all four kinds of choice while filtering, including when no row matched. Its reply kept all four marked items. Checked without opening a window or touching the clipboard.
- 2026-12-27T20:30Z Open Preview in T2189 to compare these three choices in order. Choose Journal under Favorites in the sidebar.
  - Each example starts with A winter crossing open in the background. The T2058 layout preview stays available separately.
- 2026-12-27T20:32Z The expanded offline worksheet combines 46 feature choices with the three designs before and after choosing Journal. It also shows the top strip.
  - Checked all nine views, links and reply logic with sample controls. Looking at an example leaves the preference undecided. A filter that hides everything keeps the draft intact.
- 2026-12-27T20:56Z Bringing the four T2058 layouts and the other sample profile into the same local worksheet as T2189. Comparing a layout leaves both preferences open. The two live previews and the choice on the board remain unchanged.
- 2026-12-27T20:58Z The offline comparison now puts the four T2058 layouts alongside all three T2189 Favorites examples. The owner can choose a starting layout separately or leave either setting undecided.
  - Checked 38 image references, 15 local links and 36 combinations of layout and Favorite views. Filtering all 46 rows out of sight kept the draft. This used local sample controls, with no window or clipboard access.
- 2026-12-27T20:59Z The 48 choices now include showing browser commands alone and copying an address without known tracking parameters. Both have separate entries from general palette search and copying several links.
  - The Mac release notes describe the actions filter. Only an independent comparison connects TypeTravel to an empty command bar and Tab. The study marks that uncertainty. All 48 choices appeared in the local sample reply.
- 2026-12-27T22:23Z T2230 adds a five-item move to the study. A URL can stand for two different histories or the same chart in two folders. The proposal keeps the available names and paths, with a choice of destination profile. Both import choices remain optional.
- 2026-12-27T22:40Z Two old Arc guides now redirect to the shutdown page. Replaced those links with walkthroughs of Favorites and sidebar swipes. The Journal example separates two choices. A Favorite can resume an article whether or not a link to another site opens in Peek.
- 2026-12-27T22:43Z The offline copy now has Save draft and Open draft. Save a partial shortlist, then open the JSON file from the review to continue. Browsing the examples leaves your choices alone. Copy reply prepares the text for this task. Nothing is submitted automatically.
- 2026-12-27T23:50Z T2248 reopened the saved shortlist in a fresh Chromium profile. All 51 fields matched, including unanswered ones. Declining replacement protected an edit. Each example can be tried without selecting a preference.
  - The check used generated answers. The choice of layout, Favorites and features remains open.
- 2026-12-31T00:26Z preview: canvas kit/t2189-favorites: Apps/Cosmos/Shortcut to a live tab; Apps/Cosmos/One persistent item; Apps/Cosmos/Ordinary bookmark
- 2026-12-31T07:05Z reworded: How should a Favorite work with open tabs in the Cosmos browser? You suggested that Favorites and tabs could work more closely together. Use this task’s Open Preview button to compare three options. Imagine you saved the Journal front page, followed a link to “A winter crossing” and switched tabs. Click Journal in each example. Then close the article and click Journal again. Closing the article never removes the Favorite. In the first two examples, the house button beside the address takes you to the front page while the article is open. (1: Keep Journal and the article’s tab separate. Click Journal to bring that tab forward. After you close the tab, Journal opens the front page.; 2: One persistent item shows the article title under Journal, with no separate tab. Click Journal to resume the article. After you close it, Journal stays and opens the front page next time.; 3: Ordinary bookmark opens the front page in a new tab every time. The article keeps its own tab, but repeated clicks add tabs.)
- 2026-12-31T22:31Z priority: high
- 2027-01-01T20:55Z answered: Wrote feedback.
- 2027-01-01T20:56Z Settled by the owner in the thread, 2027-01-01, in the owner's words:
  - “The wording needs to be different: the pinned tabs are the little cards at the top of left mode.”
  - “Bookmarks are the full bookmark tree.”
  - “We might expose this as a setting, but by default: in left mode, I want bookmarks and pinned tabs to behave as persistent items. Whereas in top mode the pinned tabs behave as persistent items and the bookmarks behave as ordinary bookmarks.”
  - It is recorded as D582 and built into the second design of T2058, where the owner can try it.
- 2027-01-01T20:57Z checked: Record the owner’s choice or a requested comparison and update the browser plan.
- 2027-01-01T20:57Z done

## Result

The owner chose by layout: pinned tabs are always one lasting item; bookmarks are too with tabs on the left, and ordinary with tabs on top (D582). It is built into the second design of Cosmos, T2058.
