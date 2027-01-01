---
id: T943
title: Files — Show links in Open and Save and navigate to a linked folder
status: in-progress
owner: Files dialogs agent
area: apps
created: 2026-12-23
updated: 2027-01-01T15:21Z
blocked: Waiting for the live chooser in T659 and the installed portal check with T935 and T941.
parent: T659
---

## Goal

Kit T935 expects file links to be visible but disabled in Open and Save. A person can navigate through a folder link and see the real destination.

Files currently knows that a row is a link. The row alone does not say what it points to. Check the Kit interface for navigating without silently changing what a person confirms.

## Done when

- [x] Keep links to files visible and disabled. Never select one or replace it with Save. Check broken links and loops in a generated folder.
- [x] Open the real destination of a folder link and show its name and location. Preserve the Save draft and navigation history. Check inaccessible targets and a late answer when changing folders.
- [ ] Review the chooser with T935 and T941. Check the look with the owner through T659 and run both Linux targets before landing any production change.

## Log

- 2026-12-23T17:42Z started
- 2026-12-23T17:43Z Kit T935 says folder links await support from the Files list. FolderCache deliberately opens directory components without following links. Kit fs has no public folder-link resolution API.
  - Trying a generated Home only, resolving an explicitly activated folder link into exact directory keys, then passing the destination to the current navigation controller. No grants, broad link traversal or UI changes.
- 2026-12-23T17:45Z Linux arm64 trial with a generated Home, T936 dialogRequest and fileRequests, and the real useNavigation controller. The model kept all 16 link rows visible and out of the selection. T936 rejected forced link choices and both Save and Replace on link names.
  - The view moved to Projects/Actual with title Actual. Back restored the prior search, Forward returned to the destination, and the draft survived. Raw byte names stayed distinct from literal escapes.
  - Broken, cyclic and mode-000 links returned ENOENT, ELOOP and EACCES. Late answers were ignored after navigation, another activation, cancellation, editing, search, re-targeting a link or replacing a folder. The prototype opens no UI and production checks remain open.
- 2026-12-23T17:46Z Twelve repeat runs passed all 15 groups of nonvisual checks, with zero generated Home handles at the delayed answer and at completion.
  - The minimum Files change is an explicit, cancelable link resolution from a displayed row, then navigation by the verified real child keys. Keep general no-follow checks intact. Table.isDisabled excludes selection, but Table.onOpen only promises selected rows. An accessible way to enter a folder link needs review with Kit.
  - The trial and reproduction are under build/t943. The design, actual chooser integration and both target checks stay open.
- 2026-12-23T17:46Z blocked: The nonvisual trial is complete. Waiting for Apps and Kit to review folder-link activation and the T659 design before production work.
- 2026-12-23T17:47Z Kit T947 is checking keyboard and accessible activation. A folder link may be highlighted for navigation. Activating it or using Open on it alone should show the real folder. A mixed selection containing a link cannot be confirmed. Links to files remain disabled.
  - The trial kept all links out of the selection. Confirm the production behavior once Kit reports what Table does for each activation.
- 2026-12-23T17:49Z The table uses the dialog default button for Return. A screen reader press selects a row. The separate Open action is with Kit T947. Exclude disabled file links in the Files Select All command too, since its handler currently collects all row keys. T936 checks each row’s kind again at confirmation.
- 2026-12-23T17:52Z Kit checked with an actual Linux assistive client. A press selects, a double press opens and Return invokes the default button. The named Open action and reporting disabled and selectable rows are Kit work. The Files pattern is unchanged.
- 2026-12-23T18:50Z Kit T947 confirmed that a press selects and the accessible Open action selects then activates. Supply onOpen at the first render. Use the same rule for Return through the default button. A single folder link navigates, mixed links cannot confirm, and Files must omit disabled rows in its own Select All.
  - The Linux check used the Kit example. The actual Files chooser and design review remain open.
