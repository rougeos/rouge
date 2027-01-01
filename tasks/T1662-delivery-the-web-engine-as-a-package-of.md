---
id: T1662
title: Delivery: the web engine as a package of its own, shared by the browser and the apps
status: in-progress
owner: t1662-web-engine
area: os
created: 2026-12-26
updated: 2026-12-31T23:14Z
blocked: No agent is on it tonight. It goes on when it is known why the engine sometimes ends by itself just after its first picture (T2435): the package for arm64 is built after that, and the service that fetches a newer engine by itself is T2378.
parent: T1656
---

## Goal

The web engine reaches people as a package of its own, updated by itself, and the browser and every app with a web view use the same one.

Owner, 2026-12-26: "We'll probably want the webview component to be it's own flatpak base package that kit can then depend on for webview, and the browser through its kit package pick up the latest version."

It is delivered as the framework is: one Flatpak extension in our own source, beside com.rougeos.Platform.Kit.

An extension cannot ask for another one: Flatpak reads them from the app and from the platform only. So the tool that packages an app names the web engine too when the app uses a web view. A developer does nothing for it, and an app without a web view never downloads it.

Its branch is the number of the interface between the framework and the engine, not a commit. So a security update replaces it in place, and no app has to be built again.

## Done when

- [ ] The engine is an extension of its own in our source, for x86_64 and arm64, with a steady branch
- [x] An app that uses the web view gets it at its install, and one that does not never has it
- [ ] A new engine arrives by itself without a new version of the browser or of an app, and is used at the next start
- [x] What it takes on the disk is measured: for one account, for two, and while an old one is still open

## Log

- 2026-12-26T13:14Z Two things found while writing it: the apps service's word `restart` compares an app's own build only, so a new engine under an open browser is not seen today. And each account has its own copy of what its apps share.
- 2026-12-26T14:05Z Two more points of the desktop's page on the engine belong here.
  - An app that starts a smaller sandbox after its engine was updated would get the new engine's files under the old program. Flatpak's portal already holds the app's own build for this case; it would hold the engine's too. The trial of T1674 shows the app's own build is held: ten pages opened after the package was replaced ran the program that was open.
  - One copy of the engine for all accounts, before the browser is public (about 400 MB, most of it new with each repair). It is the same question as the 1.4 GB per account of T1017.
- 2026-12-28T01:33Z assigned: t1662-web-engine
- 2026-12-28T01:40Z started
- 2026-12-28T01:40Z Step 1, the design. Tried with Flatpak 1.18.6: an extension that is updated in place under an open app leaves that app an empty folder, unless the extension ships a file at files/<its directory>/.ref. With it the old files stay, and the app sees a mark that a newer one is installed.
- 2026-12-28T01:41Z The design is on base/web-engine, os/docs/web-engine-delivery.md. Waiting for the OS coordinator to read it before anything is built.
- 2026-12-28T01:46Z The design is read and accepted by the coordinator (os/docs/web-engine-delivery.md on base/web-engine). Building begins: the two elements first, then the packaging and the first test.
  - Found by a trial: an open app would lose the engine's files at an update in place, for want of one empty file in the package. It is in the design, and the framework's package gets it too.
  - Kit and Apps are told of two words of the apps service that get a wider meaning.
  - For the owner, before the browser is public and not now: whether an engine repair is installed while apps are open (recommended: yes, with a quiet notice).
