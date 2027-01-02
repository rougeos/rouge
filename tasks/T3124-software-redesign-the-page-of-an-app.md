---
id: T3124
title: Software: redesign the page of an app
status: in-progress
owner: apps-coordinator
area: apps
created: 2027-01-01
updated: 2027-01-02T01:23Z
parent: T508
preview: canvas kit/t3124-app-page: Apps/Software/App page: Try it; Apps/Software/App page: an app with much; Apps/Software/App page: an app with little; Apps/Software/App page: installed, with an update; Apps/Software/App page: every state of its buttons; Apps/Software/App page: a small window; Apps/Software/App page: an app without an icon, elsewhere
---

## Goal

The owner, 2027-01-01, on T2891: “The store page is still terrible. We need a different task (if it doesn't already exist) to just improve the store page. I don't want to fix it as part of this project.”

This is that task: the page that Software opens for one app, before installing and once it is installed. Every question about how this page looks comes here, and no longer stands in T508, T2891 or T3053.

What the owner has said of it before, in T508:

- “I don't like the permission card. Too busy, too complex, too many font sizes and colors.” (2026-12-30)
- “those details look very random directly on the background like this. Reword that whole part of the app page.” (2026-12-30)
- “I don't think we need to show the size next to the install button as long as it's easy to find elsewhere.” (2026-12-30)
- “To redo the app page: take inspiration from what we do in Flatport. We're going to need to show more information than what you have now.” (2026-12-30)
- “Let's have a Permissions card and a App info card.” and “They should also be a smaller column than About/Release notes.” (2026-12-30)
- “On a single app, the update now and remove buttons are messy.” (2026-12-27)

Eleven rounds changed pieces of the old page. This one starts from an empty page, with real apps and their real texts and pictures, in the whole window, with the way to it from Discover and from a search.

## Thread

- 2027-01-02T00:17Z agent, iteration 1: Is this the right page for an app in Software? It is drawn anew from an empty page, with Flatport’s page as the inspiration.
  - In Open Preview, start with “Try it”: the whole window, from Discover. Open Star Atlas, press a picture, then Install.
  - Wide: pictures, About and Release Notes.
  - Narrow: a Permissions card and an App Info card. The permissions are plain sentences in two groups: what the app asks you first, and what it does without asking. The rest is behind Technical Details.
  - The size is in App Info, no longer beside Install. “+ 1.5 GB shared” is what comes along and other apps can use too.
  - With an update, Release Notes comes first. Update and Open stand side by side, with Remove beneath.
  - “Every state of its buttons” shows downloading, installing, failing, offline, updating and removing under each other.
  - The apps are made up. Most of this (pictures, texts, release notes, languages) is in the catalogs, but Software does not read it yet. That gets built once you say the page is right.
- 2027-01-02T00:46Z agent, iteration 2: One thing I left out: is the plain gray tile right for an app that has no icon?
  - The page itself is as it was, and my question about it stands. On the page such an app (“an app with little”) has a gray tile in place of the stronger one. The tile is shared, so it changes in the dock, the launcher and the app switcher too. The last entry, “an app without an icon, elsewhere”, shows all three.
  - It looks right to me but for one case: in the dark app switcher the tile nearly disappears while that app is the selected one. I would give it a thin edge there. If you would rather keep the old tile, say so.
- 2027-01-02T01:02Z agent: The tile for an app without an icon now has a thin edge in dark, so it no longer disappears in the app switcher. It is in the preview. Nothing else on the page has changed.
- 2027-01-02T01:06Z agent, state: no answer needed: Set aside for the larger rethink of Software. The work is kept on its branch; nothing to answer here.

## Done when

- [ ] The owner has seen the page in the whole window, for apps with much and with little to show, and said that the design is right
- [ ] Installing, failing, opening, updating and removing stand on it as settled in T3094 and T3034
- [ ] Built with the real catalog and seen on an installed image on both processors

## Log

- 2027-01-01T21:53Z Started on branch kit/t3124-app-page: reading what the owner said, the current page, and what the catalogs give.
- 2027-01-01T23:56Z The page is drawn: kit/t3124-app-page has the first whole version (icon, name, maker and the button; pictures; About and Release Notes wide; Permissions and App Info in a narrower column). Looked at by the coordinator, and a clear step forward. The agent that drew it stood still for ninety minutes and was replaced. Left: the picture’s own dialog, the technical details, a first reading, and the walk with a real pointer.
- 2027-01-01T23:57Z Taken over by a second agent: the left items are worked through in order (the picture's dialog, technical details, the trial files, size, words of the permissions, states), then the walk on a hosted runner.
- 2027-01-02T00:06Z The states stand on the page and the first walk with a real pointer is read (hosted run gh-53220130987): Discover, card, page, pictures, Show More, older versions, Technical Details, Install, Open, Remove, an update and the small window work, and nothing moves while an app installs. Back and the failing install were not reached, by slips of the walk itself; it runs again.
  - An app without an icon stands on the plain tile of the other icons: a change in the library, in a commit of its own (kit/packages/components/src/appIconStandIn.tsx).
- 2027-01-02T00:16Z The preview is ready for the coordinator to look at: kit/t3124-app-page at 62ea6f9b0b, six entries.
  - The last walk with a real pointer and keys is green, 44 of 44 steps (hosted run gh-53221138792), over sample data and on arm64 only; the walk itself is taken out again.
  - App Info says what an install brings beside the app (“412 MB + 1.5 GB shared”); the service gives that before an install, and not after it.
  - Permissions use the newest words of the first start (ea1a90197e).
  - Tests on the Mac: types pass, Software 367 of 367, the component checks 32 of 32, the canvas 53 of 54. The one that fails is Open Preview’s own test; this branch changes nothing under the canvas, and main has since changed that test.
  - The catalog reader passes on no pictures, descriptions, release notes, languages, licenses or categories yet.
- 2027-01-02T00:17Z preview: canvas kit/t3124-app-page: Apps/Software/App page: Try it; Apps/Software/App page: an app with much; Apps/Software/App page: an app with little; Apps/Software/App page: installed, with an update; Apps/Software/App page: every state of its buttons; Apps/Software/App page: a small window
- 2027-01-02T00:17Z Second version at 2cf4184f04, joined with main: looked at by the coordinator and posted to the owner. Every step walked with a real pointer and keys, 44 of 44 (53221138792, arm64, light, English). Software’s tests 367 of 367, canvas 20 of 20.
  - The real catalog is not wired: the reader passes on name, summary, icons and test details only.
  - fbff092bc2 changes the library’s stand-in for an app without an icon, everywhere: to be agreed with Kit.
- 2027-01-02T00:22Z Stand-in icon: the entry "App page: an app without an icon, elsewhere" and its change entry are pushed (38c99e204f).
  - No picture kept in the repository holds the tile: the dock's, the switcher's and kit's stills are made on each run and compared with nothing.
  - One check does read the tile's color: dock.py counts the white of a minimized window's icon, and the tile is no longer white. Two hosted runs show which checks that turns red, before anything is changed.
- 2027-01-02T00:45Z Stand-in icon, done at 503940bace.
  - No kept picture had to change: none in the repository holds the tile.
  - dock.py is changed: on the new tile the check as on main fails (run 53222750561: 0 pixels found), and with the tile's gray in place of white it passes, with the switcher, the launcher, its commands, the app icons, the dock's keys, the notices and not answering.
  - The pictures' checks pass (run 53222361647).
  - Looked at, before and after, in light and dark: it looks intended in the dock and the launcher. Not in the row of apps in dark while the app is selected: the tile is nearly the color of the selection (the old one stood out). Left as agreed, for the coordinator and Kit to decide.
- 2027-01-02T00:46Z preview: canvas kit/t3124-app-page: Apps/Software/App page: Try it; Apps/Software/App page: an app with much; Apps/Software/App page: an app with little; Apps/Software/App page: installed, with an update; Apps/Software/App page: every state of its buttons; Apps/Software/App page: a small window; Apps/Software/App page: an app without an icon, elsewhere
- 2027-01-02T00:47Z Kit's answer on the dark row of apps: the stand-in tile gets a thin edge, in dark only. Begun; then the dock, the row of apps and the launcher are checked on arm64 and x86_64.
- 2027-01-02T01:01Z Stand-in icon: a hairline inside the tile's edge, in dark only, at b809ca7a74 (the tile in 3b4531aa4e, the dock's check in b809ca7a74).
  - It is border-line-2, the one the tokens' page gives a raised surface in dark. line-1 was tried beside it: on the selection it hardly shows.
  - Looked at from 16 to 87 pt, at scale 1 and 2, selected and not: it reads as an edge, not a frame. The light stills are the same byte for byte.
  - dock.py reads the tile's gray from appIconStandIn.tsx.
  - Dock, switcher and launcher pass on arm64 (run 53225265734) and x86_64 (run 53225279876), nothing unjudged.
- 2027-01-02T01:03Z Kit takes the edge (line-2). Begun: the same edge for other makers' icons that stand on the plain tile, drawn from one place; then the pictures' checks and the dock, switcher and launcher on both architectures.
- 2027-01-02T01:05Z Set aside. The owner, as relayed by the lead, 2027-01-02T01:05Z: “The store need a big rethink anyway. But I have more important things to get to first.”
  - The question is out of the owner’s inbox. The branch stays as it is and is read again when the rethink begins.
- 2027-01-02T01:06Z no answer needed: Set aside for the larger rethink of Software. The work is kept on its branch; nothing to answer here.
- 2027-01-02T01:23Z The plain tile, done at c272882bc7: another maker's icon on it has the same hairline in dark as an app with no icon, and both are drawn by one component (appIconPlainTile.tsx). An icon that fills the shape has none.
  - Looked at, old and new: the row of apps (selected and not), the dock, the launcher, not answering, and 16 to 48 pt at scale 1 and 2. In light nothing changed, byte for byte.
  - Passed on both architectures: the pictures' checks (arm64 53227318152, x86_64 53227333205), and the dock, switcher and launcher (arm64 53227311579, x86_64 53227325740), nothing unjudged.
- 2027-01-02T01:23Z The gray tile is finished in the library: c272882bc7, one component for the stand-in and for other makers’ icons, with the edge in dark. Green on both architectures. Kit says whether the edge is wanted for 97 on a branch of its own; the rest waits for the rethink of Software.