- 2026-12-23T18:51Z unblocked
- 2026-12-23T18:51Z Rehearsing the new Kit guidance with generated Linux links. Keeping selection distinct from activation and checking delayed target changes before navigation.
- 2026-12-23T18:53Z On the newer Files request from T966, 10 of 16 generated links were selectable for navigation. Selecting alone left the folder unchanged. Same-turn selection and Open reached the verified destination, as did Return. Select All excluded six disabled links, including a broken target, loop and inaccessible directory. Eight stale activations did not navigate. Checking a folder becoming a file during activation and the cost of classifying only visible keys.
- 2026-12-23T18:54Z Five repeats passed all 18 nonvisual groups on Linux arm64. A folder link that became a file during activation could neither navigate nor confirm. Disabling it left the old key in the request until explicitly cleared. Keep that action blocked when reconciling the selection.
  - The generated 240-link listing was ready in 1.26 ms. With two concurrent walkers, 24 visible links cost 3.86 ms median versus 35.52 ms for all 240 over six alternating passes. Kit already reports visible keys. The missing fact is which exact link keys safely navigate inside Home, with a fresh check of the destination on activation. Shared findings with Apps.
- 2026-12-23T18:54Z blocked: Awaiting Apps and Kit review of link classification and navigation. Production, T659 design and both-target checks remain open.
- 2026-12-23T18:55Z Reviewed all 18 groups and the measurements. T976 asks Kit who will supply the folder lookup. The old link key can remain selected after the target becomes a file. Clear the invalid choice and require a new action. Never confirm the remaining subset automatically.
- 2026-12-23T18:55Z blocked: Kit T976 covers the source of link targets. The visual design, real keyboard and assistive activation and both target checks remain with T659 and T943.
- 2026-12-23T18:57Z Kit assigned T976 to t641-rename. Agreed on a cancellable lookup of visible links inside Home, with a fresh single lookup on activation. Work on the request controller can proceed against a stand-in before the Kit operation is available.
- 2026-12-23T18:58Z unblocked
- 2026-12-23T18:58Z Starting the nonvisual chooser controller on 3818613bc with a supplied T976 lookup only. Existing general no-follow navigation and the live app will remain unchanged.
- 2026-12-23T19:03Z First injected controller run passed 54 Linux arm64 request and navigation checks using real directory handles. It covered a transient destination failure then explicit retry with the selection unchanged, an empty path for Home, cancellation and stale choices. Production still has no link lookup. Extending the focused scratch checks to batch boundaries and byte keys.
- 2026-12-23T19:06Z The single-link check now runs before any destination listing. A changed answer made zero destination reads and cleared the choice. A transient listing failure required a fresh explicit Return and then entered Home.
  - Three Linux arm64 runs passed 57 checks each, including a held lookup during refresh, delayed activation after cancellation, exact byte keys and 257 visible links split into 256 and one. Files type checking passed. The existing Mac suites passed 47 with three Linux skips.
  - Both unsigned patches replayed byte for byte on 3818613bc. The seven additional nonvisual checks are a separate scratch patch. Kit lookup answers were injected with real directory handles. No UI or production wiring.
- 2026-12-23T19:06Z blocked: Waiting for Apps review and Kit T976. T659 design review and checks on both Linux targets remain open.
- 2026-12-23T19:06Z unblocked
- 2026-12-23T19:06Z Checking Table reports from a child layout effect before parent layout, and folder changes with identical visible keys.
- 2026-12-23T19:07Z Reproduced a missed child layout report before parent layout. Kept the table range as key state independent of path, and the answers tied to the current snapshot. Selection and activation still require current actions.
- 2026-12-23T19:07Z The same child layout check failed on the previous hook and passed after the change. Two reports covered an initial range, a sort and a second folder with the same keys. The second folder used its own target and rejected the earlier actions.
  - Three Linux arm64 runs passed 58 checks each. Files type checking and 47 Mac checks passed with three Linux skips. Both patches replay exactly.
  - The later chooser must pass onRowsInView from the first render, keep the dialog controller mounted across visits, and use the same exact keys for the table, selection, Select All and activation. The check simulated the child effect without a native table.
