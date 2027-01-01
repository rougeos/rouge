---
id: T3123
title: Settings and Task Manager: a quick reopen keeps the saved window, and search finds accents in either form
status: in-progress
owner: apps-coordinator
area: apps
created: 2027-01-01
updated: 2027-01-01T21:49Z
parent: T3120
---

## Goal

Two faults that the reading of T3120 found in the code. Nobody has reported either.

Settings and Task Manager ask once for their window's database. When the last start is still ending, the answer is that it is in use, and the app then starts without its saved page, size, search or order, and saves none for that run. The guide says to ask again for a while, and Terminal does.

The search fields of Notes, Settings and Task Manager compare text without bringing it to one Unicode form. A name whose accents are stored apart from their letters is not found by typing it. Software and Files do it right.

## Done when

- [ ] Settings and Task Manager ask again while the database is in use, without holding up what the start has to answer, each with a test that fails without it
- [ ] Notes, Settings and Task Manager find a name in either form, by one function that Software shares, each with a test that fails without it
- [ ] On main with a desktop build
