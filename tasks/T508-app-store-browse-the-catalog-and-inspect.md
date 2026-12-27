---
id: T508
title: App store — Browse the catalog and inspect an app’s permissions
status: in-progress
owner: apps-t508
area: apps
created: 2026-12-22
updated: 2026-12-27T05:45Z
blocked: Waiting for the owner’s review of the Store layout, browsing, confirmations and the running automatic update in iteration 4.
waiting: the owner
parent: T118
preview: canvas kit/t1338-group-preview: Apps/Software/App catalog; Apps/Software/Narrow app catalog; Apps/Software/Large app catalog; Apps/Software/Featured app; Apps/Software/Library; Apps/Software/Updates; Apps/Software/Automatic update
---

## Goal

Start with a real catalog entry and its permissions. Work with OS on installation and the packaging choice (T245, T288 and Q212).

## Thread

- 2026-12-23T12:14Z agent, iteration 1: Search three entries generated from local project metadata. This preview is read-only, with no live catalog or installation.
  - Compare Sample’s permission requests with the system launch settings for Files. The OS will report actual access later.
  - your turn: Does this layout make each request clear, or what would you change?
- 2026-12-23T14:14Z owner: This is WAY too simple. It's a store, there will be thousands of apps. Maybe if goal is to ship a v1 as soon as possible. But I think we can do better even for v1.
- 2026-12-23T14:14Z agent, state: seen
- 2026-12-23T14:14Z agent, state: I’ll redesign this around finding an app in a catalog of thousands. I’m working on discovery, category browsing, search results and a full app page, with permissions in context. I’ll use generated entries so you can try browsing and searching at that scale.
- 2026-12-23T14:14Z owner: Also, even the most principles of design are not followed here. Please find skills if you need to, or get reviews from other agents, but this is not acceptable.
- 2026-12-23T14:14Z agent, state: I’ll have a second agent review the actual screens before I post another iteration. We’ll check hierarchy, spacing, alignment and contrast, including how they hold up in a narrower window.
- 2026-12-23T14:34Z agent, iteration 2: The Store now opens on Discover. Browse eight categories, themed collections or all 4,901 sample listings in alphabetical order.
  - Try searching for audio, opening a result and going Back. Star Atlas shows the app page, screenshots, publisher, size and permission requests.
  - Library and Updates show installed and staged versions. Install and Remove only change this sample. Some generated listings share artwork.
  - A second reviewer checked the layout at both widths. Does this feel like a store you could browse, and where does it still fall short?
