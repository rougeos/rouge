---
id: T2784
title: Components — A standard banner inside an app window
status: in-progress
owner: Kit design agent (banner, round 2)
area: kit
created: 2026-12-30
updated: 2026-12-31T09:37Z
waiting: the owner
parent: T496
preview: canvas kit/t2784-banner-room: Banner: floating
---

## Goal

A person needs to know when a change has not saved, what remains safe and what they can do. Give apps one small in-window banner for this. Let the app retain the edit and its action. Desktop notifications are separate.

The owner on T496, December 30, 2026 UTC

“And for this, get another agent to start work on standardized banners, this one is terrible.”

Please assign a fresh agent. The temporary Notes row sits below the editor and offers Retry after a refused save or Save a Copy after a competing edit. It is 44 pt high for a short message. The regular Notes work goes ahead separately. Keep T2781 focused on preventing the failure itself.

## Thread

- 2026-12-30T11:22Z agent, state: A fresh designer has begun. The first designs to compare come here, in a real window.
- 2026-12-30T11:43Z agent, iteration 1: Three banners for an app's window. Press Open Preview, then switch between them above the window.
  - A: Top is a strip over the text. B: Floating is a card over the last lines. C: Bottom line is a faint line under the text.
  - Each has two cases, "Not saved" and "Changed elsewhere", with short or long words and a small or wide window. The Banner switch shows it coming and going.
  - I would take A: you see it before the text, it covers nothing, and one line is enough. The text moves down by the height of the strip.
  - None can be closed while the problem stands.
  - Your turn: A, B or C, and what is wrong with it?
- 2026-12-30T23:10Z owner: Floating banner at the bottom is good. Let's make sure that the scroll of content behind it is updated so that all content can still be seen. It should use the window transclucent material.
  - Color in light mode could be more bright. Icon could maybe be a littl ebigger.
- 2026-12-30T23:11Z agent: Floating at the bottom it is. Next version, in the real component:
  - The content behind it gets room at its end, so that its last lines can always be scrolled clear of the banner.
  - It uses the window's translucent material.
  - A brighter color in light mode, and a slightly bigger icon.
- 2026-12-30T23:55Z agent, iteration 2: The floating banner, with your three remarks in. Close the preview if it is open, then press Open Preview; the small Notes window at the top is live.
  - Scrolling: scroll to the end, and the last line stops above the banner; the scroll bar ends above it too. Switch the banner off and on there: the text glides, and at the start of the page nothing moves. "List" and "Editor" do the same.
  - It uses the translucent material of the window, and the icon is a little bigger.
  - Brighter in light mode: I was not sure whether you meant the icon or the whole banner, so there are two. A has a brighter orange icon. B gives the banner a warm color as well.
  - Your turn: A or B? I would take A: it is calmer over text, and the words already say what is wrong.
- 2026-12-31T09:10Z agent: Open Preview now shows the repaired banner. If you had it open, close it and open it again.
  - With a list under the banner, Page Down stopped after one move; now it goes on, and the last row always scrolls clear of the banner.
  - The question is still the color, in a light window: A, only the icon is brighter, or B, a warm background too. My choice would be A.

## Done when

- [ ] A different designer checks the component in a real window, including the 412 pt Notes editor, with a short action, a longer action and text that wraps. Coordinate one shared design with Apps.
- [ ] Document how to use the shared component for an in-app warning. Check accessible announcement, keyboard actions, focus while typing, large text and both themes. Check the component on both processors.

## Log

- 2026-12-30T11:22Z assigned: Kit design agent (banner)
- 2026-12-30T11:28Z started
- 2026-12-30T11:43Z First design round drawn on kit/t2784-banner, entry Components/Banner/Banner: compare.
  - Three designs: a strip at the top of the content, a floating card, a quiet line at the bottom.
  - Off-screen pictures checked in light and dark at 1x and 2x. The controls were not pressed and the motion was not watched. Not yet shown to the owner.
- 2026-12-30T11:43Z preview: canvas kit/t2784-banner: Banner: compare
- 2026-12-30T11:43Z First round posted: three designs over the same two cases, kit/t2784-banner. Pictures looked at off screen in light and dark. Pressing the controls and the motion were not tried by us.
- 2026-12-30T23:11Z The owner chose, in the thread, 2026-12-30T23:10Z: "Floating banner at the bottom is good. Let's make sure that the scroll of content behind it is updated so that all content can still be seen. It should use the window transclucent material." and "Color in light mode could be more bright. Icon could maybe be a littl ebigger."
  - Settled: B, floating at the bottom. A and C are dropped.
  - The next round is made on kit/t2784-banner as the component itself.
