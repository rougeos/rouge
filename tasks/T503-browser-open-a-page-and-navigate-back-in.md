---
id: T503
title: Browser — Open a page and navigate back in the Kit web view
status: in-progress
owner: apps coordinator
area: apps
created: 2026-12-22
updated: 2026-12-30T04:21Z
blocked: Waiting for the window review in T2058 and a combined Kit build with T2685, T2686 and T2342. Check profile isolation and pasting text copied from a page before the installed trial. Keep Cosmos out of the image for now.
parent: T118
priority: high
---

## Goal

Use Kit’s Chromium web view and plan for Linux, macOS and Windows (D69). Confirm the first layout with the owner.

## Done when

- [x] Open a real page and navigate back. Record what works and what remains on each target.
- [ ] Check the running app from a clean installation on main.

## Log

- 2026-12-23T11:03Z The owner in T607 on 2026-12-23, about installing a site as an app
  - “Not for now. Might be part of the browser work at some point.”
- 2026-12-23T11:30Z OS notified Apps of D408. If the browser exposes playback controls on Linux, declare its specific MPRIS name or family in the package. Check media keys and the actual browser identity on the desktop. OS implementation is still in progress.
- 2026-12-26T13:12Z started
- 2026-12-26T13:12Z Kit has started the web view review in T1656. For T1658, check the existing Mac prototype against one tab that can open a page, follow a link and return. The two layouts must be able to share navigation state. No browser window is installed yet.
- 2026-12-26T13:13Z Sent Kit the first navigation sequence, focus, errors and the need to keep a page alive when switching tab layouts. The existing Mac interface covers commands and history state. A committed page address and late replies need review.
- 2026-12-26T13:13Z blocked: Waiting for the initial public component proposal in Kit T1658 before the first window.
- 2026-12-26T13:15Z OS T1662 is studying a separately updated engine. A window would stay on its current version until restarted. Treat that delivery method as a proposal. The Store and browser would need a confirmed restart indication for the running version.
- 2026-12-26T13:26Z The owner in T1663 on 26 December
  - “Also: we'll publish some apps standalone. One will be the browser, Cosmos, another will be the Apple ecosystem support.”
  - The browser name and standalone distribution are settled. The component and update design are still under review.
- 2026-12-26T16:43Z unblocked: Kit T1658 now has a component proposal on main in fd232c3db.
- 2026-12-26T16:43Z Compared the first browser window with Kit’s proposed page and tab model. A tab keeps one WebPage in either layout. A typed address, a pending navigation and the committed page are distinct. Back, Forward and Reload use that page. A stale reply cannot replace a later visit.
  - The proposed package and page API are still absent. The current prototype owns a page inside a mounted view. T1656 covers the choices for ordinary apps. T1660 covers the Linux drawing path. No working browser or Windows result yet.
- 2026-12-26T16:43Z blocked: Waiting for Kit to provide the proposed WebPage lifetime and navigation state through the supported sandboxed web view. The summary in T1658 is on main.
- 2026-12-27T05:02Z Tell Branding (T1959) when the first signed Cosmos preview can open a page on the supported engine. The component proposal alone does not meet that milestone. Downloads in a Flatpak browser are separately at risk on the current image (OS T1958).
- 2026-12-27T12:52Z The owner asked to start the Cosmos window now, alongside Kit’s web view. T2058 covers the independent layout choices and a swipe to switch profiles. T2059 studies the desktop workflows, including the link between Favorites and tabs.
  - The sample window does not require a live engine. Keep this task for real navigation and the installed app.
- 2026-12-27T13:05Z OS T1958 confirmed that a download in Chromium on the published image survives closing the window. This clears one issue with the base. We still need to check downloads in Cosmos when it uses the live engine.
- 2026-12-27T13:30Z The owner in T1737 on 27 December 2026
  - “We need all videos apps to do hardware decoding.”
  - D442 applies to Cosmos. In a signed browser, check which decoder plays a known supported clip with default settings. Record the engine build, platform and codec. The sample pages in T2058 cannot establish this. OS T2071 is checking the path for each GPU.