- 2026-12-23T19:07Z blocked: Awaiting Apps review and Kit T976. T659 design and checks on both Linux targets remain open.
- 2026-12-23T19:08Z unblocked
- 2026-12-23T19:08Z Apps reviewed the controller and separate nonvisual regression cases. Checking both patches together on the Mac before signing the work branch.
- 2026-12-23T19:08Z Both reviewed patches match. The combined Mac suite had 53 passes, four skips and a timeout on the first classification in the changed-target check. Holding signing and checking the generated fixture.
- 2026-12-23T19:09Z A watcher refresh made the source stale before the lookup in four of ten Mac trials. No lookup ran and the refresh returned the same listing, so no new report arrived.
  - Creating the fixtures before mounting passed ten of ten. Starting the same cache refresh before the display report reproduced ten of ten with those fixtures too. Checking a single bounded wait, without changing timeouts.
- 2026-12-23T19:10Z In scratch, waiting once for an already pending refresh and rechecking the source fixed all 30 Mac trials. The combined checks passed five times on the Mac with 55 passes and four Linux skips, and three times on Linux arm64 with all 59 passing.
  - The added regression starts a refresh before the only display report and verifies the listing was reused. Type checking passed. No timeout changes or signing.
- 2026-12-23T19:10Z blocked: Waiting for Apps review of the additional refresh fix before signing. Kit T976 and T659 remain open.
- 2026-12-23T19:10Z unblocked
- 2026-12-23T19:10Z Apps approved the single-refresh wait. Verifying the combined four files against the tested scratch copy before signing.
- 2026-12-23T19:11Z Signed d385e117851ccfb95c20d664d53cc911c8c6a1e3 locally on kit/t943-files-links over 3818613bcde55e2bf3b9fb5b387950e805a6d159.
  - The four committed files match the tested copy byte for byte. The combined diff before and after signing has SHA-256 e04273de92ae1dc4146732015417e547458c7795f346e4229659dd7c2a235b8d.
  - Final type and diff checks passed. The Mac rerun passed 55 with four Linux skips. Three Linux arm64 runs passed all 59 with the same sources. Kit answers and child layout were simulated. No production UI connection, push or workflow.
- 2026-12-23T19:11Z blocked: Awaiting Kit T976 and chooser design review T659. Real Table integration and both Linux targets remain to check.
- 2026-12-23T19:12Z Verified the signature, parent and four-file change at d385e1178. Kit has an initial implementation in a2b197505. Compare it to the simulated answers in isolation from the design.
- 2026-12-23T19:12Z unblocked
- 2026-12-23T19:12Z Checking the signed controller against the public Kit T976 branch using a scratch overlay and generated data.
- 2026-12-23T19:14Z The public linkedFolders function at a2b197505 assigns directly to the signed Files dependency under strict TypeScript. Kit confirms there is no retained module of this revision. Preparing an isolated hosted replay for review without starting it.
- 2026-12-23T19:14Z Prepared a hosted replay on a joint Files and Kit tree. The strict type check passed and two isolated Linux arm64 dry runs passed 61 cases using real Kit TypeScript with a separate simulated native module.
  - The hosted script requires the native module. It covers ordered answers, loops, missing entries, byte keys, cancellation, an unchanged refresh before and after a lookup, and a retarget before activation. Sent its digest to Apps for review. No hosted run started.
- 2026-12-23T19:14Z blocked: Awaiting Apps review and a joint native run with T976. T659 design and both Linux targets remain open.
- 2026-12-23T19:15Z unblocked
- 2026-12-23T19:15Z Reviewed the exact joint trial. Started gh-51416364979 on arm64 with the signed Files change d385e1178 applied to Kit a2b197505 for the run only. The native module is built from that revision.
  - Check by 19:31 UTC. The design and a real grant stay in T659.
- 2026-12-23T19:21Z The joint arm64 trial gh-51416364979 stopped at the native module. The compiler found two definitions of into_vec at fs.rs line 744. Sent the location and correction to Kit T976.
  - No Files check ran in this job.
