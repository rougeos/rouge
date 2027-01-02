---
id: T3246
title: Terminal: no second shell beside one that did not answer in time
status: in-progress
owner: apps-coordinator
area: apps
created: 2027-01-02
updated: 2027-01-02T10:49Z
parent: T3216
---

## Goal

Terminal starts no second shell beside one that did not answer in time.

On a busy computer the list of sessions can miss one. The system now names such a session (T3216, image 49). While there is one, Terminal waits a moment and asks again, in place of starting a shell by itself.

It does not wait for ever: after about ten seconds the usual page with the button shows.

## Done when

- [ ] While an environment has an unanswered session, Terminal starts no shell by itself and asks again
- [ ] When it answers, it is shown; when it ended, the first shell starts; after about ten seconds the page with the button shows
- [ ] An older system without the field behaves as today
- [ ] Tested on both processors, and seen on an image that has the field

## Log

- 2027-01-02T10:44Z started
- 2027-01-02T10:49Z Built on kit/t3246-unanswered: Terminal asks again every 2 s, for about 10 s, before a first shell or before it drops a kept pane whose session is unanswered. Types and 176 Terminal tests pass here; 7 of the 8 new screen tests fail without the change. Next: hosted runners on both processors.
- 2027-01-02T10:49Z Hosted jobs started at 8634cb7e5c: Terminal tests, types and the panels and keys window checks, arm64 gh-53286887230, x86_64 gh-53286897370.