- 2026-12-30T23:16Z assigned: Kit design agent (banner, round 2)
- 2026-12-30T23:16Z Round 2 started: Banner component pushed on the branch; room at the end of what scrolls needs a small change in kit's core and backend (not the renderer). Building and driving it on a hosted Linux runner.
- 2026-12-30T23:54Z preview: canvas kit/t2784-banner: Banner: floating
- 2026-12-30T23:54Z Round 2 ready for the coordinator to look at: entry Components/Banner/Banner: floating on kit/t2784-banner.
  - Driven with a virtual pointer and keyboard on hosted Linux: page, list and a multi-line editor keep the last line clear; the banner coming and going glides at the end, nothing moves at the start; typing at the end stays above it.
  - Two readings of 'brighter' are side by side (icon only, or a warm ground too). Full checks not written. Notes' DocumentEditor is not on main, so it still has to pass the room to its field.
- 2026-12-30T23:55Z Iteration 2 posted at b45173b6d3, looked at by the coordinator in light and dark and at the end of a page. Scrolling tried with a virtual pointer and keyboard on Linux; not yet in a window on the Mac.
  - For after the choice: the brighter orange has less contrast on a light ground (2.9 to 1 over white, 4.4 before); the words carry the meaning. Open too: Table, IconGrid, Sidebar and VirtualList do not leave the room yet, useBannerRoom for the document editor, reduced transparency, x86_64.
- 2026-12-31T07:47Z Next, beside the owner's open question (A or B, the color alone): Table, IconGrid, Sidebar and VirtualList leave the room for the banner too, on kit/t2784-banner-room. Task Manager needs it for a Table (T2895). The preview that the owner has open is not touched.
- 2026-12-31T07:48Z Room for the banner in Table, IconGrid, Sidebar and VirtualList: work began on kit/t2784-banner-room (t2784-banner-room). The build being joined (kit/joint-85) is merged into it; conflicts were in the backend's handling of showing a place, its routing, and List.
- 2026-12-31T08:01Z Room for the banner written for Table, IconGrid, Sidebar, VirtualList and DocumentEditor, and useBannerRoom exported for an app's own scrolling area (1ef1b785c8 on kit/t2784-banner-room). A behaviour check (part banner-room) is running with and without the change; not proven yet.
- 2026-12-31T08:09Z Found by the new check: a list under a banner stopped reporting where it is scrolled and which rows are in view (Page Down went one step only). It is in the branch the preview runs from too. Fixed on kit/t2784-banner-room; being checked.
- 2026-12-31T08:21Z Table leaves room for the banner: 27539b5f18 on kit/t2784-banner-room. Keys, End, a press, a revealed row and the banner coming, going and growing pass on hosted arm64 and x86_64. Looked at a picture of a table like Task Manager's at its end, light and dark. Page Down and the older Table checks are still running.
- 2026-12-31T09:00Z Room for the banner is done on kit/t2784-banner-room (030f31ea3e): Table, IconGrid, Sidebar, VirtualList, DocumentEditor, BannerScroll, and useBannerRoom.
  - The new check (part banner-room) passes 73 of 73 on hosted arm64 and x86_64, and fails without the change; the older control checks pass (992, with 6 left unjudged for want of our compositor in a hosted job); the sideways bar was checked after that on both.
  - Still open: a different designer's check in a real window (the 412 pt Notes editor too), the owner's color choice, and a look on the Mac.
- 2026-12-31T09:01Z preview: canvas kit/t2784-banner-room: Banner: floating
- 2026-12-31T09:01Z Read by the coordinator and accepted for the 86th build: 030f31ea3e on kit/t2784-banner-room. The owner's preview now opens this branch, where a list under the banner scrolls with Page Down as it should.
  - It joins after the owner's choice of color. The prop for the other color is removed then.
  - A kit run is needed for the six lines that a hosted job could not judge.
- 2026-12-31T09:01Z preview: canvas kit/t2784-banner: Banner: floating
- 2026-12-31T09:09Z preview: canvas kit/t2784-banner-room: Banner: floating
- 2026-12-31T09:36Z Interface list: core.json now names end_room and end_room_next (a9fbc7c7f3); the interface test was red without it (gh-52940140033) and kit-core's tests pass whole on arm64 (gh-52940460352) and x86_64 (gh-52940478262). kit/joint-85 (c17a633701) not merged: it changes Rust inputs of the preview's module; it merges cleanly.
- 2026-12-31T09:37Z The framework's list of what apps and the core say to each other now names the banner's two new properties; the framework's own tests pass on both processors (a9fbc7c7f3). The preview is unchanged.
