---
id: T3129
title: Environments: the kit's calls follow each change by themselves
status: in-progress
owner: kit-coordinator
area: kit
created: 2027-01-01
updated: 2027-01-01T23:22Z
parent: T3127
---

## Goal

The owner, 2027-01-01: “When I rename an env in settings, it doesn't rename instantly in terminal. We need to make sure that these things stay in sync.”

OS adds a stream of changes to the environments' service (T3127), and the apps use it (T3128). Between them is `@rouge-kit/system/environments`: its list and its links read the stream, so that an app keeps the call it has and gets each change.

It begins when OS has settled the method's name and form.

## Done when

- [ ] A rename, a new or removed environment and a changed color are in Terminal and Settings at once, without a press
- [ ] On an image without the stream the calls work as before
- [ ] At rest nothing wakes up

## Log

- 2027-01-01T22:04Z The form is settled by all three: Watch() with varlink's more, an answer at once and one after each change, which only says to read again. Work begins on kit/t3119-helpers
- 2027-01-01T22:04Z assigned: kit-coordinator
- 2027-01-01T22:05Z started: Agent started: after the repair of the helpers' tests, on the same branch
- 2027-01-01T22:17Z Done on kit/t3119-helpers, 234a228014: where there is no requests file, links.list and developmentEnvironments.list follow Watch over one connection; no timer at rest; not asked again on an image without it. Tested against the stand-in; a hosted Linux run is going (gh-53208157995). Not tried against the real service
- 2027-01-01T22:40Z kit/t3119-helpers at 70e85ffc52. Hosted Linux at eafc98c9ef (gh-53209667495): system 802 pass, 1 skipped; the four changed files 200 times, 8 at once, none red. 70e85ffc52 adds one test (Developer Mode through Watch) and a line in the changes entry, run on the Mac. Developer Mode was already in the list (T3047). Not tried against the real service
- 2027-01-01T23:22Z On main with desktop 95 (238692235e); its whole run was green on both processors (53209731947). Open until it is seen on an image
