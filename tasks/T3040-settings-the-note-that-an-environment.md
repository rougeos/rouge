---
id: T3040
title: Settings: the note that an environment still uses the old folders goes away by itself
status: done
owner: apps-coordinator
area: apps
created: 2027-01-01
updated: 2027-01-01T16:33Z
parent: T3015
---

## Goal

After the folders of an environment are changed, Settings says that what runs there keeps the old ones until it is opened again. Settings remembers this by itself, so the note stays after the new folders are in use (seen on image 39, on arm64), and is missing when Settings is opened anew.

From image 41 the system says it for each environment in its list (T3015). Settings is to show the note from that. On an older image, where the system does not say it, the note works as it does today.

## Done when

- [x] With the system’s word, the note comes and goes with it, also in a Settings opened anew
- [x] Without it, nothing changes from today
- [x] Seen on an installed image from 41 on

## Log

- 2027-01-01T11:40Z started: Kit’s half is dd45a13a3d on kit/joint-91.
- 2027-01-01T11:43Z Pushed kit/t3040-restart-note at 155b81c74c, from kit/joint-91: the note follows the list's word where it gives one.
  - The two new tests fail without the change; Settings 161 of 161 and types pass.
  - Hosted runs 53133526135 (arm64) and 53133535932 (x86_64) started: Settings tests and the two Settings window parts.
  - kit/t3016-restart conflicts with it in useEnvironments.ts; a resolution tried in a throwaway passes 170 of 170.
- 2027-01-01T11:56Z I read both hosted runs at 155b81c74c: arm64 53133526135 and x86_64 53133535932 passed. Each ran 161 Settings tests and the window parts settings and settings-header, with no FAIL, SKIP or UNJUDGED line. Seeing it on an installed image from 41 on is left.
- 2027-01-01T11:56Z Read and accepted by the coordinator: 155b81c74c, green on both processors (53133526135, 53133535932). With Kit for desktop 91. Left: an installed image from 41 on.
- 2027-01-01T11:59Z In desktop 91, which Kit closed at 48317fb163. Its full check is running. It comes to people with image 41.
- 2027-01-01T12:24Z From image 41 the system says by itself whether an environment needs a restart (T3015). Changing the folders back, or Stop, clears it.
- 2027-01-01T13:10Z On main with desktop 91 (761176395b), green on both processors. It comes to people with image 41, where it is looked at.
- 2027-01-01T16:01Z Seen on image 41, x86_64 hosted (run 53160458335): with a shell running, adding a folder brings 'Restart this environment to apply your folder changes.', taking it back removes it, Settings opened anew shows it, and it goes when the shell ends or after 'rouge-env stop' with the page left open.
- 2027-01-01T16:01Z checked: With the system’s word, the note comes and goes with it, also in a Settings opened anew
- 2027-01-01T16:01Z checked: Seen on an installed image from 41 on
- 2027-01-01T16:33Z checked: Without it, nothing changes from today
- 2027-01-01T16:33Z done

## Result

An environment’s page says that it needs a restart exactly as long as that is so, also in Settings opened anew. Seen on an installed image 41 on x86_64.