- 2026-12-26T08:12Z owner: That's much better as a starting point.
  - A few things:
  - The app "cards" when appearing in lists have bad padding/margin whitespace management. We need to do better.
  - (Which makes me think: new task for the kit coordinator: let's do a test of clickable controls where the pressed state is always shown for at least X ms on a click. Right now on short clicked, we never see it. Also, it's let's explore that in dropdowns/menus, like macOS does, with a flash of the selected item before closing the menu).
  - Updates will be managed through OR through the settings. Let's do both for now. We'll see if the store part becomes redundant.
  - Let's not call this App Store. Let's do an inventory of names used on different systems so that I can pick.
  - We will want to have featured apps, currated apps, leaderboards and such to help with discover. So we're going in the right direction there. Also a way to see all apps from a given publisher. Also ways to open screenshots bigger.
  - For "remove" the "your data stays on this device" isn't needed at that stage. A dialog will ask every time.
- 2026-12-26T12:02Z agent, state: I’ll revisit spacing, publisher browsing and larger screenshots. Updates belong here and in Settings. The removal choice moves into the confirmation dialog. I’ll collect naming options. Kit has the short-click and menu feedback in T1592.
- 2026-12-26T13:36Z agent, iteration 3: Try Star Atlas on Discover. Open a screenshot, flip to the eclipse, then choose Done and select Northlight to see the publisher’s other app. This Week’s Picks and Top Apps each have a full list.
  - Try the new card spacing in Large app catalog and Narrow app catalog. Updates shows Waveform ready for next launch and a sample where Update Now asks to close Paperplane. Removing Tally asks first and keeps its data. All actions are simulated.
  - How does the card spacing feel in search results and on Discover? The name choices are in T1667.
- 2026-12-26T16:01Z agent, iteration 4: Open Automatic update while Tally is downloading. Choose Update Now and watch the percentage continue. Cancel appears once the Store gives you control of that update. Waveform is ready for its next launch throughout.
  - The separate Updates example still asks before closing Paperplane. Both examples are simulated.
  - Is it clear what Update Now does when a download is already running?

## Done when

- [ ] Find a known app and compare the details with the source metadata. Keep installation subject to the agreed OS policy.
- [ ] Check the running app from a clean installation on main.

## Log

- 2026-12-22T14:46Z OS D403 requires the store to install into the per-user location only, and only a version newer than the image’s copy. Keep data independent of the selected deployment. The installation permission trial is still open.
- 2026-12-23T11:58Z assigned: apps-t508
- 2026-12-23T11:59Z started: Tracing local catalog data and permission declarations for the read-only preview.
- 2026-12-23T12:00Z Found T245’s Sample package in the OS delivery recipe. Its Flatpak metadata requests Wayland and graphics access.
  - The catalog will show requests only. T288 led to D403, and the store permission trial now lives in T516 (Q212).
- 2026-12-23T12:02Z The OS team measured 20 seconds for the first catalog refresh. The preview will include a first run with no catalog.
  - Only the OS can report granted access. The app will label manifest entries as requests and show Files’ launch declarations separately.
- 2026-12-23T12:03Z Generated three local entries without executing the OS recipes. Sample and Rouge test app carry the literal permission lines, Files carries the system app declaration.
  - The workspace manifest and the two matching lock entries are in the worktree.
- 2026-12-23T12:05Z Built the unified window and details pane. Search matches names, IDs and descriptions, and clearing it can bring back a hidden selection.
  - The details show the original request lines, explain recognized requests, and distinguish missing metadata from an empty request list.
- 2026-12-23T12:06Z The first design is ready for Apps review on kit/t508-app. Four entries cover the local catalog, 4,901 generated apps, a first run with no catalog, and an empty catalog.
  - The app-only TypeScript check passed in the shared Mac slot. No preview registered, window opened or visual checks run.
- 2026-12-23T12:07Z Apps requested offscreen design drafts at both scales and appearances, including a narrow Sample layout. Found a matching native module already built. The store will leave pre-install access to OS T782.
- 2026-12-23T12:08Z Drew five design entries offscreen at 1× and 2× in light and dark using an existing native module. Sent the drafts to Apps for review before registration.
  - The narrow entry uses the 640 × 360 minimum. The owner’s design round and verification are pending.
- 2026-12-23T12:09Z Kit T763 covers the controlled list’s first arrow key after the app selects a row. Reported the dependency to Apps. The narrow entry also type-checks.
- 2026-12-23T12:10Z Local commit a56f61f23 on kit/t508-app includes the design and source map in apps/app-store/README.md. The only change outside the app is its workspace lock entries.
  - The preview keeps search and selection in the current window and reads no account data. Nothing pushed.
- 2026-12-23T12:10Z blocked: Waiting for the apps coordinator to review the offscreen drafts before preview registration.
- 2026-12-23T12:14Z unblocked: Apps reviewed the drafts and cleared the first iteration once the focused canvas matches main.
- 2026-12-23T12:14Z The preview host has T674 and now matches main, including the T673 loader change from 235667e48. A matching module is available locally and the two preview socket names fit.
- 2026-12-23T12:14Z preview: canvas kit/t508-app: App catalog
- 2026-12-23T12:14Z Registered App catalog on kit/t508-app at b3cdb9492 and reread iteration 1. The owner can open the focused preview from this task. No window opened here.
- 2026-12-23T12:15Z The OS test repository also has a manifest with ten file requests on one line and a separate session bus policy. The current generator accepts one request per line.
  - Keeping the preview unchanged while adapting the local reader to retain compound declarations and check app identities. No change to OS policy or packaging.
- 2026-12-23T12:18Z The offline reader now keeps multi-value requests and bus policies with their groups. The generator checks IDs before attaching metadata.
  - The small catalog still has the same three apps, and the long list uses the same reader. Regeneration and the serialized app-only type check succeeded.
- 2026-12-23T12:18Z Local data change 27119db70 is separate from preview loader b3cdb9492. The focused preview and its design stay on iteration 1 pending the owner’s reply.
- 2026-12-23T12:32Z OS shared the List, Look and Refresh interface for T807. Try these responses through the controller with generated inputs in a separate worktree. The design remains on iteration 1. No image has the service yet.
- 2026-12-23T12:33Z Started the separate service trial against the T807 contract. Inputs will be generated in memory, keeping the registered preview unchanged.
- 2026-12-23T12:35Z The T807 page now includes shared runtime bytes in List. Kit currently has no app service client in this checkout.
  - Sent OS and Apps the missing installed access field and questions about image copies, request limits and progress.
- 2026-12-23T12:36Z OS confirmed InImage applies to either copy when the system carries the app. Only the service determines a newer update under D403.
  - OS will add Access for effective permissions on installed apps. Requests allow 4,096 UTF-8 bytes before the terminator. Fetching progress is an integer from 0 to 100.
- 2026-12-23T12:37Z Added decoding for generated List and Look replies. The trial keeps permission status, unknown reasons, shared runtime bytes and partial downloads distinct.
  - Wrote the stream reader over decoded replies and sent Apps the minimum shared Kit caller example.
- 2026-12-23T12:38Z The first controller typecheck passed. Added Access for both account and image copies from the updated T807 page, plus not-known for an unconfirmed update.
  - T817 covers the Kit client. The trial supplies decoded objects only, so transport timing and framing stay with Kit and OS.
- 2026-12-23T12:39Z The app-only TypeScript check and four generated controller checks passed in the shared Mac slot.
  - They cover List, Look, Access, missing values, source refusals, distinct copies and languages excluded from size totals.
- 2026-12-23T12:40Z The controller typecheck and all 13 generated checks passed in the shared Mac slot. The refresh cases cover steady and decreasing progress, canceling a watch, rejoining, errors and stale replies.
  - The boundary cases accept 4,096 UTF-8 request bytes, reject 4,097, handle larger replies and model the ninth connection closing without an answer.
- 2026-12-23T12:41Z Kit T817 now specifies distinct results for a request never sent and one whose outcome is unknown. Adjusting the trial to reflect these states before handoff.
  - Reported the initial checks to Apps and OS. The open T516 choices remain outside the read-only trial.
- 2026-12-23T12:42Z Moved the trial under apps/app-store/test only. A stopped watch now also guards against an older List making the saved result look current.
  - TypeScript and 15 generated checks passed in the serialized slot. The React test renderer emitted its deprecation warning. The staged diff passed the whitespace check.
- 2026-12-23T12:43Z OS published the interface file and a 1 MiB reply limit. Updating the generated cases to check that boundary and the narrower placement of partial and changed.
  - Access and permissions remain opaque objects until T782.
- 2026-12-23T12:44Z Signed local commit f96d37ea6 on kit/t508-service. All four files are in apps/app-store/test, with no change to the preview or loader.
  - TypeScript, the whitespace check and all 18 generated cases passed. The last cases keep privileges opaque, exercise the 1 MiB answer boundary and distinguish a timeout from SourceDown.
  - No live client, service timing, installed catalog or visual check. Kit T817 and OS T782 remain pending.
- 2026-12-23T12:51Z OS added source-off when an installed app’s source is disabled. Extending the isolated read-only trial to distinguish that from an unknown update and withhold refresh for disabled sources.
- 2026-12-23T12:52Z The new generated check first reproduced the old reader losing source-off as an unknown reason. It now preserves the reason and sends no Refresh while disabled.
  - The check also confirms other sources remain available and a fresh List restores refresh after re-enabling. It passed alone and with all 19 trial checks. TypeScript passed in the serialized slot.
- 2026-12-23T12:52Z Signed local follow-up 056fbbf8c on kit/t508-service. Three test files changed. The registered preview and loader remain untouched.
  - Used the OS clarification directly and reported that the two local contract copies still lacked the new reason.
- 2026-12-23T12:52Z Rechecked the two refreshed OS contract copies. The service page and interface now both include source-off and agree with the trial.
- 2026-12-23T12:54Z Reviewed 056fbbf8c. The generated controller suppresses Refresh for a disabled source and still allows another one. Asked Kit to cover both source-off and not-known in the shared T817 List reader. The current run predates this change.
- 2026-12-23T12:55Z Correction after reading the shared Given type. It already covers not-known for all fields. Kit added source-off specifically in 7fee066e6. Use that reader once landed.
- 2026-12-23T12:55Z Checking generated List, Look, Access and Refresh cases with the shared Kit reader at 7fee066e6 in isolation. No service connection or change to the registered preview.
- 2026-12-23T12:56Z Isolated checkout prepared at 7fee066e6 with the trial from 056fbbf8c. Kit exports List, Look and Refresh. It leaves Access and Look permissions pending OS T782.
  - Testing the exported readers on generated replies without calling the service client or the socket-based fake.
- 2026-12-23T12:57Z The shared reader handles valid source-off, not-known and future reasons. It accepts several malformed inputs that the trial rejected, including conflicting value and reason fields, fractional sizes and percentages above 100.
  - Reported the differences to OS and Apps. Keeping malformed cases separate from valid reply checks.
- 2026-12-23T12:58Z Kit 59e034a0d rejects a simultaneous value and missing reason, unsafe or fractional sizes and out-of-range or fractional progress. An older service that omits a field entirely yields not-known. Use one shared reader when integrating. Only completed operations can signal a change.
- 2026-12-23T12:58Z Against 7fee066e6, TypeScript and 21 behavior checks passed. Eight of 18 stricter comparisons differed after the controller’s checks.
  - Shared the direct generated inputs with Kit. The next Kit revision addresses the conflicting fields, sizes and percentages. Checking it separately.
- 2026-12-23T12:59Z Retested with 59e034a0d in the detached checkout. The reader now rejects conflicting flags, fractional and unsafe sizes, and invalid percentages.
  - Adopting Kit’s fallback for older services and ignoring fields unrelated to a refresh step. Access and Look permissions still have only local generated samples.
- 2026-12-23T13:01Z The adapted checks now import only the shared Kit reader for supported operations. With the compatibility choices Kit confirmed, 33 of 34 passed at 59e034a0d.
  - The remaining check reproduced the empty-name issue. Kit reported a fix on ec81df9d1. Repeating the identical suite there.
- 2026-12-23T13:01Z All 34 adapted checks and TypeScript passed on Kit ec81df9d1. The test now uses the shared List, Look and Refresh readers. Empty optional text and entirely omitted values read as not-known.
  - The unchanged reader accepts a short commit identifier and treats explicit partial false as a full component. The fixture keeps Access and Look permission details pending T782.
  - The isolated patch passes whitespace and applicability checks against 056fbbf8c. Delivery remains pending T817. No preview changes or live calls.
- 2026-12-23T13:26Z Comparing OS T807 64cab202c with public Kit T817 ec81df9d1 and the isolated shared reader trial using generated messages. No service, endpoint, preview or installed app changes.
- 2026-12-23T13:28Z Replayed T807 serializer examples through both the public Kit client with an in-memory stand-in and the Store trial. List, Look and Refresh agree, including ten repeated progress messages followed by Offline or SourceDown and a closed partial stream. A disabled source suppresses refresh.
  - Two gaps in the Store trial. An unlisted source remains refreshable after a complete List and fails UnknownSource. Switching from an active refresh to a second one that fails can leave the old inventory marked current despite unseen work. Reproductions are in build/t508-service-contract/replay.log. Testing the first correction in isolation.
- 2026-12-23T13:29Z A complete source list now rules out a missing source in the isolated trial. The enabled source with update reason not-known still refreshed. The test first failed on the unchanged trial. With only this correction 40 cases passed, leaving the source-switch case failing separately. Access and Look permissions still wait for T782.
- 2026-12-23T13:31Z The second isolated patch reuses Stop Watching when a replacement Refresh is accepted. An unlisted source leaves active requests alone. The earlier List cannot make inventory current, and a later successful List can. No duplicate refresh or automatic retry.
  - Both regressions failed before their respective changes. The final TypeScript check and 42 generated checks passed, including six comparisons using the public Kit client with in-memory byte frames. Both numbered patches in build/t508-service-contract/ replayed exactly after shared-reader.patch on 056fbbf8c.
  - No service or socket was opened. Live integration, T782 permissions and owner review remain separate. No change to the preview or signed branches.
- 2026-12-23T13:32Z Preserving the reviewed trial in a separate local branch based on 056fbbf8c. Comparing each patch with the matching tested files and checking the minimum Kit source separately.
- 2026-12-23T13:32Z Reviewed the isolated shared reader patches and 42 passing checks. A complete inventory rules out an unlisted source. Switching sources while a refresh may finish makes the old inventory stale until a fresh List succeeds. Asked for the verified trial as a local branch only. The preview is unchanged.
- 2026-12-23T13:32Z The three staged patch steps match the original, first correction and final tested files byte for byte. The final test subtree is 6557ea51256e69d5a1a7efacd95c0421e4629ff1.
  - The base lacks Kit T817. The system package at 79e720394, the first revision with the empty text fix, matches ec81df9d1 in full. Checking it as an external dependency in a disposable copy.
- 2026-12-23T13:34Z Signed three local commits on kit/t508-shared-reader from 056fbbf8c. Shared reader a6842364b, missing source 40dac77e1 and refresh switch a19b96ef9. Verified all three SSH signatures and compared each test subtree with the corresponding reviewed files. The final worktree is clean. Only four files under apps/app-store/test changed.
  - TypeScript and all 42 controlled checks passed with the external Kit system package at 79e720394. The preceding 59e034a0d failed the empty optional text test. Kit T817 is required separately. Evidence is in build/t508-service-contract/branch/. No push, workflow, service or preview change.
- 2026-12-23T13:35Z T782 provided an example with access to rendering allowed while the request for all devices was refused. Look describes initial access before the person answers anything. Access describes the installed copy with current grants. Neither predicts future questions.
  - T807 at 6c776743a still reports both fields unavailable. Asked Kit and OS for generated examples before connecting T817. Verified the local trial commit a19b96ef9 against its tested subtree. No live access claimed.
- 2026-12-23T13:36Z OS confirmed that T782 follows T756. The first examples will cover all granted, partial and refused. Look and Access keep different names so the Store can distinguish initial access from grants already in effect. Until then both remain unavailable.
- 2026-12-23T13:40Z Read the generated Flatpak examples on base/app-look at 1d424a93e. An empty refused answer is known and distinct from a missing answer. Denial of all requests still leaves a baseline grant in the TEST image.
  - With partial access, rendering is allowed while all-device access is refused. The installed example changes after the grant. The typed T807 replies remain pending. Assigned an isolated comparison against the Store trial.
- 2026-12-23T13:40Z Kit T817 confirmed a follow-up with the typed permission examples once T807 publishes the interface. The current empty or missing cases remain distinct.
- 2026-12-23T13:43Z Comparing the three T782 fixture sets from 1d424a93e with the signed nonvisual Store trial. The generated observations remain separate from the future service contract.
- 2026-12-23T13:44Z Four isolated checks passed against the original T782 files and the Store trial a19b96ef9. A completed Look still exposes sizes when the T807 example says permission information is not available yet. Kit currently omits that field and has no Access call.
  - A known empty refusal is different from missing information. In the partial case, rendering access coexists with a refusal of all devices. The later installed grant removes that refusal without changing the earlier observation.
  - The TEST baseline remains even when every request is refused, including a separate session bus policy. Keep requests, effective access and refusals distinct. These examples do not predict future prompts or the production baseline. No parser, service schema or preview change.
- 2026-12-23T14:10Z The owner’s T516 answer is recorded in D410. Put Install only on the app’s page. The service checks the signed Store before installation. The first launch still asks about permissions.
  - Store removal keeps data. Settings owns the switch for automatic updates, on by default. A staged update takes effect at the next start. Other sources and downloaded packages are deferred.
- 2026-12-23T14:14Z Owner, 2026-12-23, on the first design
  - “This is WAY too simple. It's a store, there will be thousands of apps. Maybe if goal is to ship a v1 as soon as possible. But I think we can do better even for v1.”
  - Make a full browsing and discovery experience part of the first design. T851 supplies the action on the app page.
- 2026-12-23T14:14Z Owner, 2026-12-23, on the design quality
  - “Also, even the most principles of design are not followed here. Please find skills if you need to, or get reviews from other agents, but this is not acceptable.”
  - The next iteration will get a second visual review at real window sizes.
- 2026-12-23T14:15Z Starting a new discovery layout for a catalog with thousands of apps. Preserving the first draft separately, with no service or installation changes.
- 2026-12-23T14:22Z First light and dark Discover drafts ready in scratch at 1024 × 724 and 640 × 360. Featured art, category navigation, app icons and illustrated collections use local vectors. Sent both sizes for critique before moving the preview.
- 2026-12-23T14:28Z Reviewed ten revised drawings including 640 × 360. Discovery now shows labeled collections and an identifiable featured app. The search for audio returns 612 examples but repeats the same purpose and publisher pattern down the page. Vary them and give the empty and waiting states a purpose.
- 2026-12-23T14:31Z The scratch catalog now has 4,901 listings and preserves the three local examples. Search by app, publisher, category or purpose. Compact Browse and All Apps lead to alternatives without a search term.
  - In one offscreen draw, the audio query scrolled to Orchid Radio, opened its full permission details and returned to the same rows and query. The local fixture supplied the scroll and called the in-app selection and back handlers. No keyboard or live service check.
- 2026-12-23T14:34Z Signed locally on kit/t508-app at 9f16f65c1. The original snapshot is preserved at 27119db70. The focused App catalog entry and preview loader are unchanged in name and location.
  - The registered Store typechecked and drew 14 entries in both themes, including 640 × 360. All Apps sorts by display name. The 4,901-entry trial uses generated names, repeating illustrations by category and three original local examples. No service, keyboard verification, workflow or push.
- 2026-12-23T14:34Z Iteration 2 is registered on the original App catalog entry, signed locally at 9f16f65c1. I checked the registered large and compact renders and the final search with 613 matches. The earlier trial had 612 before the examples changed. Generated products now omit unrelated descriptions.
- 2026-12-23T15:15Z OS T782 landed in fef56bfad. Its generated examples distinguish the access an app would receive on installation, a refused request and the current rights of an installed app. A command error means no answer. The page will read the corresponding T807 Look through T817. No new prompt is implied.
- 2026-12-23T15:16Z OS and Kit confirmed that Look will distinguish granted and refused access, retain unknown kinds and separate the installation offer from current access. Asked to check the source and version in the examples before implementing the page.
- 2026-12-23T15:17Z Kit confirmed that Look already includes source and commit. Requested the same on Access for the installed copy and optional offered version text for the app page. Omit the version label if unknown. Compare commits even when two builds show the same version.
- 2026-12-23T15:21Z OS and Kit agreed in T807 and T817 to distinguish an unreadable set of rules from a refusal. The service will also say whether the app requested a right already granted by the image. The Store can now separate those two cases.
- 2026-12-23T15:40Z OS confirmed that a listing is selected for the computer’s architecture. Choose the source’s default branch if available, then stable, then the first branch by name. Look supplies the final branch. T807 and T817 will expose it. T889 showed why matching the name alone fails.
- 2026-12-23T15:45Z Starting an isolated, offline branch selection trial from T889 with generated sources, architectures and delayed refreshes. The owner preview stays unchanged.
- 2026-12-23T15:47Z T807 ranks matching architecture and ID by source default, stable, then Rust string order. Its metadata helper reads a branch without checking architecture. A mixed-architecture catalogue could therefore give the right offer the wrong description. Testing the split with generated examples.
- 2026-12-23T15:48Z OS has clarified the matching rule. An app entry needs an exact Flatpak bundle app/ID/ARCH/BRANCH. The component ID cannot identify a build. The original T889 trial included some entries without bundles, including the unprocessed Preview package metadata. Repeating the trial with the exact rule.
- 2026-12-23T15:48Z The metadata helper could select the description of a different app or architecture. OS agreed to require the complete Flatpak bundle including app ID, architecture and branch. The component ID alone cannot select the text or artwork. The local trial follows that rule.
- 2026-12-23T15:50Z Six offline branch checks passed with the revised Kit reader. The matching bundle alone supplies the ID and architecture, then the default, stable and bytewise UTF-8 order choose the branch. Verified conflicting desktop IDs, two sources, duplicates, missing metadata and stale replies through a refresh at the same path and time.
  - Of 5,407 generated components, 5,404 had matching bundles on x86_64. The other three include raw Preview metainfo. A generated bundle restored its search match. The available local Flathub audit contains summary and permission records, so it cannot establish coverage in a real AppStream file.
  - Trial choice only: collapse identical duplicates and omit an ambiguous winning branch without promoting a different branch. No change to the application or review.
- 2026-12-23T15:51Z OS confirmed the corrected helper now uses the full Flatpak bundle for the selected build. Its tests passed for mismatched app ID, different architecture, absent bundle and a Snap bundle. The scratch Store trial passed six offline cases. A real published catalog is still needed.
- 2026-12-23T16:45Z For the Store access page, use the service’s Look and Access answers. An app can request access it does not need here. Keep the full list available and distinguish a refusal from a proven failure to run. T527 corrects a known error for names under the app’s own ID before these reports can be shown.
- 2026-12-23T19:45Z The T997 review found Back is local to the button. When integrating the Store use the standard Back command only when there is history. Give the empty catalog a short accessible title and separate description.
- 2026-12-23T20:30Z T1023 found both ID.png and ID.desktop.png in local metadata. Keep each declaration with its size and scale. An exact bundle match alone does not distinguish two branches claiming the same path. The controlled reader withheld contested icons and dropped late reads after a refresh.
- 2026-12-23T20:31Z Asked OS on T807 and T669 to confirm active icon names and what is guaranteed when several branches declare one path. Local reads in T1023 relied on an unchanged active directory for one generation.
- 2026-12-23T20:33Z OS T807 confirmed that the Store should read the declared cached filename at 64 or 128 pixels and scale one. Of 3,031 declarations per size on arm64, 3,030 files were present, including all 135 with the .desktop.png suffix. The x86_64 check covered metadata only.
  - There is no build guarantee for a path shared by branches. Treat absent and contested files as unavailable for the offered build. T1023 used only a generated catalog for the read timings.
- 2026-12-23T20:50Z In T1033 two readers finished 24 real PNG icons in a median 97 ms compared with 158 ms for one. The first icon took 7.5 ms compared with 6.5 ms. The first icon at the 95th percentile took 19.7 ms compared with 12.6 ms.
  - This used the direct Linux arm64 reader and generated local sources. Measure the installed Store separately. The controller can already stop obsolete work and limit how many reads it starts.
- 2026-12-23T20:50Z The working controller in T1033 was a trial. T1036 brings the scheduling and cancellation behavior into the Store. The installed reader and visible design remain separate.
- 2026-12-23T21:40Z In T1063, replacing a catalog at the same path and timestamp put a new icon beside an old name. Replacing it back defeated checks on the path before and after the read. Keep the listing and artwork tied to one open catalog tree. Retire the old pair on refresh.
  - The Linux arm64 trial held three folder handles per source. At 24 icons, two checks per icon added 48 metadata calls. Read access from the installed package remains unverified.
- 2026-12-23T23:13Z T1099 verified a result can move when a second source with the same app ID arrives. At activation check the exact listing in current matches, then pass its ID and source. An open page uses the current page catalog with the branch and commit returned by Look.
  - Dropping the source chose a different publisher in the trial. Retaining an old catalog also kept obsolete art and text after reader replacement.
- 2026-12-23T23:14Z Correction to the T1099 note above. The trial proved a different source was chosen for the same app ID. The generated listings did not include a publisher.
- 2026-12-23T23:52Z OS is changing the apps service name to com.rougeos.Apps. Only two generated Offline replies in the Store tests use the earlier name. The app keeps the service reply intact. Follow the Kit change before the earlier name is retired.
- 2026-12-24T01:09Z OS T1142 found a fresh boot issue on the lab machine. Listing installed apps failed before the Store could read permissions. After OS removed the cause for one trial, the reader matched four installed apps and the six granted and ten refused permissions. A fresh boot with the repair is pending.
- 2026-12-24T02:32Z D413 applies to the Store as well. If someone tries to start a downloaded AppImage or plain executable, explain that a sandboxed package is needed. There is no Run Anyway choice. The existing catalog design is unchanged.
- 2026-12-24T03:14Z T1197 checked the two GTK appearance files on OS 41c40bf85. Keep every right in the report. Only group unconditional image reads with asked false and the exact names xdg-config/gtk-3.0/gtk.css and xdg-config/gtk-4.0/gtk.css.
  - A grant for a whole folder, a different origin or a request for the same file stays separate. Show missing information distinctly from zero requests. This affects the future Settings report as well.
- 2026-12-24T04:18Z OS T1188 is on main at 19d5c1992. The Store on 02425fd8d reproduced the T1197 results across 34 permission reports and 32 local service checks.
  - Keep both style files out of the app-specific list only for the exact default grants. The current catalog preview shows package declarations and does not read these service rows.
- 2026-12-24T06:21Z The existing Updates example says automatic installation is on. That fits the sample but the live page needs the current setting, including when Settings changes it while no job changes.
  - Keep the design unchanged during review. Only describe automatic installation as active when the current Watch has confirmed it.
- 2026-12-24T06:51Z The T931 read check now passes on a repaired x86_64 lab image. One installed app matched its permission report. This is the original reader under the signed-in account. Keep the newer update service and the Store window checks separate.
- 2026-12-24T09:13Z T1350 reviewed the existing catalog draft. It assumes automatic installation and maps every blocked operation to a signature failure. Use the confirmed Watch setting and actual reason.
  - Represent the offered build, the job and a running older build separately. After removing the account copy, check the image inventory before calling the app absent.
- 2026-12-24T10:17Z T1382 found a fresh offer may report no matching listing even when an older local catalog has one. In the live page, give current offer fields precedence and withhold conflicting detail and artwork. A missing name alone does not establish a mismatch.
- 2026-12-24T10:27Z T1387 suppresses prior detail and the large picture for both missing catalog reasons without removing a search result or claiming an uninstall. A different localized title alone cannot identify a changed catalog.
- 2026-12-24T13:26Z T1470 verified that the same ID can belong to a different source after Back. Keep the query and find the exact bundle and source in current matches. T1472 covers validating an action while catalogs change.
- 2026-12-26T13:23Z started: Prepare the naming inventory first, then revise the Store sample for the owner’s Dec 26 feedback. The registered preview and live controllers stay intact.
- 2026-12-26T13:23Z The current official names include Software on GNOME, Discover on KDE Plasma, App Center on Ubuntu, AppCenter on elementary OS, COSMIC Store on Pop!_OS, Microsoft Store on Windows, Google Play Store on supported Android devices and App Store on Apple devices. Sent the sources for review. Store remains a working name.
- 2026-12-26T13:26Z The owner’s naming comparison and choice are in T1667. Store remains a working title. Keep Discover, updates and browsing independent of this choice.
- 2026-12-26T13:27Z On b0ca50cfe I redrew the prior design off screen. Its list cards start icons flush at the press boundary and leave the far chevron just beside the next item.
  - The draft uses inset spacing on each side and Kit fills for rest and press. Discover now puts the weekly picks beside a separate numbered chart. T1592 still owns short-click timing.
- 2026-12-26T13:30Z The Store sample follows a publisher from an app page and opens either screenshot in the full window. A separate staged version waits until next launch. The Update Now example identifies Paperplane before it closes.
  - D410 and spec 17 preserve data on Store removal. The draft asks every time and places that information only inside the confirmation. No install, update or removal service is connected. The scoped types passed.
- 2026-12-26T13:33Z Signed the local design at 184a544ec on kit/t508-flow. App catalog and Narrow app catalog are in Apps/Store. The registered branch remains unchanged.
  - After adjusting the opening page, all three collection captions fit at 1024 × 724 and the larger screenshot control leaves the compass clear at 640 × 360. Scoped types passed. At both 1× and 2×, 14 entries and 18 private examples rendered in light and dark.
  - The downloads, rankings and launch states are generated. No live actions, input or verification suite ran. T1592 covers short clicks. T1667 covers the final name.
- 2026-12-26T13:36Z preview: canvas kit/t508-flow: Apps/Store/App catalog; Apps/Store/Narrow app catalog; Apps/Store/Large app catalog; Apps/Store/Featured app; Apps/Store/Library; Apps/Store/Updates
- 2026-12-26T13:36Z Reviewed the signed local design 184a544ec at both window sizes. Cards now have 12 pt of inner space. The 1024 × 724 opening view fits all three collection captions. At 640 × 360 the eclipse view uses 520 × 306. Both confirmations fit and default to Cancel.
  - In the sample only Paperplane needs to close. Current OS updates stage alongside open apps. Real publisher identities, charts, multi-app confirmation and service integration are separate. Kit T1592 covers short clicks and menu feedback. T1667 has the naming comparison.
- 2026-12-26T13:36Z blocked: Waiting for the owner’s review of the Store layout, browsing and confirmations in iteration 3.
- 2026-12-26T16:01Z preview: canvas kit/t1338-group-preview: Apps/Store/App catalog; Apps/Store/Narrow app catalog; Apps/Store/Large app catalog; Apps/Store/Featured app; Apps/Store/Library; Apps/Store/Updates; Apps/Store/Automatic update
- 2026-12-26T16:01Z Reviewed the additional Automatic update entry at 8588939c5. Strict types passed. Drew light and dark at both scales, including the 640 × 360 draft before, during and after the handoff.
  - Tally was 42% downloaded in all three controlled views. Waveform was already staged. Only the personal update showed Cancel. These are simulated states. No live actions or input.
- 2026-12-26T16:05Z blocked: Waiting for the owner’s review of the Store layout, browsing, confirmations and the running automatic update in iteration 4.
- 2026-12-27T04:05Z preview: canvas kit/t1338-group-preview: Apps/Software/App catalog; Apps/Software/Narrow app catalog; Apps/Software/Large app catalog; Apps/Software/Featured app; Apps/Software/Library; Apps/Software/Updates; Apps/Software/Automatic update
- 2026-12-27T04:05Z In T1667 the owner chose Software. The window title, toolbar, signature message and canvas group use that name in 6ae1079a7. All seven entries have their original titles. The package identifier stays the same.
- 2026-12-27T05:23Z T1963 used a generated index in two processes. Keep the original source mark when saving a catalog page. If it is missing on restore, wait for a fresh selection. A direct lookup by ID is separate.
  - A change reported before the press blocked Install, even in the same turn. A change still unknown to Software reached the recording service. Keep the post-install comparison from T1773. Test with the installed service when the page is connected.
- 2026-12-27T05:45Z In T1964 a private caller preserved the selected source through an index rebuild and refused incomplete records. In design review decide whether an unavailable saved page should stay in place for a new choice or return to results.
  - T1965 found that a retained job by itself grants no Cancel or source confirmation. Keep the original outcome separate from evidence about the copy installed now.