- 2026-12-23T19:21Z blocked: Waiting for the T976 native module to compile. The controller and TypeScript assignment passed in isolation.
- 2026-12-23T19:21Z unblocked
- 2026-12-23T19:21Z Verified Kit’s one-line correction in 11e5824d8 and started the same generated Files trial on arm64 in gh-51417713958. Check by 19:38 UTC. Kit has the independent native package run on x86_64.
- 2026-12-23T19:27Z Linux arm64 gh-51417713958 passed 61 of 61 against the T976 native module at 11e5824d8. This includes entering a folder with a byte name and rejecting an indirect link whose destination changed. The test used controlled rows and reported React act warnings.
  - Started gh-51418797263 for x86_64 with the identical Kit and Files inputs. Check by 19:46 UTC. Owner review and real Table integration remain separate.
- 2026-12-23T19:34Z Confirmed 61 of 61 on x86_64 gh-51418797263, including the same native batch, byte name and destination changes as arm64. File links, broken links and loops stayed disabled. Entering a folder link kept the Save draft. A destination change did not open either folder.
  - This exercised the chooser with controlled rows. The scratch fixture reported a React act warning in each run. Clean up that boundary before promoting the trial to a suite. No change is active in the real dialogs.
- 2026-12-23T19:34Z blocked: The controller and native trial passed. Waiting for T976 on main, the T659 design review, actual Table integration and the normal workflow.
- 2026-12-23T19:45Z Integrate the default action from T659 on the focused table. Confirm folder links enter their current destination without granting the link or submitting a Save draft. Kit T1001 covers accessible availability.
- 2026-12-23T20:06Z After T1001 lands, use isOpenable for a navigable folder link. Keep a file link disabled and a selectable document separate from an allowed confirmation. Retain the destination check on entry.
- 2026-12-23T20:14Z Kit T976 now uses 408b0e57a on kit/e-linked-folders. Two checks waiting on the same mount were timing each other. Kit reported 15 passes in 15 attempts after separating the measurements. Waiting for the joint tree and the design review.
- 2026-12-23T20:49Z Compared T976 at 408b0e57a with 11e5824d8 from the Files controller trials. The link lookup, binding and TypeScript interface match. The Rust changes in links.rs are confined to tests.
  - Kit reports 102 checks each on btrfs and ext4 on arm64. The joint x86_64 run, T659 design and real table integration are still needed.
- 2026-12-23T21:48Z unblocked: The current Kit tree includes T976. Combining the existing signed controller d385e1178 with 64db3c63f conflicts in navigation.test.mjs. Resolve on a fresh branch and check alongside the T1069 session contract. The T659 visual review is still open.
- 2026-12-23T21:48Z started: Integrating the signed link controller against Kit T976 on 64db3c63f in a separate worktree. Checking compatibility with T1069 and the chooser default action.
- 2026-12-23T21:51Z Combined the two navigation suites on 64db3c63f. The Linux byte-folder visit test and the signed link tests match their original sources. The first arm64 run passed 144 of 145, with the access-denied case skipped because the account could read the folder.
  - Scoped types and component structure passed. Replacing the temporary link declaration with the public Kit function type and checking the T1069 adapter in a private copy.
- 2026-12-23T21:52Z The public Kit function now supplies its own target type. The T1069 presenter dialog works without result or dispose. Ten generated arm64 cases with real Files sessions and controlled Kit link and pin replies passed.
  - An ordinary folder needs an explicit visit on the focused table. Blind confirmation stayed put in Open and submitted the draft to the current folder in Save. Editing the name alone kept a folder link selected, so confirming navigated. Clearing selection on name edit let the new draft submit in the same folder.
- 2026-12-23T21:54Z Ready for review on kit/t943-chooser-integration at base 64db3c63f. The staged four-file patch has SHA-256 d9b13a77c92f0baa40b46e0a505158a5683a51330abcf86cdb1d295d8b8c1745. Relative to d385e1178 only the injected resolver type and imports changed. Both test sets are intact.
  - With read bypass capabilities dropped, all 145 focused Linux arm64 tests passed. The T1069 review patch 5e090e4ca28b combined cleanly. All 151 focused and ten extra handoff checks passed. Both copies passed Files types and structure.
  - The local host predates the native link lookup. The handoff used the real public Kit wrapper with controlled link and pin replies. T659 still needs the focused default action, Table, owner review and both target checks.
