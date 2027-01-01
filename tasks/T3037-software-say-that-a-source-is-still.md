---
id: T3037
title: Software: say that a source is still loading, not that it is unavailable
status: done
owner: apps-coordinator
area: apps
created: 2027-01-01
updated: 2027-01-01T16:33Z
parent: T3028
---

## Goal

In a new account, Software says “Some app sources are unavailable.” while the list of apps from Flathub is still on its way.

Seen on the M1 Air with image 39, 2027-01-01: the sentence stood there at 11:13, and the list had arrived at 11:13:53.

The apps service already says why a source has no list: it is being fetched, there is no network, it failed, or the network is metered. Software does not read that.

Software is to say what is true:

- While a list is being fetched: that more apps are loading.
- With no network, or after a failure: what is wrong, and what to do.

When the list arrives, the apps appear and the sentence goes away by itself.

## Done when

- [x] A test gives each of the service’s reasons, and the sentence fits it
- [x] The apps of a source that arrives late appear without a press, and the sentence goes
- [x] Seen on an installed image, in a new account

## Log

- 2027-01-01T11:17Z started: An agent works on it, on a branch of its own from main. It does not wait for the design of Open (T3034).
- 2027-01-01T11:20Z An agent's fix is on kit/t3037-loading, for the coordinator to look at.
  - Software now says why a source has no list: still loading, offline, metered or failed.
  - A list that arrives while it is being fetched appears without a press. After offline or failed, Software now asks again after five minutes and when its window comes back to the front.
  - Types and 312 Software tests pass on the Mac. The 16 new tests fail without the change.
  - Not checked: a running window, and an installed image.
- 2027-01-01T11:20Z The coordinator has read the change and looked at the pictures: the sentences fit each reason. Before it lands, a test is to show that the page and the person’s place in it stay while the list is read again.
- 2027-01-01T11:38Z An agent's second part is on kit/t3037-loading at 57c5499ee, for the coordinator to look at.
  - While the list was read again, the apps left the page and the place was lost. main does this too, at every ordinary reread.
  - The apps now stay in the grid and in Library until the new list is in. A press does nothing meanwhile.
  - An app's own page still empties on an ordinary reread, as on main. It is no longer read again only because a source could not be fetched.
  - Run 53131740538 passed its four jobs on both processors.
- 2027-01-01T11:39Z Read and accepted by the coordinator: kit/t3037-loading, 57c5499ee3, green on both processors (53131740538). Handed to Kit for desktop 91.
  - The suspicion was right: the whole page went empty each time the list was read again, on main too, whenever an app was installed or a source changed.
  - Discover, Search and Library now keep their rows and the person’s place. The page of one app still goes empty for a moment: a task of its own.
  - Left: an installed image, in a new account.
- 2027-01-01T11:58Z Found after it was handed to Kit: the rows stay while the list is read again, but their pictures go blank for that moment. The repair is being brought into desktop 91 by itself.
- 2027-01-01T11:59Z In desktop 91, which Kit closed at 48317fb163. Its full check is running. It comes to people with image 41.
- 2027-01-01T11:59Z The held rows lost their pictures during a reread. Repaired on branch kit/t3037-icons, from the joint branch for 91; the run is started.
- 2027-01-01T12:01Z Software's tests were red on the joint branch for 91: two branches joined and ten tests did not mock the command publishing. Repair pushed alone on kit/t3037-test-mock, and merged into kit/t3037-icons.
- 2027-01-01T12:03Z The repair of the pictures is in desktop 91 too, which is now cf15b0683c. So the rows and their pictures both stay while the list is read again.
  - Ten of Software’s tests were red when this change and the menus (T3035) came together. The cause was a test’s helper; it is repaired, and all 325 pass.
- 2027-01-01T13:10Z On main with desktop 91 (761176395b), green on both processors. It comes to people with image 41, where it is looked at.
- 2027-01-01T15:49Z Seen on image 41, x86_64 hosted (runs 53157809326, 53157813124): in a new account Software shows 135 apps with 'More apps are still loading.', then 3,506 without a press. With no network it says to connect, and the apps appear about 75 s after the network is back, window untouched.
- 2027-01-01T15:49Z checked: The apps of a source that arrives late appear without a press, and the sentence goes
- 2027-01-01T15:49Z checked: Seen on an installed image, in a new account
- 2027-01-01T16:33Z checked: A test gives each of the service’s reasons, and the sentence fits it
- 2027-01-01T16:33Z done

## Result

Software says that a source is still loading while it is, and that there is no network where there is none. The apps appear by themselves, and their pictures stay. Seen in a new account on an installed image 41 on x86_64, with and without a network.