- 2026-12-28T01:49Z Step 2 begun: packaging tool change and elements. Added condition for the service part (from Apps, via the OS coordinator): List and Watch marks move for an extension-only repair and for another app that shares the engine; unit tests with a fault each.
- 2026-12-28T01:54Z Pushed to base/web-engine (bbf785a77): elements (ready-made CEF source element, web engine extension, TEST web app, their repository), a workflow of its own and the ci-plan word [web-engine]. First run building them started on GitHub.
- 2026-12-28T02:01Z Kit's packaging change is one commit, 8cf9dc960389 (local branch web-engine-kit, on origin/main): three files, its tests each seen red on a planted fault.
- 2026-12-28T02:19Z Apps service and publisher done on base/web-engine (af1b2f8b4): engine is vital, update/restart follow it, the open mark tells which engine each start took; app-publish refuses ready-made files and a missing engine. 139 service tests pass locally but for one that needs our patched Flatpak; six faults red.
- 2026-12-28T02:22Z The packaging of an app with a web view is written and given to Kit (one commit). The wider words for "there is something to fetch" and "a restart uses the new version" are agreed and sent to Kit and Apps before they land.
- 2026-12-28T02:25Z Held by the service's test now: Update of one app brings a newer engine and leaves neither app with anything to fetch (seen red without related pieces). DL6 written; pushed after the first build run ends.
- 2026-12-28T03:10Z The packaging side is on main (3631de379): kit-react package names the web engine's extension for an app that uses the web view.
- 2026-12-28T03:10Z From the OS coordinator: Kit's packaging is on main (3631de379). After DL6 is green and the Update proof: merge base/joint-16, move the pin to it with the web feature, refetch vendored trees, run with [image] and the delivery group; drop the temporary packaging patch then.
- 2026-12-28T04:12Z Two faults of the first builds repaired and pushed: the engine archive unpacks without its owners; the three engine crates that bring no license text have a line in an index of their own. Run started again.
- 2026-12-28T04:51Z DL6 green on GitHub (run 52222270032): a sample app brings no engine, the app with a web view brings it, publishing refused without the test flag or without the engine. Next: the pin step on joint-16.
- 2026-12-28T04:59Z Took base/joint-17 (desktop at the forty-ninth) with the feature web; the temporary packaging patch is gone, the web elements are at the same desktop pin. check-sources green; pushed with [image] and DL1 + DL6.
- 2026-12-28T06:14Z Run 52227991337 read by the coordinator: all jobs green.
  - Shown: DL6 (only the app with a web view brings the engine; a ready-made engine is refused for publishing), and DL1 to DL5 with the framework's module built with the web feature.
  - Not shown yet: DL7 (a page is drawn), DL8 (an update beside an open app) and DL9 (sizes with two accounts). They are in the design and not written.
  - The package goes into the seventeenth as it is; DL7 and DL8 come right after.
