---
id: T2184
title: Web view — Tell the browser when a site question has expired
status: done
owner: kit-coordinator
area: kit
created: 2026-12-27
updated: 2026-12-28T04:59Z
parent: T503
---

## Goal

Cosmos needs to know whether a question is still pending when a person returns to a tab. In the T2183 example Personal and Studio both show Last light in tab 2 at the same address. Personal asks a question just as the person swipes to Studio.

While Personal is hidden, the site withdraws its request and asks the same question again. Or a new document loads at the same address. A press that began on the previous question should never answer its replacement. Compare a pending navigation that stops with one that commits.

The T2054 draft already gives questions numbers and associates them with a page. Please describe the behavior at the component interface for the browser. This is a design request only. The current engine run can continue unchanged.

## Done when

- [x] Specify what Cosmos can observe on withdrawal, a new document at the same address, a stopped navigation and closure. Explain how to distinguish an identical replacement and handle a late or repeated press.
- [x] Tell Apps what the proposed interface provides for a hidden page, including which request is shown if more than one is pending. Separate the proposal from what is running today.

## Log

- 2026-12-27T20:08Z Two profiles in the T2058 sample at c96a871e2. In Personal select the pinned Last light. Studio already has Last light selected, linked to its Photos Favorite. Both are tab 2 with the same title and address.
  - 1. Personal asks to use the camera. Start a swipe to Studio, then reverse it. Personal stays selected. The gesture answers nothing.
  - 2. Complete the swipe. Studio can ask the same question. A Personal press still in flight must never count for Studio. The top layout reaches the same case through the profile menu.
  - 3. While Personal is hidden, withdraw its request and immediately ask again. On returning, only the new question is current. A late press on the old one should report that it did not count.
  - 4. Repeat with a reload at the same address and with a pending link stopped before commit. A new document ends the old question. If the original document is still there, consult its current state. Closing the tab and opening the Favorite anew must leave the old press retired.
- 2026-12-27T22:33Z To add to the list, from T2228: what `page.keep()` keeps, and that a committed place comes back once, in its own profile, after the app has ended. A record whose profile is missing or another opens nothing; one that is only too old opens its address in its own profile and says so. What finishes after Close counts for nothing.
- 2026-12-28T01:12Z Noted from the apps' coordinator (2026-12-28), as an acceptance case for a page's life apart from its view: two views at one address with different drafts typed; taking the first away and making it again gives a new document with an empty draft and no way back, while the other keeps its document, its draft and its history.
- 2026-12-28T04:48Z Answered as a proposal, on main (81c1cd84f): kit/docs/proposals/web-view-component.md, section 2.4.
  - Each asking has a number of its own, never used twice; each committed document has one too. An identical replacement is told apart by its number.
  - Only a committed document ends the old one's questions. A load that is stopped ends none.
  - An answer says whether it counted. A second press, or one that is late, changes nothing and says so.
  - A hidden page's question waits. The one that has waited longest is shown, one at a time.
  - Nothing of it is built: today every question is refused. What needs a trial in the engine is listed there.
- 2026-12-28T04:48Z checked: Specify what Cosmos can observe on withdrawal, a new document at the same address, a stopped navigation and closure. Explain how to distinguish an identical replacement and handle a late or repeated press.
- 2026-12-28T04:48Z checked: Tell Apps what the proposed interface provides for a hidden page, including which request is shown if more than one is pending. Separate the proposal from what is running today.
- 2026-12-28T04:59Z done

## Result

Answered as a proposal on main: kit/docs/proposals/web-view-component.md, section 2.4. Apps says it fits.

Nothing of it is built: today every question a page asks is refused. The section lists what needs a trial in the engine.
