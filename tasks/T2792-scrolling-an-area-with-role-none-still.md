---
id: T2792
title: Scrolling: an area with role none still takes a drag
status: in-progress
owner: apps-t2792
area: kit
created: 2026-12-30
updated: 2026-12-30T17:24Z
---

## Goal

Found with T2778: a `<scroll>` given `role="none"` takes no drag, without a word in the log. An empty list did not stretch for that reason.

Nothing shipped depends on it today; the empty list leaves the role out. An app's author would not guess it.

## Done when

- [ ] A scroll area with role="none" scrolls and stretches under a trackpad and a touch drag as one without a role does, or the type refuses that role on it and the scrolling page says why
- [ ] A check covers it

## Log

- 2026-12-30T17:16Z started: Apps is carrying this for Kit on kit/t2792-scroll-role. Compare touch and trackpad input with and without an explicit role. Keep the accessibility intent and test the difference. Kit reviews and lands.
- 2026-12-30T17:20Z Pushed the first test in b649bc64cb. It measures the drawn content through Kit’s backend with real touch phases and precise trackpad events, independently of the accessibility tree.
  - The earlier bounce check measures the empty text through accessibility. I am comparing the two readings.
- 2026-12-30T17:22Z The pin adds a scroll offset to child positions in the accessibility tree. It subtracts that offset on the parent, but role none omits that parent.
  - Hosted trials 52801140259 and 52801221744 are comparing the two readings. Build 82 has the same geometry code.
- 2026-12-30T17:23Z blocked: Waiting on hosted probes 52801140259 and 52801221744 to confirm where the drag disappears.
- 2026-12-30T17:23Z unblocked: Hosted 52801140259 confirmed that both inputs already work. With or without the role, a 100 pt drag moved long content 100 pt and stretched short content 46.48 pt. With role none the accessibility tree reported zero movement for both. Asked the coordinator to route the separate geometry fault to Kit.
- 2026-12-30T17:24Z I compared the arm64 geometry with the accessibility tree and filed T2801 for the missed movement. Keep the direct scrolling check in T2792.