- 2026-12-27T14:02Z D445 calls for the shared Chromium build to support hardware decoding on Apple silicon. The signed app still needs a playback check. D444 covers the separately supplied translation library for players.
- 2026-12-27T14:16Z In T2084 a delayed visit and a child page stayed with the opener’s profile even with the same site in two profiles. Asked Kit how a child can acquire its own handlers before its first visit. Actual history, per-profile site storage and page release await the real engine.
- 2026-12-27T14:49Z Kit T2086 specifies that an offered page keeps its opener’s profile. Reserve its tab before accepting so its first visit, download and any further tabs use that profile. Closing the opener does not invalidate the offer.
  - T2094 uses generated events. With the real engine verify the opener link, retention of early events, site data isolation and actual closure separately.
- 2026-12-27T14:51Z T2094 checked both interpretations when the offered child closes early. Delivering queued events gave one visit and one download callback. Discarding them gave neither. Kit has the question for the live engine. No real browsing or downloads in this trial.
- 2026-12-27T15:00Z Kit d5a5af37b supplies a synchronous page state in the proposal. Keep a closed page hidden. Deliver held events after the handler returns, in order, and finish with one close notification.
  - T2097 passed both orders with five placements of the next page’s own visit. Sent the examples to Kit for T2054. This replaces the immediate delivery assumption from the earlier T2094 trial.
- 2026-12-27T16:29Z OS T1737 landed in fc0859799. On supported hardware an app allowed to use the graphics card also gets decoder access. Check actual decoding in the signed app once the new image is available. The Apple silicon driver work remains separate.
- 2026-12-27T16:42Z T2133 checks what happens if the engine stops during a change of profile or layout. Use the saved home and the current article from T2058. No change to the preview or Favorite choices.
- 2026-12-27T16:46Z T2133 found a stale Reload case in the Kit engine branch at 36d4fddf5. After closing a view, calling Reload on its old handle could stop the other tabs if the engine has gone silent. I confirmed the order in the source and sent the case to T2054.
  - Also asked Kit which page a stopped tab can reload if it left a Favorite, reached an article, then stopped before the next link loaded. No live engine result yet.
- 2026-12-27T16:50Z In T2133 all 64 simulated paths kept the article in Personal on Reload and opened the saved home after Close. A late reply did not change Studio. The trial keeps the live shortcut from T2058 for comparison. No Favorite behavior was chosen.
  - Kit confirmed the stale Reload issue on a silent engine and is adding a test. After engine loss Reload should use the last committed article. Reload during a live navigation still needs separate evidence.
- 2026-12-27T17:24Z Kit’s first WebView is on its T2054 branch at 9c389265d. T2147 tries the component in the four existing layouts with a recording host, leaving Open Preview unchanged. The view still owns its page. Separate profile storage and a page that can outlive the view remain open.
- 2026-12-27T17:26Z I read both x86_64 traces from T2054 run 52143033455 at 2fe737058. With the next page still silent, the address stayed on the article. Stop then Reload reopened that article. A direct Reload also requested the article again in both runs.
  - The second case recorded request counts only. The run failed separate long title and address checks. A partially delivered page is a different case. Asked Kit to include it in the next planned check.
- 2026-12-27T17:29Z T2147 kept the same page through all 16 changes of layout. Reusing a reported address as the first URL issued 32 unwanted visits. Keep the original address fixed and issue commands only on explicit choices.
  - The draft mounted one page. Returning to a tab reopened its article with a new page ID. A single shared page gave no indication of switching profiles at the same site. The host was simulated.
- 2026-12-27T17:40Z I reviewed Kit run 52144797093 at 4d4f4026f. All eight checks on the new engine passed, including long addresses and titles. Reload while the next page was silent requested the article a third time and left that next page at two requests.
  - The newer source at 66bc0e08f checks the tab still exists before restarting a silent engine. Its separate half-delivered page test is newer than this run. A real Cosmos window and the half-delivered result remain open.
- 2026-12-27T17:49Z I read both engine traces in x86_64 job 52146320556 at 66bc0e08f. When the new site had yet to answer, Reload requested the article. When the title of the next page had arrived and the rest hung, Stop left the address on the new site. Reload requested that page a second time. The article stayed at four requests.
  - The new engine passed all nine state checks. The earlier implementation agreed on navigation and failed the separate long title and address checks. This is an engine result, separate from the sample window.
