---
id: T979
title: Store — Match the app page to the catalog after a refresh
status: done
owner: Store catalog agent
area: apps
created: 2026-12-23
updated: 2026-12-23T19:13Z
parent: T508
---

## Goal

A search result can point to the default branch while the service now offers a different build. A page should never borrow a different branch’s description or pictures. Keep the original source and app ID through a refresh.

Connect the offline result from T889 and the T508 branch trial to the current Store controller in a generated test. The service supplies the final branch and commit. Use local data only. T892 and T893 cover caching between launches and loading external pictures.

## Done when

- [x] Check one app in two sources with different defaults, a changed branch for the same ID, a missing exact bundle, a disabled source and a late answer during refresh. Show which description, offer and installed copy belong to each state.
- [x] Repeat a catalog replacement at the same path and timestamp. Count List, Look and Access calls. No request per search result or network lookup on an automatic reread.
- [x] Review the evidence with the current Store code. Put any change for the shipped controller through both Linux targets. Keep the registered design and the real install check separate.

## Log

- 2026-12-23T19:11Z started
- 2026-12-23T19:12Z T508 keeps one winning branch per source and ID. A later Look can name another branch whose metadata was discarded. The current Store preserves source and ID, retires stale reports and defers Look after refresh. Testing a separate exact bundle lookup over generated local entries.
- 2026-12-23T19:13Z A local socket replay at 5762ec473 returned 5,404 generated search hits after one List. The two sources selected preview and stable by default. Nondefault stable and beta offers matched their own descriptions and local art labels. A beta with only the wrong architecture, ID or source kept its offer without metadata. The installed account copy remained on its own release branch.
- 2026-12-23T19:13Z checked: Check one app in two sources with different defaults, a changed branch for the same ID, a missing exact bundle, a disabled source and a late answer during refresh. Show which description, offer and installed copy belong to each state.
- 2026-12-23T19:13Z Two replacements reused the path and timestamp. The older read was superseded. An explicit page reread showed the third edition even at the same branch and commit. A late Look connection closed during refresh. A disabled source retained selection and installed access only.
  - Across all cases, five List, eight Look including one canceled, five Access and three explicit Refresh calls. Each automatic reread used List and Access only.
  - Sent the trial for review. The smallest change is a current exact bundle lookup in the catalog reader alongside default search. No controller or shipping changes. Cache and external pictures remain open.
- 2026-12-23T19:13Z checked: Repeat a catalog replacement at the same path and timestamp. Count List, Look and Access calls. No request per search result or network lookup on an automatic reread.
- 2026-12-23T19:13Z blocked: Awaiting Apps review of the scratch trial. No shipping code changed.
- 2026-12-23T19:13Z unblocked
- 2026-12-23T19:13Z Reviewed the replay and the two Store controllers at 5762ec473. The trial reused the source path and service timestamp. The delayed read could not replace the new text. The local labels stand in for artwork.
  - Keep the service’s exact branch for the page. The search result only supplies the source and app ID. The automatic reread sent no Look. The reader and live sandbox remain separate.
- 2026-12-23T19:13Z checked: Review the evidence with the current Store code. Put any change for the shipped controller through both Linux targets. Keep the registered design and the real install check separate.
- 2026-12-23T19:13Z done

## Result

An offline replay using the Store’s controllers returned 5,404 listings with one inventory call. A change of branch showed the corresponding local details or left them absent. The installed copy kept its own access report. A delayed lookup and an older catalog read were both discarded.

The replay changed no shipped code. T508 tracks the real source and app page.
