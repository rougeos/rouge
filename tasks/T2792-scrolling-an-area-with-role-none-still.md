---
id: T2792
title: Scrolling: an area with role none still takes a drag
status: done
owner: apps-coordinator
area: kit
created: 2026-12-30
updated: 2026-12-30T23:23Z
---

## Goal

Found with T2778: a `<scroll>` given `role="none"` takes no drag, without a word in the log. An empty list did not stretch for that reason.

Nothing shipped depends on it today; the empty list leaves the role out. An app's author would not guess it.

## Done when

- [x] A scroll area with role="none" scrolls and stretches under a trackpad and a touch drag as one without a role does, or the type refuses that role on it and the scrolling page says why
- [x] A check covers it

## Log

- 2026-12-30T17:16Z started: Apps is carrying this for Kit on kit/t2792-scroll-role. Compare touch and trackpad input with and without an explicit role. Keep the accessibility intent and test the difference. Kit reviews and lands.
- 2026-12-30T17:20Z Pushed the first test in b649bc64cb. It measures the drawn content through Kit’s backend with real touch phases and precise trackpad events, independently of the accessibility tree.
  - The earlier bounce check measures the empty text through accessibility. I am comparing the two readings.
- 2026-12-30T17:22Z The pin adds a scroll offset to child positions in the accessibility tree. It subtracts that offset on the parent, but role none omits that parent.
  - Hosted trials 52801140259 and 52801221744 are comparing the two readings. Build 82 has the same geometry code.
- 2026-12-30T17:23Z blocked: Waiting on hosted probes 52801140259 and 52801221744 to confirm where the drag disappears.
- 2026-12-30T17:23Z unblocked: Hosted 52801140259 confirmed that both inputs already work. With or without the role, a 100 pt drag moved long content 100 pt and stretched short content 46.48 pt. With role none the accessibility tree reported zero movement for both. Asked the coordinator to route the separate geometry fault to Kit.
- 2026-12-30T17:24Z I compared the arm64 geometry with the accessibility tree and filed T2801 for the missed movement. Keep the direct scrolling check in T2792.
- 2026-12-30T17:25Z Added checks for role omission, visible children and release in bcf43eb6ef. Started arm64 52801975311 and x86_64 52801975727, with a deliberate loss of bounce after the arm64 check.
  - The empty-state probe showed movement but missed its peak by comparing the absolute clock with the sample duration. Repeating with the elapsed time.
- 2026-12-30T17:25Z blocked: Waiting on the two hosted regression runs and the empty-state retest 52802049103 before the Kit workflow.
- 2026-12-30T17:30Z unblocked: The regression passed on arm64 52801975311 and x86_64 52801975727. Disabling stretch only for role none in the arm64 trial then failed the check as intended.
- 2026-12-30T17:30Z On the empty List and Table, arm64 52802049103 drew 60.11 pt and 59.30 pt of travel with or without the role and returned to rest. The control with bounce off stayed put.
  - The accessibility tree saw 60.1 pt and 59.3 pt with the role omitted and 0 pt with role none. T2801 tracks that fault. Keeping the role off the empty state.
- 2026-12-30T17:30Z checked: A scroll area with role="none" scrolls and stretches under a trackpad and a touch drag as one without a role does, or the type refuses that role on it and the scrolling page says why
- 2026-12-30T17:30Z checked: A check covers it
- 2026-12-30T17:30Z Pushed 44a2a843ac for the Kit workflow. Only a comment and the scrolling page and change note followed the two hosted runs. No API, product behavior or renderer pin changed.
- 2026-12-30T17:30Z blocked: Kit workflow 52802903494 is running on 44a2a843ac. The branch merges cleanly in a dry check with joint-82 at 771f99a111.
- 2026-12-30T17:39Z Read the workflow logs at 9 minutes. All 160 backend tests passed, including scroll_with_role_none. The component structure check, typecheck and both Clippy stages passed. Other jobs are still running.
- 2026-12-30T17:53Z Read the conformance log from 52802903494. The horizontal bar and all three bounce checks ran and passed, including the empty List and Table returning to rest in both directions.
- 2026-12-30T17:56Z unblocked: Kit workflow 52802903494 passed on 44a2a843ac. The arm64 workflow included all 160 backend tests, the conformance checks and component structure. The macOS job passed. x86_64 ran the focused backend test separately.
- 2026-12-30T17:56Z Ready for Kit review and landing in desktop 82 from kit/t2792-scroll-role at 44a2a843ac. This covers real movement and the role’s omission. T2801 remains open for child positions in the accessibility tree.
- 2026-12-30T17:58Z assigned: apps-coordinator
- 2026-12-30T17:58Z Apps checked the signed head and all 23 job logs in 52802903494. The role test, 160 backend tests, horizontal scrollbar and three bounce cases passed. Six unrelated arm64 cases had no verdict (T2668 and T2800). The focused test passed separately on x86_64. The inaccurate accessible positions remain in T2801.
- 2026-12-30T17:58Z blocked: Kit to review and land kit/t2792-scroll-role at 44a2a843ac in desktop 82. The branch adds checks and guidance. Touch and trackpad movement already work.
- 2026-12-30T18:54Z blocked: Kit joined 44a2a843ac in desktop 82 at 342a3ecbbf. Waiting for the full build checks and landing. T2801 tracks the accessible positions separately.
- 2026-12-30T18:54Z Read and accepted by the framework's coordinator; joined into the branch of the desktop's 82nd build (7748660cf8). Its early full runs on both processors go now: 52817658088, 52817662387.
- 2026-12-30T23:23Z unblocked
- 2026-12-30T23:23Z done

## Result

On main with the desktop's 82nd build (3fe5ae3bbe), checked on both processors. It reaches a computer with the image that takes this build.