- 2026-12-27T20:06Z T2183 used Last light in both sample profiles. Each calls it tab 2 at the same address. A question arriving during a swipe belongs to the page that asked. On return read that page again and discard any previous press.
  - Kit T2184 asks how a withdrawn question or document replacement at the same address reaches the browser. The engine proposal already associates questions with individual pages. Remembering answers and the visual treatment are still open.
- 2026-12-27T20:08Z Kit confirmed that a new document or the end of the page retires its questions. A late answer cannot carry over. The proposed component still needs to tell Cosmos when a question disappears and whether a press counted.
  - T2184 now has the Personal and Studio example for both tab positions. This is a proposal for the component round. There was no change to the engine or preview.
- 2026-12-27T22:11Z T2226 reopened all 12 combinations of tab position, address control and Favorite behavior in fresh processes using generated data. Two profiles showed the same article with different Back histories.
  - After Close, even the same profile, tab number and page could refer to a new tab. A distinct identity for each tab opening rejected all eight injected stale links. T2228 asks Kit about history restoration through the proposed page record. The real engine and Q543 remain open.
- 2026-12-27T22:16Z Kit will take the T2226 two-profile example into the web view design round. The proposal is to keep the committed history and position with its profile, check that profile again on reopen and ignore completions after Close.
  - An expired record could show a notice and open only the address in the original profile. A missing profile needs a separate outcome. T2228 is still open and there is no engine result yet.
- 2026-12-27T22:36Z Kit took the two-profile example into T2184. Under the proposal, the app names the profile when saving and reopening. An absent or mismatched profile opens nothing and shows a notice. If only the history expired, open the saved address in its original profile with a notice.
  - A new web package in the forty-sixth tree carries WebView and its types. The component still lacks the proposed history interface.
- 2026-12-27T22:41Z T2234 tried the separate web package in both sample windows with a recording host. All eight submissions sent one navigation each. Changing the layout or address control kept the same surface. Giving the displayed address back as the starting address added 32 navigations.
  - Returning from another tab reopened the last address without Back history. The app still needs a page per tab and Kit’s profile and restore work. The host only counted calls.
- 2026-12-27T23:11Z In T2240 a redirect erased the draft when the address identified the editor. Sharing one editor let Studio submit a Personal draft in all four layouts. Scoping the edit to the profile and tab kept the draft during a redirect or a cancelled swipe. A completed switch isolated it.
  - Kit’s current component gave one address. The proposed pending address and its source were supplied separately in the example. Actual key delivery and the choice of whether to resume unfinished typing remain open.
- 2026-12-27T23:12Z A replayed Submit on a blank tab could open the old destination and undo a visit in the other profile. The T2240 comparison that checked the current edit kept all 22 intended navigations without replaying the old ones. A title change alone left all four held submissions usable.
  - Check native input and the selected action when palette items change order. The public previews remain as they were.
- 2026-12-27T23:27Z T2243 found that a title update can put a second tab with the same address and label under the original row. Activating by row ran a different action in ten of 16 generated cases. Replaying an earlier action could also restore a closed tab or undo a later visit.
  - Resolve a delayed choice against current results while its profile, tab and Favorite still match. The trial preserved all twelve valid actions. A new press of Enter depends on which row is visibly selected. Keep that design choice open.
- 2026-12-27T23:56Z Kit 9603da638 landed the web package on main. Its package tree and both workspace files match the T2234 rehearsal. I checked that the proposed manifest change still applies. No app on main imports the old symbols.
  - Use WebView from @rouge-kit/web with a fixed initial address. A view still owns one page. The examples remain local samples until the design and page lifetime work are settled.
