---
id: T3034
title: Software: open an app from its page once it is installed
status: in-progress
owner: apps-coordinator
area: apps
created: 2027-01-01
updated: 2027-01-02T01:05Z
preview: canvas kit/t3034-only93: Apps/Software/Open after install; Apps/Software/Open with an update ready; Apps/Software/Open that fails; Apps/Software/Installed app with no window; Apps/Software/Library with Open; Apps/Software/Check for updates: one found; Apps/Software/Check for updates: up to date; Apps/Software/Check for updates: no network
priority: high
---

## Goal

Seen on image 39: after an install, Software offers no way to open the app, neither on its page nor in Library. The person has to find it in the launcher.

Where Install stood, the page should offer Open. So should the app’s row in Library, if that fits.

A design for the owner, over sample data, together with T2982 (checking for updates now), as both are on the same screens.

## Thread

- 2027-01-01T11:03Z agent, iteration 1: Open and Check for Updates in Software, over sample data.
  - In Open after install, press Install: Open comes in its place. Remove… is on a line of its own below.
  - With an update ready, Update comes first and Open stands beside it.
  - Library has a small Open on each app. An app with no window, such as a command for Terminal, has none.
  - Updates has Check for Updates, with the time of the last check. It is in the Software menu too. Automatic updates stay as they are.
- 2027-01-01T17:07Z agent, iteration 2: The preview is now the version that would land. Two things differ from iteration 1.
  - Install, and Remove where it stands alone, begin at the top of the app’s icon. So nothing on the page moves while an app installs.
  - A button that comes to the place of another takes no press in its first second. A double click on Install no longer cancels the install, and does not open the app.
- 2027-01-02T01:05Z agent, state: question withdrawn: Set aside for the larger rethink of Software. The work is kept on its branch; nothing to answer here.

## Done when

- [ ] The owner has seen Open on the page and in Library
- [ ] Open starts the app or brings its window to the front, and says so if it can’t
- [ ] Seen on an installed image, on both processors

## Log

- 2027-01-01T10:48Z started: A design for the owner begins on kit/t3034-open, on top of desktop 90 and Software's folder access (T2891).
- 2027-01-01T10:51Z t3034-design: read how Software may start an app. It runs in a sandbox and today cannot: startApp refuses there, and the apps service has no call to start one or to say whether an app has a window. Designing over sample data; OS would add both.
- 2027-01-01T10:53Z t3034-design: a first design is on kit/t3034-open at a3e6b2d7d, eight canvas entries over sample data. Open stands where Install stood, Removal under it. Types and 299 Software tests pass on the Mac, and kit's component tests. The native module for the preview is building (run 53128337703); stills follow.
- 2027-01-01T11:02Z t3034-design: the design is ready for the coordinator to look at, on kit/t3034-open at f92ef1dfb, with eight canvas entries.
  - Types pass, Software's 299 tests pass and kit's component tests pass, on the Mac.
  - Stills of every entry, light and dark, were drawn off screen and looked at. The branch's Mac module is fetched.
  - Not checked: presses and movement in a running window, the menu bar, an installed image.
  - Before Open can work, OS has to add a call that starts an app and a fact saying whether it has a window.
- 2027-01-01T11:03Z preview: canvas kit/t3034-open: Apps/Software/Open after install; Apps/Software/Open with an update ready; Apps/Software/Open that fails; Apps/Software/Installed app with no window; Apps/Software/Library with Open; Apps/Software/Check for updates: one found; Apps/Software/Check for updates: up to date; Apps/Software/Check for updates: no network
- 2027-01-01T11:03Z asked: May Open and Check for Updates look and work like this in Software? In Open Preview, press Install in “Open after install”, then look at “Library with Open” and “Check for updates: one found”. (1: Yes, as shown; 2: Yes, but without Open in Library; 3: Something should change (say what))
- 2027-01-01T12:27Z The design is also built on desktop 91 and together with the page that stays still (T3039): kit/t3034-t3039-join, 666000423b. All 342 tests of Software pass on both processors. It can go into desktop 92 after the owner's answer; the preview here is unchanged.
- 2027-01-01T16:48Z A fresh join is ready and not to be landed before your answer: kit/t3034-on93 at 9c1048052e (desktop 93, the wait before Cancel from T3074, and the former join). Types pass; Software 360 and Settings 181 tests and Software's window check pass on both processors (runs 53166970122, 53166976498; the Command-key part was unjudged); 360 Software tests pass on the Mac too.
  - Stills against the preview's branch: Library with Open and the Check for Updates entries are the same to the pixel. On an app's page the header's buttons now stand at the top, about 8 points higher than in the preview, and Remove 2 points lower: it comes from the page that stays still (T3039), not from desktop 92 or 93.
  - The join also carries the folder access of T2891, which waits for its own answer.
- 2027-01-01T16:48Z Correction to the figures just logged, in window points against the preview: Install stands 17 higher, Update and Open 8 higher; Remove 4 lower under them, and 20 lower where nothing stands above it (an app with no window, a staged update), with an empty place kept above.
- 2027-01-01T16:57Z A join without the folder access of T2891 is ready: kit/t3034-only93 at 18c3700f41, not to be landed before your answer. Open and Update that come where another button was (after a job, or where Remove stood alone) take no press in their first second. Where nothing has stood above Remove, it is now at the top, with no empty place; once something has, the place stays while the page is open. Software 363 tests and the window check pass on both processors (runs 53168658895, 53168666599; the Command-key part unjudged), and the press on Open made at once opens it when the wait is taken out. Pictures beside the preview's are drawn for Install, Open with Update and Remove alone.
- 2027-01-01T17:07Z kit/t3034-only93 is at 360ae4fd86: the buttons of an app's page stand in the icon's height again. Open with an update ready is the preview's to the pixel, as are Library, Updates and the Check for Updates entries; Install and a lone Remove stand at the icon's top. Open on a Library row that a job left waits a second too. Software 364 tests and the window check pass on both processors (runs 53169639479, 53169645516; the Command-key part unjudged). Software has no German yet: the German pictures used a temporary list of its header words, not committed.
- 2027-01-01T17:07Z preview: canvas kit/t3034-only93: Apps/Software/Open after install; Apps/Software/Open with an update ready; Apps/Software/Open that fails; Apps/Software/Installed app with no window; Apps/Software/Library with Open; Apps/Software/Check for updates: one found; Apps/Software/Check for updates: up to date; Apps/Software/Check for updates: no network
- 2027-01-01T19:30Z priority: high
- 2027-01-02T01:05Z question withdrawn: Set aside for the larger rethink of Software. The work is kept on its branch; nothing to answer here.
- 2027-01-02T01:05Z Set aside. The owner, as relayed by the lead, 2027-01-02T01:05Z: “The store need a big rethink anyway. But I have more important things to get to first.”
  - The question is out of the owner’s inbox. The branch stays as it is and is read again when the rethink begins.