- 2026-12-28T06:15Z Run 52227991337 green: DL1 to DL6 on the module with the web feature. base/joint-17 (cd2646029) merged into base/web-engine (2fc598b24) for the seventeenth. DL7, DL8, DL9 are not written; DL7 and DL8 are next.
- 2026-12-28T06:18Z The coordinator read the whole change and took it into the seventeenth joint branch (37219e968). An ordinary image does not grow by the engine; the framework's module grows by 1.6 MB, and an ordinary run by about a minute and a half when that module is built anew.
- 2026-12-28T06:47Z Translations alone (the coordinator's question): an update of them says update and then restart for that app and no other; held in the service's test, seen red with translations left out of the start's note. It is wanted: the folder has no lock file, so an update empties it under the open app. DL7 and DL8 written, run 52238388284.
- 2026-12-28T07:12Z Run 52238388284: DL6 passed, DL7 and DL8 not reached, by a fault of the test itself (a command with no file yet read the console). Repaired and pushed again.
- 2026-12-28T07:57Z Run 52245793883: DL7 red for real: the app starts and no page comes, no engine process, no window; why is not yet known. Test now gathers that; run started. DL8 rests on DL7's open app, so not judged.
- 2026-12-28T08:38Z DL7's cause: the stand-in Platform lacked libdl.so.2 (engine never loaded) and any Vulkan driver (an app with a web view then shows no window at all: for Kit, told). Both given to the stand-in; run started.
- 2026-12-28T09:12Z Run 52258544925: the page IS drawn by the engine out of the extension (first picture 477 ms); DL6 and all of DL8 pass. DL7 still red on three checks: a dev app lay over the window (seen in the screenshot), and no engine process was found by name. Fixed the first, gathering the second; run started.
- 2026-12-28T10:25Z Runs 52263711951 and 52269601085: with a software graphics driver the window shows (480x560) and the screen has the page's colour; the page's process is found by its parent and killed, the app stays. Left: DL7 read the window too early and the screen after the app was closed; fixed, run 52275431729 started.
- 2026-12-28T11:02Z DL6, DL7, DL8 green on 2cc933bdc (run 52275431729), reported for the seventeenth. Now: a run with both planted faults, to see DL7 and DL8 red.
- 2026-12-28T11:19Z The page is drawn by the engine out of its own package, a page that crashes leaves the app, and a newer engine arrives under an open app: all three green on an image. It is in the seventeenth joint branch.
- 2026-12-28T12:24Z checked: An app that uses the web view gets it at its install, and one that does not never has it
- 2026-12-28T12:24Z checked: What it takes on the disk is measured: for one account, for two, and while an old one is still open
- 2026-12-28T12:24Z DL7 and DL8 green on 2cc933bdc, and each seen red on its own planted fault (runs 52281203237 and 52288611087); faults reverted, head 20c91e79e. Ticked: the app gets the engine at install (DL6); disk measured, x86_64 (one account 730 MB, engine 370; 370 more while open over an update; a second account 370 again). Not ticked: arm64 not built; a new engine arriving BY ITSELF is not shown on an image (DL8 updates with flatpak; the service's side is its unit test).
- 2026-12-28T12:28Z DL6, DL7 and DL8 are green at 2cc933bdc, which the seventeenth image holds. DL7 and DL8 were each red on a fault made on purpose. That the service fetches a new engine by itself is a task of its own and does not hold the seventeenth.
- 2026-12-28T13:56Z The package and its tests are on main with the seventeenth joint branch: an app with a web view brings the engine, no other app does, and both accounts share nothing. Left: arm64, and the service that fetches a newer engine by itself (T2378).
- 2026-12-28T15:36Z On main since the seventeenth. What is left is not being worked on tonight: the package for arm64, and the service that fetches a newer engine by itself (T2378).
- 2026-12-28T17:16Z blocked: No agent is on it tonight. It goes on when it is known why the engine sometimes ends by itself just after its first picture (T2435): the package for arm64 is built after that, and the service that fetches a newer engine by itself is T2378.
- 2026-12-30T02:12Z Work goes on: the engine's package for arm64 is being built. That a newer engine arrives by itself is shown and accepted for image 31 (T2378).
- 2026-12-30T02:13Z started
- 2026-12-30T02:16Z arm64 work started on base/web-engine-arm64. Found: the engine's program no longer builds on either processor (two lines missing since a video change); repaired on the branch for Kit to know.
- 2026-12-30T02:42Z arm64 elements, workflow and test path pushed to base/web-engine-arm64 (3c48451709); run 52664923378 builds the package for both processors. The engine compile repair it uses is Kit's 822e53423c.
- 2026-12-30T05:35Z Run 52664923378: x86_64 DL6 to DL8 pass; the arm64 package and app built, the step after them stopped on one line of the loader's output. Repaired (d976223cda), run again.
- 2026-12-30T06:29Z arm64, run 52687871180: DL6, DL7 and DL8 pass in a virtual machine on the Mac (4 KiB pages). One account 720 MB, engine 379 MB. Now the same three on 16 KiB pages.
- 2026-12-30T06:53Z arm64 done on base/web-engine-arm64: DL6 to DL8 pass with 4 KiB and with 16 KiB pages (virtual machines on the Mac), run 52687871180. Not there yet: the engine's own protection around pages is still off in our package.
- 2026-12-30T06:54Z The ready-made engine works on the M1's kind of processor, in virtual machines with memory pages of 4 and of 16 KiB: install, a drawn page and the way back after a crash. The first picture takes 3.7 to 4.2 seconds at the first start, 1 to 2.4 later. Not tried: a real M1 and its graphics, and pages from the internet. In the branch of image 32.
- 2026-12-31T23:14Z The web engine's tests on image 36 for arm64 with 16 KiB pages, in a virtual machine: all four pass (DL6, DL7, DL8, DL10; 331 s).
  - The engine comes only with an app that shows web pages, and draws from its own package; a page that crashes leaves the app and its window.
  - A newer engine arrives under an open app, which keeps its old files until it is closed; the apps service brings it by itself.
  - GitHub's runs build the arm64 package but do not run these tests, so they are done by hand for each image that goes on the M1 Air.