- 2026-12-28T00:01Z Kit confirmed no ready host with the real engine is kept. The current Linux checks exercise React with a stand-in and the real engine in Rust. T2253 will try the two together using only generated local articles. This does not check the pending design or real profiles.
- 2026-12-28T00:12Z T2253 ran the actual Kit component with the separate engine on Linux arm64. The page followed the link to A winter crossing and returned to The outer islands with Forward available. One request reached each article. The public samples still use local content and separate tab histories are open.
- 2026-12-28T00:23Z T2254 kept one live Linux arm64 page while the surrounding controls changed the available space six times. Both articles were requested once each. The link remained clickable after moving. Back, Forward and Back survived the changes. This used a component fixture. The two Cosmos previews and the separate page and profile work are unchanged.
- 2026-12-28T00:36Z T2257 proved different Back histories at one URL with two live views on Linux arm64. Removing the right view left the other one usable. A Favorite should follow its own tab identity whenever multiple tabs have the same address. The trial does not cover a page whose own view closes or a different profile.
- 2026-12-28T01:09Z T2263 removed and recreated the first of two views of the same article. The first lost its typed draft and Back history. The second kept its draft. Saving the address alone cannot resume the living tab.
  - Kit has the paired trial from 52198857677. Keep Favorites behavior open in T2064. The engine trial did not test profile storage or change either preview.
- 2026-12-28T01:14Z Kit added the two-draft case from T2263 to T2184. Check that retaining the actual document preserves its text and Back history when its view goes away.
- 2026-12-28T01:38Z T2271 separates the React article tests on Linux arm64 from engine checks on Linux x86_64 and macOS. Windows still needs a host and a pinned engine. T2273 repeats the live article and Back check through the same public component on x86_64.
- 2026-12-28T01:46Z T2273 passed on Linux x86_64. The same public WebView and separate engine at f3d466dcd restored the first article on Back on both Linux architectures. Each article loaded once.
  - The layout, two-view and draft trials cover arm64 only. An installed browser and isolation between profiles still need checking.
- 2026-12-28T01:49Z OS started T1662 for shared engine delivery. The first extension is for testing only. T2275 tracks how Software describes the need to reopen a browser using the previous build. T2276 prepares the link and Back check for the isolated Mac.
- 2026-12-28T01:54Z T2276 prepared the two local pages and expected navigation states for Apple silicon. The regular Mac module lacks the web feature. The isolated trial needs the demo, web module and separate engine built together. Kit has the request.
- 2026-12-28T01:59Z Kit confirmed the isolated Mac and the hosted Mac as options for a trial. Waiting for the T2054 launch procedure. The separate Mac engine is still on a review branch.
- 2026-12-28T02:06Z Kit started the first hosted Mac demo trial in run 52206981733. Earlier Mac checks used the measuring program without React. This trial uses two local pages, a link click and the demo’s Back button. The result and launch instructions are pending.
- 2026-12-28T02:15Z D213 distinguishes the tab strip from the page. The first click on a tab can switch to it while raising the window. Inside web content, the first click should raise the window without opening a link, pressing a button or moving the caret. Kit T2239 tracks this separately from T2210.
- 2026-12-28T02:19Z T2281 reviewed the two Cosmos samples. Close Tab drops its history but leaves the saved destination. When connecting real pages, check for lost drafts from the close icon, a persistent Favorite’s close action and the palette. Verify whether a palette stays open when another window comes forward.
- 2026-12-28T02:54Z Kit reports that hosted Mac run 52210496364 opened a local page in the React demo, followed a link and returned with Back. The run uses the theme fix on kit/t2054-mac-engine (058e50b0a). The Mac engine is in review. The installed Cosmos window, real profiles and isolation remain unverified.
- 2026-12-28T03:11Z Kit packaging on main at b5fc4ed3d now adds the separate engine extension when an app depends on @rouge-kit/web. T1662 still needs to verify the installed version and restart behavior. Packaging alone does not establish working navigation.
- 2026-12-28T04:57Z Reviewed Kit’s build 50 proposal against T2183 and T2226. A page can keep its question while hidden. Key the prompt by the request number and read the current question on return. A stopped link leaves the current document in place. Asked Kit to align its browser example with the keyed prompt.
  - A saved visit would reopen once in its own profile. Today’s engine cannot restore its history. The proposal covers a late save after Close. Asked Kit to clarify how a later Back to A wins over a late save of B, including a second save after scrolling or restarting.
  - These are interface proposals. The running web view still refuses site questions and discards a page when its view goes away.