- 2026-12-23T21:54Z blocked: Waiting for Apps review of the combined controller, then both Kit targets. Actual chooser presentation and owner review remain with T659.
- 2026-12-23T21:56Z unblocked: Apps approved the four-file integration patch. Verified the staged patch and tested files before signing locally.
- 2026-12-23T21:56Z Signed 361dae88fc02d81cf4dfd58d5f9935a3f809e30f locally on kit/t943-chooser-integration with parent 64db3c63f9dcf129780f51e6bb2751a65295f701. Verified the signature and clean worktree. No push.
  - All four source hashes match the tested copy. The committed diff matches the reviewed patch byte for byte with SHA-256 d9b13a77c92f0baa40b46e0a505158a5683a51330abcf86cdb1d295d8b8c1745.
- 2026-12-23T21:56Z blocked: Waiting for joint Kit verification on both Linux targets. T659 still covers the real chooser, focused default actions and owner review.
- 2026-12-23T21:57Z Apps verified the signed patch against the earlier controller, the Kit resolver type and both sets of navigation tests. T1072 covers the separate default action and Save draft issue. The link checks used controlled replies.
- 2026-12-23T21:59Z Kit included the controller at d8026bdf7. Verified the full six-file combination with T1069. Scope confirmed for the internal controller only. Keep this task open through the real chooser review.
- 2026-12-23T22:49Z checked: Keep links to files visible and disabled. Never select one or replace it with Save. Check broken links and loops in a generated folder.
- 2026-12-23T22:49Z On main at 1e4a7a1d2 the controller disables file links and checks the destination again on entry. Reviewed the 61-case native trials, including loops and missing files, and the navigation test in unit job 158994356154. Back and Forward preserve the draft. Keep visible location, actual Table interaction and review in T659 outstanding.
- 2026-12-23T23:18Z The controller in 1e4a7a1d2 passed both Linux targets in 51450202634. Compared all 442 passing Files tests and 65 Home and lifetime cases on each architecture. The real window still needs to show the destination while keeping the Save draft.
- 2026-12-23T23:18Z blocked: Waiting for the T659 chooser design and the real window check with T935 and T941.
- 2026-12-26T23:34Z The T1842 replay found a chooser fault independent of the launch change. One refresh could use up the wait before lookup. A second refresh just before the result then left a valid link disabled. The private correction waits at each check and rejects a changed listing.
- 2026-12-26T23:54Z In T1851 both dialogs used a separate lookup at activation. With the T1846 fix the folder opened after two unchanged refreshes. A changed answer cleared the old choice. A later redirect left the chooser in the folder it had just checked. Save kept the edited name.
  - The real chooser window, native lookup and grant still need an installed check after design review.
- 2026-12-27T00:14Z T1860 confirmed the existing Save controller discards an earlier Replace approval when the person changes only the spelling of Café. The 30 simulated dialogs covered changes during lookup, a pending final check and a delayed folder update. The native chooser still needs checking.
- 2026-12-28T06:24Z T659 iteration 7 is approved. The integration uses the existing link reader. Check that the linked folder’s real destination appears while a typed Save name survives. The installed portal still waits on T935.
- 2026-12-28T06:24Z blocked: Waiting for the live chooser in T659 and the installed portal check with T935 and T941.
- 2027-01-01T15:21Z Image 40, x86_64 (runs 53151677385, 53155720461): in a Save dialog a folder link opens the real folder under its real name, the typed name stays, Back and Forward work, and Save writes there. Broken, looping and unreadable links are dimmed. Leaving a 150000-file linked folder at once changed nothing later.
- 2027-01-01T15:21Z checked: Open the real destination of a folder link and show its name and location. Preserve the Save draft and navigation history. Check inaccessible targets and a late answer when changing folders.
