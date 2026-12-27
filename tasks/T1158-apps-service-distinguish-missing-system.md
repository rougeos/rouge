---
id: T1158
title: Apps service — Distinguish missing system apps from an unreadable inventory
status: done
owner: t807-apps-service
area: os
created: 2026-12-24
updated: 2026-12-24T02:53Z
parent: T1156
---

## Goal

The T1142 repair keeps account apps available when the system installation cannot be read. T1156 found that List then treats the missing information as proof the app is absent from the image. For a known account copy, a different catalog build changes from an uncertain update to an available one. An image-only app can also appear eligible in Look.

Preserve the repair for account apps. Let consumers distinguish incomplete coverage from a known empty installation. Agree the response with Kit and Apps.

## Done when

- [x] Check absent, readable and unreadable image installations, with and without an account copy. Preserve known account results. No uncertain update or install eligibility should be presented as certain.
- [x] Check Look independently of List, including a change between them. Document what older clients can safely consume and tell Kit and Apps how to use it.

## Log

- 2026-12-24T01:42Z started
- 2026-12-24T01:42Z assigned: t807-apps-service
- 2026-12-24T01:42Z Agreed. It uses the contract's first rule, a field left out with the reason beside it, in the same branch as T1142.
  - List: in_image left out with in_image_missing not-known; update for another build left out with update_missing not-known.
  - Look, for an app that is not in the account: can left out with can_missing not-known.
  - Access for an id in neither place: could not be read, instead of unknown app.
  - An image without apps is known and empty, and its answers do not change.
- 2026-12-24T01:43Z Changed after Kit's answer: the reader on main refuses a list whose row lacks in_image, so the rows keep it.
  - List gets one field at the top, always there: image_apps, known or not-known. With not-known, in_image false means not seen.
  - The rest stays as agreed: update_missing and can_missing not-known, and Access's general error.
- 2026-12-24T01:45Z Written on base/apps-service-answers, in the same push as T1142. Not on an image yet.
  - List has one new field, always there: image_apps, known or not-known. A row keeps in_image as a boolean.
  - While it is not-known: another build of an app has update_missing not-known, the same build stays false; Look leaves can out with can_missing not-known for an app that the account does not have; Access gives Failed for one that is in neither place.
  - An image without apps is known: today's answers gain that one field and nothing else.
  - Unit tests (39 and 2) and clippy pass, with the image's folder missing, empty and broken, with and without the app in the account. F14 asks the same of a broken stand-in; two new examples for Kit's tests. The exact answers went to Kit and Apps.
- 2026-12-24T01:50Z Pushed with T1142 (690c52fa4), full run 51485988783. In a VM F14's checks of it held, with a broken stand-in for the image's apps. Kit's reader (27948c9c3) passes with the interface file and the two examples, as its author says.
- 2026-12-24T02:53Z Read by the coordinator in the same run; lands on main now.
- 2026-12-24T02:53Z checked: Check absent, readable and unreadable image installations, with and without an account copy. Preserve known account results. No uncertain update or install eligibility should be presented as certain.
- 2026-12-24T02:53Z checked: Check Look independently of List, including a change between them. Document what older clients can safely consume and tell Kit and Apps how to use it.
- 2026-12-24T02:53Z done
