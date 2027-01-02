---
id: T3123
title: Settings and Task Manager: a quick reopen keeps the saved window, and search finds accents in either form
status: done
owner: apps-coordinator
area: apps
created: 2027-01-01
updated: 2027-01-02T03:05Z
parent: T3120
---

## Goal

Two faults that the reading of T3120 found in the code. Nobody has reported either.

Settings and Task Manager ask once for their window's database. When the last start is still ending, the answer is that it is in use, and the app then starts without its saved page, size, search or order, and saves none for that run. The guide says to ask again for a while, and Terminal does.

The search fields of Notes, Settings and Task Manager compare text without bringing it to one Unicode form. A name whose accents are stored apart from their letters is not found by typing it. Software and Files do it right.

## Done when

- [x] Settings and Task Manager ask again while the database is in use, without holding up what the start has to answer, each with a test that fails without it
- [x] Notes, Settings and Task Manager find a name in either form, by one function that Software shares, each with a test that fails without it
- [x] On main with a desktop build

## Log

- 2027-01-01T21:49Z Started: worktree and branch kit/t3123-reopen-search from origin/main (desktop 94).
- 2027-01-01T22:10Z Committed and pushed kit/t3123-reopen-search: both apps ask again for a window database in use, and search uses Kit's new searchKey. New tests fail without the change. Local types, tests of the four apps and intl, and translation check pass.
  - Typing with 2,000 notes, CPU time a key: 52 to 53 ms in search, 67 to 72 ms editing with a search on.
  - It joins with origin/main and the T3115 branch. With the T3099 branch, notes.tsx conflicts in two places (its lines sit next to ours); the joined result was tried and its 69 Notes tests pass.
- 2027-01-01T22:24Z Hosted runs of both pieces passed on both processors (gh-53208457486, gh-53208470011). Trial with a real second process holding the database: on main both apps answered after 53 ms without the saved window. Now they answer with it about 5 to 25 ms after the holder lets go, and give up after about 6.1 s if it never does.
- 2027-01-01T22:24Z checked: Settings and Task Manager ask again while the database is in use, without holding up what the start has to answer, each with a test that fails without it
- 2027-01-01T22:24Z checked: Notes, Settings and Task Manager find a name in either form, by one function that Software shares, each with a test that fails without it
- 2027-01-01T22:32Z In desktop 95, whose whole run has started (kit/joint-95 at a6b42a5de7). Compared by the coordinator: Notes there is the same as in our own join.
- 2027-01-01T23:23Z On main with desktop 95 (238692235e; kit 53209731947 and desktop 53209782582, both processors, no failure).
- 2027-01-01T23:23Z done
- 2027-01-01T23:23Z checked: On main with a desktop build
- 2027-01-01T23:57Z Image 43, x86_64 VM: the forgetting did not happen. 26 quick reopens of Settings and Task Manager kept page, sort, search and size (gh-53212182709, gh-53215110860).
- 2027-01-02T02:10Z Image 45's full run met this change in one of its own tests: a stand-in for the package of texts did not have `searchKey`. The apps service and Software were not at fault. The stand-in now has every name that the files import.
- 2027-01-02T03:05Z On the build of 53219419430, x86_64 VM (gh-53238267465): Quit and reopen right after kept the page and window size, Settings 8 of 8 and Task Manager 8 of 8 (0.5 to 1.5 s after Quit). Not reproduced.