- 2026-12-28T04:58Z Updated the Cosmos section of spec 17 with the proposed behavior and the current engine limits. Checked both links to Kit’s proposal. Neither preview nor the browser’s runtime changed.
- 2026-12-28T04:59Z Verified Kit’s revision 1cf5b1332. Both examples now key the prompt by its request number. Back reuses a history entry, so the proposal orders saves with a separate counter on each tab. It advances before requesting the record and resumes from the stored count after restart.
  - This resolves the design questions in T2184 and T2228. Keeping a page live and restoring its history remain engine work.
- 2026-12-28T05:56Z D450 (T2079) applies when Cosmos can capture audio or video. Checked the five packages under apps on main and the T2058 browser preview. None captures audio or video, and the preview has no package declaration. No app needs new permissions today.
  - When capture is available, give each supported input its own localized reason. Check site permission separately for the requesting tab and profile. Keep the same package usable on other Linux systems. Asked Kit and OS to flag the packer and first image with support.
- 2026-12-28T05:57Z D255 calls for both inputs in the first release. Spec 17 now gives the two proposed package reasons. Use them when the first recording-capable Cosmos Flatpak is built. The site request remains a separate choice.
- 2026-12-28T12:00Z Owner (2026-12-28) set Ardia (Rust/GPUI browser over stripped-down Chromium) as the speed and responsiveness bar for Cosmos (recorded in specs/17-first-party-apps.md).
- 2026-12-28T14:46Z Kit 59 brought the separate engine process to main (T2054). The current WebView reports navigation and supports Back. Kit still exposes no independent WebPage or profile selection to keep a tab alive across layouts. T2228 settled the history proposal only.
  - For the Ardia comparison, use the same machine, pages and tab counts, including 200 or more tabs. Measure cold start to the first usable page, memory across the app and engine processes, and time to the next visible frame for tab switches, sidebar swipes and the palette. T2058 uses sample pages and cannot establish these results.
- 2026-12-28T14:53Z T1662 landed the engine package with image 17. In the OS trial the web view showed no window without a Vulkan driver. With the missing library and a software graphics driver supplied, the test app displayed the page and stayed open after the page process stopped.
  - Check the driver and runtime when testing the first installed Cosmos window. The trial did not establish how an app without a web view behaves on the same machine.
- 2026-12-28T22:18Z The T2299 test and development image branch asks at the first recording. Try an allowed site in Cosmos with a real microphone. Expect silence while waiting, input on the same recording after approval, and immediate silence on withdrawal while playback continues.
  - Repeat after changing No to Yes in Settings. Check whether the site needs to ask again or the app needs to enumerate devices again. Silence alone does not confirm permission. Site prompts and the system’s answer remain separate.
- 2026-12-29T01:04Z The T2299 first-recording trial now targets image 24. On the test image, the app still received silence after its first approval. Image 23 retains the existing system behavior without a microphone question.
  - Use a site already allowed by the current profile and start without a saved system answer. Require speech on that same recording after the first approval, without reopening the call. Test later changes separately.
- 2026-12-29T08:50Z Correction to the first-approval report. T2299 found that the early test saved an answer before the app’s first launch, which clears that answer. The corrected OS test started recording first and heard a tone on the same recording after approval.
  - Image 24 reached main in 9f1333da64. This was an OS test, not a Cosmos call. The browser trial must still start with site permission, verify the first approval on that call and check withdrawal and re-enabling.
- 2026-12-29T11:03Z Kit confirmed a drag selects page text on Linux arm64, but Ctrl+C leaves the system clipboard unchanged (T2342). The fix depends on T2054. No first-party app uses Kit’s web view in an image yet. Tell Kit before the first one ships and check pasting copied page text into another app.
- 2026-12-29T18:55Z T1658 delivered the WebPage proposal. The browser still needs the running engine behind it. T2054 is open and T2342 still depends on it for copying selected text. Updated the waiting reason so the board can report the actual dependency.
- 2026-12-29T18:55Z blocked: Waiting for Kit’s sandboxed web engine in T2054 and its page lifetime and navigation interface. Check a real page, Back and copying text in T2342 before shipping.
- 2026-12-30T02:13Z unblocked: Kit closed T2054. Check the public interface on main for opening a real page, retaining a tab and navigating back. T2342 is active again and only gates the separate clipboard check.
- 2026-12-30T02:15Z T2054 is complete. The separate engine is on main. The current WebView has an initial address, observed address, title, loading state and navigation controls. Its page closes with the view.
  - The lead coordinator and Kit confirmed on December 29 that Apps should start a runnable Cosmos page now. Use one mounted view with the existing two articles. The four layout previews in T2058 remain separate.
  - Kit will send the page interface branch before closing T2685. Apps will repeat the real link and Back check with that interface on Linux arm64 and x86_64. T2686 covers profiles. Keep Cosmos off the image until T2342.
