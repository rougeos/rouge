---
id: T2596
title: Desktop: an app's own links open in the app the person knows, and no other app can take them over
status: in-progress
owner: kit-coordinator
area: kit
created: 2026-12-29
updated: 2026-12-30T00:34Z
parent: T2055
---

## Goal

An app can have a kind of link of its own, such as `example://`. Signing in through the browser needs it: the page leads back into the app (D473). Nothing of that way back is built yet.

The owner, 2026-12-29, in T2548: "If user press also means keyboard then sure. Can we enforce inbound URI schemes at the flatpak level? Just like Apple does in the Store. That helps prevent other apps from trying to "steal" the scheme."

The lead coordinator's plan has three layers. The store refuses or marks a second app that claims a kind of link another app has. The computer itself asks before a link goes to an app the person did not choose; that is this task, with the base. Links tied to a maker's own website come later.

Why the computer has to hold it too: apps also come from other sources than our store. A link that ends a sign-in can carry a secret, so the wrong app must never get it.

## Done when

- [ ] A browser opens an app's own link only right after a press (mouse, touch or key), and the desktop asks "Open Example?" the first time for each app
- [ ] When two installed apps claim the same kind of link, no link is handed over before the person has chosen one of them; the choice stays, and a later app never takes it over
- [ ] An app that is installed later and claims a kind another app already has changes nothing by itself: the first link after that asks, and names both apps
- [ ] An app that is removed gives its kind back, and an app cannot take a kind of the system's own, web links or mail by this way
- [ ] Settings shows which app opens a kind of link where a choice was made, and can change it
- [ ] Both outside harnesses have read it before it merges, and it is tried on an image with two test apps

## Log

- 2026-12-29T11:22Z Approved by the lead coordinator (2026-12-29): only keys that are no typing count as the press for a link, so Enter, Space on a button and shortcuts, but no typed letter.
  - Today every key counts, for web links too. This is the first step of this task, a small change of the compositor with its check (press_asked.py): a letter while typing gives 'not', and Enter, Space after a Tab and a shortcut give 'pressed'.
- 2026-12-29T11:22Z The halves, agreed with the base's coordinator.
  - The base: the portal's front end lets an app's own link through and judges nothing else; rouge-apps says which installed apps declare a kind of link, and who each is from. It starts after image 26.
  - Ours: whether the caller is a browser, the press, 'Open Example?', the question which app when two declare the same kind, and the kept choice.
  - A condition for the kept choice: no app may write it, also not one that may read and change the person's files.
- 2026-12-29T11:24Z Where a choice is kept, from the base's coordinator: the default apps are in a file that no sandboxed app can reach, read in the list of what an app may ever get.
  - For links that can carry a sign-in the choice goes to rouge-answers, with the install it was made for. An app that was removed and came back from another source is then asked about anew.
- 2026-12-29T18:47Z The first step is on main (6e252fc20d): a link opens after a press that asks for something, and Space on a control is such a press. Left: the guard and the question.
- 2026-12-29T19:56Z started
- 2026-12-29T19:56Z The base's contract is written (branch base/app-links, os/docs/apps-service.md): who declares a kind of link, and what the portal's front end asks us. The guard begins on kit/t2596-app-links: who may ask, the press, and which app may get the link. The question's look comes after it, with the owner. Nothing lands before the base has seen its half on an image and both outside harnesses have read ours.
- 2026-12-29T19:59Z Guard, choices before building (delegated agent on kit/t2596-app-links).
  - Browser: the first entry the image's default list names for https, or the person's own current choice for web links. An app that only declares web links, also the only one, is refused.
  - Order: press asked first, at once, as for web links; then Links from rouge-apps; a kept choice or the question; after a question Links again; last, 'is the screen unlocked'.
  - A kept choice is for one kind of link, bound to the app's id, source and installation, and to which apps declared the kind then. A further app: asked again.
  - Never taken, whatever Links says: http, https, mailto, file.
  - Bounds: one request a caller, 4 waiting for app links in all (web links keep their 8), 5 s for Links, 2 min for the question.
  - The question card, the lock's word and the store are three small interfaces. The real program answers no, 'locked' and 'nothing kept', so nothing opens.
- 2026-12-29T20:34Z Guard built and on kit/t2596-app-links (10d906a98f); it opens nothing until there is a question card. Rules: desktop/portal/docs/app-links.md.
  - Green: arm64 (gh-52603459721 units, clippy; gh-52606651207 links.py 58 PASS) and x86_64 (gh-52607472659: units, clippy, links.py 58 PASS). Real front end, arm64: desktop run 52604230591, job portal, 66 PASS in the links step.
  - Each promise seen red with its fault put in: gh-52604212470, and gh-52606651207 for two checks that were tightened.
  - In that desktop run, compositor part 1 failed one check ('which may be the button'); the branch changes nothing of the compositor.
  - Left: the base's half on an image, the two outside readers, the question card with the owner, a store for the choice.
- 2026-12-29T20:37Z The guard is built (kit/t2596-app-links, 10d906a98f) and opens nothing yet: the question and the store for a kept choice are still to come. Both outside readings of it are under way; it does not land before them, nor before the base says so.
- 2026-12-29T20:45Z Both outside readings are back and read. One more round on the guard before it lands; the question's card and the store get more precise demands from them.
- 2026-12-29T20:58Z kit/t2596-web-answers 7f94cc4dd5, from kit/joint-76: an answer belongs to the request it was asked for, and the look for the browser has a second place. Hosted checks and a desktop run are under way.
- 2026-12-29T21:41Z kit/t2596-app-links 42720e6853: the second round on the guard is pushed.
  - The guard goes by the apps service alone, asks it again right before the answer, and keeps one choice for each kind of link.
  - The kept choice is read and saved in the answers store (base/links-word); with no question card, nothing is opened.
  - Hosted checks on both processors and a desktop run are under way.
- 2026-12-29T22:07Z kit/t2596-app-links 747ce4dcc2: built against the base's accepted half (image 31): an app with no name of its own gets none made up, and an answer names 50 apps at most. Hosted checks on both processors and a desktop run are under way.
- 2026-12-29T22:09Z The first half is on main with the 76th (cbe2a7b0b6): an answer about a web link belongs to the request it was asked for. The guard for apps' own links is still being repaired.
- 2026-12-29T22:19Z kit/t2596-app-links 747ce4dcc2: green. Hosted unit tests, clippy and the links check (71) on both processors (gh-52624130046, gh-52624154504), and the desktop run 52624159178. It waits for reading before it lands.
- 2026-12-29T22:20Z The guard's second round is read and joined into kit/joint-77 (747ce4dcc2; green on both processors, 53 faults tried). It opens nothing until the question is drawn: what the question has to hold stands in desktop/portal/docs/app-links.md, and its look is designed with the owner. Before it opens anything, the whole is read once more by both outside harnesses.
- 2026-12-29T23:40Z In the desktop's 77th build (7e3426ed22 on kit/joint-77), whose final runs are going.
- 2026-12-30T00:34Z The guard is on main with the 77th (904a450a45). It opens nothing: next is the question's look (T2658, with the owner).
