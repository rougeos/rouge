---
id: T2685
title: Web view: a page lives apart from the view that shows it
status: in-progress
owner: kit-coordinator
area: kit
created: 2026-12-30
updated: 2026-12-30T10:08Z
parent: T503
---

## Goal

In our browser a tab keeps its page, its history and what was typed in it while the layout around it changes. Today a page belongs to the view that shows it, and goes with it.

This is the first part of the agreed design (kit/docs/proposals/web-view-component.md, T1658): a page is an object, and a view shows it.

## Done when

- [ ] openWebPage, useWebPage, useWebState and WebView with a page do what the design says, for going to an address, back, forward, reload, stop and close
- [ ] The same page goes from one view to another with its history, its scroll place and a half-written form
- [ ] A page that no view shows stops drawing, and draws again when it is shown
- [ ] What a page opens by itself is offered to the app, and refused where nobody takes it
- [x] Cosmos opens a page and goes Back with it, on Linux on both processors

## Log

- 2026-12-30T02:13Z started
- 2026-12-30T02:14Z Apps runs the real Cosmos trial (a link, then Back) on both Linux processors on the first usable branch, before this is closed.
- 2026-12-30T02:23Z The coordinator has read the first state (2a92dcb661): the interface is as the design has it. Apps begins its trial on that commit.
- 2026-12-30T02:24Z Note for whoever runs T2686 or T2342 in this session: the agents share one scratchpad folder, and a helper script of one name there was overwritten by another agent. Mine ran another's edits in my worktree (caught and thrown away; my commits hold none). Check that your worktree has no edits of another task, and keep scripts in your own worktree's build/.
- 2026-12-30T02:29Z First usable state is pushed: kit/t2685-web-page at fda86cb3bd (types and unit tests green; the behaviour part and the real-engine check are still running). Names and state fields are as at 2a92dcb661; onNewPage has been added since. For an app:
  - ```tsx
  - const page = openWebPage({ address: "https://example.org/", onClosed: () => remove(tab) });
  - const { address, title, isLoading, canGoBack, canGoForward, pending, error, life } = useWebState(page);
  - page.go(next); page.back(); page.forward(); page.reload(); page.stop(); page.close();
  - // The same live page moves: take it from one layout and put it in the other.
  - return isSideways ? <SideTabs><WebView page={page} label={title} /></SideTabs>
  - : <TopTabs><WebView page={page} label={title} /></TopTabs>;
  - ```
- 2026-12-30T02:31Z Repaired for Apps: f0349dfd5c on kit/t2685-web-page (Errorcode::ABORTED). The engine's program is being compiled on both processors: gh-52663474606 (arm64), gh-52663495932 (x86_64). Result follows.
- 2026-12-30T02:43Z f0349dfd5c compiles and builds the engine's program on arm64 (gh-52663474606) and x86_64 (gh-52663495932). Real-engine check of the move, hide and Back is running.
- 2026-12-30T02:47Z checked: Cosmos opens a page and goes Back with it, on Linux on both processors
- 2026-12-30T02:47Z Apps' trial passed with the real engine on both Linux processors at f0349dfd5c (runs 52664454371 arm64, 52664452535 x86_64): a link, Back, Forward, Reload, a slow address and Stop. The slow address stood beside the old page until Stop.
- 2026-12-30T02:54Z Full kit run with x86_64 on 917133+ (run 52666481216). Faults: all 12 of the page object's unit faults and 3 Rust ones seen red locally; behaviour and real-engine faults running (gh-52666452459, 52666465659, 52666477681).
- 2026-12-30T03:43Z Real engine on arm64 (gh-52670920690, 4d355bbf71): move with history, scroll and typed form, hide and draw again, Back and Forward, new window refused and taken: 0 failed. Behaviour faults seen red (gh-52667934763, 52666465659, 52666477681). kit/joint-78 joined (602ebb9906) for its fs-volumes fix; full run with x86_64 again: 52673217133. Found, without this task's change too (gh-52670931134): a wheel notch from the checks' pointer reaches the real engine's page neither as a wheel event nor as a scroll.
- 2026-12-30T03:55Z Real engine on x86_64 as well (gh-52670890008, 4d355bbf71): 0 failed.
- 2026-12-30T04:33Z Head 75783065ff: useWebPage checked too and seen red (gh-52678749286, 0 failed as it is). Full run 52673217133: all arm64 jobs passed (unit-first once failed in shell-app-menus, not this task's, passed on rerun); x86_64 jobs still running. Session rotated: a fresh agent reads them and reports.
- 2026-12-30T04:53Z The four pieces of the web view (T2342, T2685, T2686, T2692) are being joined into one branch, kit/engine-line, on top of the 79th build. They are checked and landed together.
- 2026-12-30T04:53Z Run 52673217133 read job by job: 40 jobs on arm64, x86_64 and macOS, no failure. The commits after it only change tests.
- 2026-12-30T06:22Z Joined with the other three web view pieces on kit/engine-line (a797838ef0). The real-engine checks of all four passed on hosted arm64 and x86_64. The branch is not landed.
  - One strokes check failed on x86_64 in the branch's own run; a fix to the check (4fb0ef731b) is being rerun.
- 2026-12-30T06:26Z First outside reading: a page that is hidden, offered or sent to two addresses in a row has three small repairs coming before it lands.
- 2026-12-30T10:08Z On main with the 80th build of the desktop (2ccd649152). The full runs were green on both processors.