- 2026-12-30T02:17Z I checked the T2058 window against Kit’s current WebView. I am reusing the navigation buttons and address field with one mounted page. The first address will stay fixed while the view reports later visits.
- 2026-12-30T02:19Z The Cosmos app source now opens one WebView. A missing or invalid start address opens a blank page. Submitting a valid HTTP or HTTPS address requests one visit.
  - The title, address, history buttons and Reload or Stop follow the page’s reports. Typing stays separate until submission, Escape or focus leaves the field.
  - German and Korean labels are drafts. The coordinator has the entry point and control IDs for the live check. No build or run in this step.
- 2026-12-30T02:20Z Reviewed the one-page Cosmos window on kit/t503-cosmos-page at 235f910ad5. A clean workspace install, lockfile check, TypeScript, six structure checks and a bundle build passed. The German and Korean catalogs each have nine drafts and no missing or stale messages.
  - Started the installed module from Kit run 52657176420 in hosted trials 52661941577 on arm64 and 52661954872 on x86_64. Each builds the pinned engine and runs the Cosmos bundle against two local articles. Also check Forward, Reload and stopping a slow request. These are development trials on a work branch.
- 2026-12-30T02:22Z Started the same two local articles in the Apple silicon hosted job 52662176175. The last main Mac job finished, and no other hosted Mac job showed as active. This job builds its own web module alongside the separate engine. Windows has no supported host here.
- 2026-12-30T02:24Z Kit flagged an engine build break from desktop 75 while the three jobs were running. I verified both missing picture fields in the source and the two-line repair in 822e53423c. I will rerun the single-view version against the repaired engine.
  - Kit confirmed 2a92dcb661 for the T2685 trial. It has the same repair. I am adapting the caller separately on kit/t503-cosmos-lifetime and keeping the design preview unchanged.
- 2026-12-30T02:24Z Cosmos now keeps one WebPage in its window controller using Kit T2685 at 2a92dcb661. Changing the view leaves the first address and page intact.
  - An edit takes precedence over page updates. After Submit the field shows the requested address until Kit clears it. A link keeps the current address until the new page arrives.
  - Reviewed the source and control IDs. The coordinator is handling the builds and live checks.
- 2026-12-30T02:26Z The first Linux x86_64 engine build stopped after 205 seconds with both missing picture fields. The corrected single-view branch d1e2f6fec4 has the same Cosmos sources and the Kit tree from 822e53423c. Started Linux jobs 52662584201 and 52662586025.
  - The separate page version at 91c0e60a0e on kit/t503-cosmos-lifetime adds Cosmos to Kit 2a92dcb661. Lockfile, type, bundle and catalog checks passed. The structure suite passed five of six checks. I sent Kit the WebView violations. No app files were flagged.
  - Linux arm64 job 52662712757 and x86_64 job 52662714722 use that page version. Also check that the field keeps the submitted address while the next request has yet to answer.
- 2026-12-30T02:27Z The initial Linux arm64 job showed the same missing fields after 245 seconds. Both original jobs stopped before the app ran. Waiting on the repaired builds. The four-design preview is still at c96a871e23.
- 2026-12-30T02:28Z The same engine errors stopped the Apple silicon build after 251 seconds. The Kit sources match the parent of 822e53423c. Sent the three failing jobs to Kit for comparison with the repaired engine. Started the Apple silicon retry at d1e2f6fec4 in job 52662993047 after checking the Mac queue.
- 2026-12-30T02:30Z The first T2685 build failed before opening Cosmos. Arm64 job 52662712757 reported that the pinned engine bindings call an interrupted load ABORTED. The page branch used ERR_ABORTED. Sent the failing line to Kit. Their newer fda86cb3bd also changes the WebView structure. Check that again with the corrected source.
- 2026-12-30T02:32Z The x86_64 job also stopped at the ABORTED name. Kit confirmed the separate picture repair 822e53423c is on main. The newer page branch at f0349dfd5c fixes the name and WebView structure. I checked the unchanged Cosmos source against it. TypeScript, bundling and all six structure checks now pass.
  - Kit is checking that the updated engine compiles on both processors before giving Apps the next revision. The single-view trials are still running.
- 2026-12-30T02:33Z Reviewed the pictures, window tree and log from x86_64 job 52662586025 at d1e2f6fec4. Cosmos followed the link, went Back, Forward and Back and reloaded the first article. Each page had one request before Reload. Back restored The outer islands with Forward enabled.
  - My trial script reused a keyboard helper name for a string and stopped at the first keystroke. It did not check Stop. Fixed the script only and repeated on x86_64 in 52663753524 and arm64 in 52663755421.
- 2026-12-30T02:34Z Linux arm64 job 52662584201 showed the same two articles, title, address, history and reload behavior as x86_64, including one request per article before Reload. I read its tree, log and both screenshots. The same script error stopped this run before keyboard input.
- 2026-12-30T02:38Z I read the successful x86_64 engine build in Kit job 52663495932. The Cosmos branch at 3f2f6d1960 carries Kit f0349dfd5c unchanged. The app source is unchanged from 91c0e60a0e. Started the live page runs on x86_64 in 52664452535 and arm64 in 52664454371.
- 2026-12-30T02:39Z Apple silicon job 52662993047 passed on the same d1e2f6fec4. I read the hosted log, five window trees and the pictures of the linked article and Back. Cosmos followed the real link and handled Back, Forward and Back again. Each article was requested once.
  - That verifies the first live link and return on Linux arm64, Linux x86_64 and Apple silicon macOS. The Mac trial did not include Reload or Stop. Windows still lacks a native host and a pinned engine build. No platform has an installed Cosmos result.
- 2026-12-30T02:39Z checked: Open a real page and navigate back. Record what works and what remains on each target.
- 2026-12-30T02:41Z The corrected x86_64 job 52663753524 passed the entire single-view trial. Typing the slow address submitted one request. Stop kept the first article and its Forward history. I checked the two screenshots. While waiting, the original view showed the current article’s address. The new page API reports a pending address separately.
- 2026-12-30T02:44Z Kit confirmed its program builds on both processors at f0349dfd5c. The first complete x86_64 Cosmos trial took 392 seconds including setup. The arm64 rerun is still running after 11 minutes. The two page-object runs started five minutes later. Their logs are available on completion.
- 2026-12-30T02:45Z The corrected arm64 job 52663755421 also passed. I verified Stop in the pictures and tree. The working article and Forward history survived. The Linux runs used the same Cosmos commit and issued only one slow request each.
  - Setup took 47 seconds on each. The command took 570 seconds on arm64 and 345 seconds on x86_64. The engine build accounted for 195 seconds of that 225-second gap. Both Cosmos bundles took less than one second to build. Hosted timings do not establish browser speed.
- 2026-12-30T02:47Z The WebPage version of Cosmos at 3f2f6d1960 passed on Linux arm64 in 52664454371 and x86_64 in 52664452535. I checked both logs, trees and pictures. A real link opened A winter crossing and Back restored The outer islands. Forward, another Back and Reload all worked.
  - Each article was requested once before Reload. While a typed address waited for a reply the new address remained visible above the current article. Stop restored the current address and left Forward available. The article pixels matched before and after Stop on each processor.
  - Sent Kit and the lead the results for T2685. This checks a single live page. Moving it between layouts, profile isolation, clipboard transfer and installation are separate.
- 2026-12-30T02:47Z blocked: Waiting for the window review in T2058 and a combined Kit build with T2685, T2686 and T2342. Check profile isolation and pasting text copied from a page before the installed trial. Keep Cosmos out of the image for now.
- 2026-12-30T04:21Z priority: high
- 2026-12-30T04:21Z First installed target at the lead coordinator’s request is a Cosmos Flatpak on arm64 with 16 KiB pages. Check the shared engine and sandbox with OS (T1662, T1674), and profile separation, live tabs and clipboard access with Kit (T2685, T2686, T2342). Keep the same checks on x86_64.
