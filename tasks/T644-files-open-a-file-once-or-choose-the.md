---
id: T644
title: Files — Open a file once or choose the default app for its type
status: in-progress
owner: Files actions agent
area: apps
created: 2026-12-23
updated: 2026-12-31T10:52Z
blocked: In the Open With dialog in Files, can you tell which app each icon belongs to as you scan the results? Try selecting Browser under Other Apps to see how opening a PDF once differs from changing its default app.
waiting: the owner
parent: T572
preview: canvas kit/t644-file-types: Prototypes/Open With/Open With: to try; Prototypes/Open With/Open With: when it comes up; Prototypes/Open With/Open With: what Always can save; Prototypes/Open With/Open With: long names, many apps; Prototypes/Open With/Open With: Files’ smallest window; Prototypes/Open With/Open With: no app lists this type; Prototypes/Open With/Open With: the file and the choice each have an answer
---

## Goal

Connect Files to the shared Kit entry point in T625. Let a person open one file in an app without changing the default, or explicitly choose the app to use for that type in future.

Keep the current selection and folder on cancellation, failure or a missing app. Consult the declared handlers through Kit.

## Thread

- 2026-12-23T08:01Z agent, iteration 1: Both examples simulate opening a file and changing a default. They use invented files and apps. Nothing starts and no system preferences change.
  - In Open With, use the toolbar to choose Photo Studio, then Open Once. Reopen the chooser and Preview is still the default.
  - Select Photo Studio again and check “Always use this app for this file type”. Set Default and Open makes it the default for this example.
  - In Default App Unavailable, double-click a picture. Even with one app left, you choose whether to use it.
  - your turn: Is it clear when your choice applies just once and when it changes the default?
- 2026-12-23T08:05Z agent, iteration 2: Two more examples show what happens when an app is unavailable. Both use simulated files and settings.
  - In No Other App, double-click a picture. There’s no replacement for the unavailable default.
  - In App Failed to Start, choose Photo Studio with Open Once, then with Set Default and Open. Both attempts fail, but only the second saves your choice in the sample.
  - your turn: Does the message make clear what happened to your default?
- 2026-12-23T09:08Z agent, iteration 3: Two new examples use simulated launches and preferences.
  - In Only One Viewer, use Open With, check Always and choose Set Default and Open. Reopen the chooser to see Preview marked as your default.
  - In Can’t Read Preferences, double-click a picture and choose an app. Open Once is available, and Always explains why saving is disabled.
  - Is it clear when you can save a choice and when you can only open once?
- 2026-12-23T22:23Z agent, iteration 4: Start with “Open With: to try”. Choose Books for Lease.pdf, tick Always, then double-click Preview. Only Books had your permission to become the default, so this opens in Preview once. Ask Again shows what the chooser remembers.
  - The sample uses invented apps and files. It never opens a document or changes your preferences. Find Apps in Store would pass only the file type.
  - In the comparison, do you prefer the list with icons (A) or the radio buttons (B)?
  - Separately, should Other Apps let you try a file once in an app that doesn’t list that type? I’d allow that and reserve Always for apps that do.
- 2026-12-26T10:28Z owner: - I'm not sure we need a "choice can't be read". The entire files app will be based on its SQLite db, if that db doesn't work, nothing works.
  - The app list is good.
  - I think I'd like to see an option where we use two buttons instead of a checkbox to decide open once/always open.
- 2026-12-26T12:02Z agent, state: I’ll show Open Once and Always Open as separate actions. An unavailable viewer preference can be handled when it actually occurs. It does not need its own standard step.
- 2026-12-26T13:32Z agent, iteration 5: Open “Open With: to try” and pick Preview. Open Once is the default. Only Always Open changes the sample’s choice for future PDFs. Use Ask Again to compare them.
  - The three buttons stay in view in the smallest window. Other Apps can be tried once. No files open and no real preference changes. Do the two buttons make the difference clear?
- 2026-12-27T04:42Z owner: - For the standard list control we use: when selecting an item that's partly out of scroll, and we scroll into view, it shouldn't align the bottom edge with the bottom of the scrollview, but instead add an extra space, probably to match our bottom padding. We can have a dedicated task for that so that I can properly test it in isolation.
  - The three button layout works well.
  - You can try this app once wording is confusing. Also... how confident are we that these are ACTUALLY can't open the file?
  - For the dialogs with icons, let's try the icon to the right of the title.
- 2026-12-27T04:43Z agent, state: The sample only knows which file types an app lists. An app under Other Apps might still open the file. I’ll say that support is unknown and keep the three buttons. I’ll also ask Kit for an isolated scrolling example and a dialog with its icon to the right of the title.
- 2026-12-27T04:49Z agent, iteration 6: Reopen Open With and select Browser under Other Apps. It might open a PDF even though it doesn’t list PDFs. Open Once stays available. Only a suggested app can become the default in this sample.
  - In the last example each icon follows the result it belongs to. How does that placement look? The separate scrolling trial is T1953.

## Done when

- [ ] Review the interaction with the owner. Verify one-time opening leaves preferences unchanged.
- [ ] Verify explicit changes appear in Settings. When a saved app is gone, let the person choose again.
- [ ] Open an actual file on the installed system with a declared handler.

## Log

- 2026-12-23T06:17Z Depends on the Kit T625 interface. The first example for Preview is opening a local image while keeping the default unchanged unless requested.
- 2026-12-23T06:30Z Asked Kit how to pass exact Linux names through the chooser and distinguish cancellation, delivery, a missing handler and denied access. Two different byte names can look identical in Files (T526).
- 2026-12-23T06:37Z Kit confirmed that T625 will accept exact filename bytes and distinguish delivery, cancellation, no app and refusal. The caller interface is still being written.
- 2026-12-23T06:45Z For T576 the Apps coordinator requested Files as the image default for folders wherever it ships. Another installed handler alone should leave that default intact. The person’s explicit choice takes precedence.
  - OS will check the system list. The entry must be absent in images without Files. The scope of folders Files accepts is unchanged.
- 2026-12-23T06:56Z Reviewed the three proposed Kit calls. They cover plain Open, Open With and listing available apps. Check a missing saved app with no alternative and with just one. Keep access refusal distinct from a missing answer and avoid retrying an uncertain delivery.
- 2026-12-23T07:11Z OS T576 tried the directory default with a stand-in desktop entry in a development image container. Files remained the default beside another handler and an explicit user choice took precedence. Our package declares inode/directory. The corresponding check in a real session remains outstanding.
- 2026-12-23T07:41Z assigned: Files actions agent
- 2026-12-23T07:41Z started
- 2026-12-23T07:41Z Kit has written the caller interface on kit/t625-default-apps. Prepare the Files controller on generated inputs while Kit runs the corrected package. Keep the regular Files design and the other previews available.
  - Start with one Open on an image. Preserve the exact file name and selection. A second press during delivery must not submit again. A missing answer is distinct from cancellation because another app might have received the file.
- 2026-12-23T07:43Z The T625 candidate at 42b49418a provides default Open, one-time Open With and listing handlers. It offers no call to save a future default yet. Keeping that step separate.
  - Preparing a controller on generated inputs. The selection stays with Files while a request is pending, cancelled or declined.
- 2026-12-23T07:46Z Staged the controller against T625 at 42b49418a with the candidate packages isolated under build. Files typecheck passed. The hook accepts only file entries and hands Kit the selected key and every parent as exact bytes.
  - Os-level choices are simulated in the upcoming checks. No app has been launched, no preferences changed, and there is no visual registration.
- 2026-12-23T07:52Z Five focused nonvisual checks and the Files typecheck passed against T625’s candidate. They exercise byte names and lookalike text, explicit replacement after a saved handler disappears, one-time launch selection, same-turn duplicate requests, cancellation, an uncertain delivery, stale results and distinct refusal reasons.
  - The controller cannot write preferences. The tests supply declared apps and responses, so actual preferences and delivery on the installed system remain unchecked.
- 2026-12-23T07:53Z Reviewed the controller and five generated cases. Stage the one-time Open With interaction and a separate explicit change of default. Include the missing saved app case. Keep both actions simulated until Kit supplies the chooser and writer.
- 2026-12-23T07:56Z Staged the isolated design with JPEG samples. Open With offers the declared apps and marks the current default. Remembering an app requires a separate choice. A missing saved app leads to an explicit selection, even with a single remaining app.
  - The controller is still on generated responses. The sample retains its default only while the example is open. No matching module at c08219bbb, so the offscreen copy uses 1d35177c5, where the Files sources and dialog controls match.
- 2026-12-23T07:56Z Files typecheck passed. Drew the starting selection, the one-time choice, the explicit change of default and the missing saved app in both appearances using the existing matching module. In the last example, Open Once stays disabled until the remaining app is chosen.
  - The coordinator has the drawings for review. No preview was registered and no native build was added.
- 2026-12-23T07:57Z Reviewed the initial toolbar, ordinary chooser, explicit change of default and missing saved app. Open Once is distinct from Set Default and Open. Even with only one replacement left, the user must pick it before opening. Cleared the two generated design entries for review.
- 2026-12-23T08:01Z Kit’s chooser will provide the localized singular name of the type. Added a separate File type line and made the explicit choice “Always use this app for this file type”. Shared the wording and single-file scope with T625.
  - The approved design branch kit/t644-files-chooser-design uses the existing 1d35177c5 module. No additional compilation. Typecheck passed with T625’s candidate type definitions. Both entries and the three dialog states drew offscreen in light and dark.
- 2026-12-23T08:01Z preview: canvas kit/t644-files-chooser-design: Open With; Default App Unavailable
- 2026-12-23T08:02Z Staged a separate status row for a missing default with no replacement. A failed app start says whether the new default was saved. A one-time launch failure makes no claim about preferences. The selection stays visible. Dismiss only clears the message.
  - Typecheck passed and all three states drew in both appearances without registering any more entries. Kit T625 confirms that saving a default and opening will answer separately.
- 2026-12-23T08:04Z At the minimum 680 × 360, messages wrapped and Dismiss remained visible for a long name containing spaces. A separate 240-character name without spaces overlapped Dismiss. Kit does not yet break long words. Reported this and will keep the variable name in a single truncating line above a wrapping explanation.
- 2026-12-23T08:05Z preview: canvas kit/t644-files-chooser-design: Open With; Default App Unavailable; No Other App; App Failed to Start
- 2026-12-23T08:05Z The status now puts a long name in a truncating title and wraps the explanation beside Dismiss. At 680 × 360, Dismiss remains clear for a long sentence and a 240-character uninterrupted name. The two failure examples joined the initial two in iteration 2. There was no open preview.
  - A separate draw for an unanswered request says the app may still open the file. A case with no previous default makes no claim about a missing one. Neither state is a new preview entry.
- 2026-12-23T08:05Z Confirmed the filename drew over Dismiss in a 680 × 360 pt window. Kit has T687 for the shared behavior of text with no spaces.
  - The status distinguishes a failed launch after saving a default from a one-time failure. An unanswered launch can still succeed, so the message must not invite an automatic retry.
- 2026-12-23T08:05Z Reviewed the corrected minimum-size samples. Dismiss is clear beside the 240-character filename and the saved default message. A launch with no reply says the file may still open.
- 2026-12-23T08:59Z OS landed the image defaults in c972fac7a. Folders go to Files where it is installed. The user’s explicit choice comes first. The desktop’s refusal entry is internal and should never appear as an app in the chooser.
  - The image supplies the list of script and text types handled as text. Check the Kit contract against it before integrating the chooser. The design uses sample names and no real defaults.
- 2026-12-23T09:00Z Read-only comparison with OS c972fac7a and Kit eb73836c0. GIO’s text-first fallback for scripts and JSON differs from Kit’s deliberate exact-kind matching. T625 owns that policy. Files continues navigating folders internally.
  - Kit can infer a default from a sole candidate. The sample disables saving the current effective default, which would prevent pinning it before a second app arrives. Kit’s unavailable result also includes unreadable preferences. Sent both differences for the shared chooser review. No design changes.
- 2026-12-23T09:01Z Kit confirmed that Always can save the only available viewer. An unreadable preference file needs a different explanation from a missing saved app and must never be overwritten. The shared chooser will offer text editors for types on the OS list.
  - Stage these states separately from the current design. Confirm the one-time open behavior with Kit before presenting a choice.
- 2026-12-23T09:01Z Staging a separate design on the registered sample’s Kit revision. The sole viewer can become a saved choice. A preferences read failure must leave the original data untouched. Checking with Kit whether Open Once remains available.
- 2026-12-23T09:01Z Kit confirmed that an unreadable preference file still allows opening once. Disable Always and explain why beside the control.
- 2026-12-23T09:05Z Kit confirmed a one-time choice remains available when preferences cannot be read. Staged Only One Viewer and Can’t Read Preferences in an isolated copy. The latter disables saving, explains why and supplies no writer. Both missing and unreadable preferences use distinct text through Open and Open With.
  - A sole viewer or system choice can be saved explicitly. Once saved, the viewer is marked as the default. The four earlier samples remain. Typechecking used a local copy of the announced interface pending the real package.
  - The existing host drew both appearances including 680 × 360. For each preference problem, the two simulated entry routes drew identical dialogs. Live input, launches and preference writes remain unverified. The registered preview has not changed.
- 2026-12-23T09:07Z Reviewed how Open With and double-click handle an unavailable app and unreadable preferences. Both paths produced identical pictures for each case in light and dark mode.
  - The sample lets someone save the only viewer or the system suggestion as their own default. If settings cannot be read, choosing an app still allows Open Once.
  - This was an offscreen review with simulated files and choices. Live input, launching and writing preferences remain to be checked.
- 2026-12-23T09:08Z preview: canvas kit/t644-files-default-source: Open With; Default App Unavailable; No Other App; App Failed to Start; Only One Viewer; Can’t Read Preferences
- 2026-12-23T09:08Z Iteration 3 registered six entries while the preview was inactive. The prior checkout remains available. No native build, preference writes or app launches.
- 2026-12-23T09:09Z Kit published the updated default source and refusal reasons at 84a98052b. Checking an isolated copy of the registered chooser against those declarations.
- 2026-12-23T09:10Z The six-entry Files design now also passes the focused typecheck against Kit 84a98052b. The separate source copy matches the registered Files source. The compiler read Kit’s actual apps and platform types, including ChoiceReason, DefaultFrom, appsForFile and openFileWith.
  - No source change was needed. This checked type compatibility only. No launches, preferences or native build.
- 2026-12-23T11:33Z Applied the T674 panning fix to the active preview at 31e6cde12. The canvas sources match main and Files edits are unchanged. Typecheck passed with the existing T625 sample declarations. Without that mapping this older branch cannot find the proposed apps package. No gesture sent to the preview.
- 2026-12-23T13:38Z Kit T625 will refuse handoff of a temporary file because the receiving app has its own temporary folder. Proposed localized explanation for that outcome, with no app named and no retry.
  - “Copy this file out of the temporary folder before opening it in another app.”
- 2026-12-23T14:24Z T854 and T855 reproduced clipping at 680 × 360. Six viewer choices partly hide both buttons. With nine the actions are gone. Kit T860 tracks the constraint. Keep the controls available while the choices scroll.
- 2026-12-23T14:27Z Kit accepted the T860 case. Its proposal keeps the title and buttons visible and lets the description and choices scroll in a limited height. Verify focus tracking in the shared overlay.
- 2026-12-23T19:45Z T997 found that accessible Open selects and invokes in one call. The draft checks the requested name against the previous selection. A newly selected document can miss its first Open.
  - Bind the request to the invoked key and folder. Dispatch once when that selection matches, and discard it on navigation or another selection. Preserve T921 ordering for an explicit multi-file Open. T1001 covers Table availability.
- 2026-12-23T19:47Z T1002 covers one document invoked while selection changes. Keep the existing preview untouched until review.
- 2026-12-23T20:06Z T1002 passed its controlled selection checks. After Kit T1001 lands, pair onOpen with isOpenable from the row and chooser capabilities. A selectable row can still lack Open. The keyboard command uses the current selection.
- 2026-12-23T21:06Z Kit T625 now has a candidate preference writer. In T1044 check the two actions from Set Default and Open separately. A delayed write must leave the explicit Open free to proceed. The registered design is unchanged.
- 2026-12-23T21:11Z T1044 reproduced an extra preference write after a double press and a write from an obsolete chooser, both in a trial that saved from the view. T1050 puts the explicit choice behind the controller check that already protects Open. Keep a fresh lookup when the chooser opens again.
- 2026-12-23T21:21Z Kit T1051 now reports whether another file type’s default changed during a save. T1050 will retain this alongside the outcome of opening the file. Keep a fresh chooser read. Do not try to undo another preference change.
- 2026-12-23T21:50Z Kit T625 identified the overlap with its Open With window. Proposed one design round here, preserving the existing examples and comparing radio buttons with a longer list. The current preview remains available. The Store has no link for a file type yet.
- 2026-12-23T21:57Z Kit agreed to one design review in this thread. Keep all six examples and wait for the T625 pictures before changing Open Preview.
  - Include one policy question with the comparison. May someone open a file once in an app that does not list the file type? Keep that feature and Find Apps in Store as proposals until answered.
- 2026-12-23T22:05Z Reviewed the interactive example and the light and dark comparison pictures from Kit T625. At 680 by 360, Always falls below the visible choices. Asked for a compact example and to keep that choice reachable.
  - Kit confirms delivery only. Use Sent to Preview and avoid promising that the previous default survived a failed write. Asked for the prototype on the main runtime before changing the preview.
- 2026-12-23T22:17Z Reviewed the updated Open With example at 113948fd6. The new wording distinguishes delivery from starting an app. Asked Kit to bind Always to the exact app selected even if a second press arrives on another row before a render. Hosted input checks are underway.
- 2026-12-23T22:21Z Reviewed c41184fb4. The double press now checks that the app matches the one chosen for Always, and the app row reads the current selection. Keep the existing preview until the pointer and keyboard trial is complete.
- 2026-12-23T22:23Z preview: canvas kit/t625-chooser-preview: Prototypes/Open With/Open With: to try; Prototypes/Open With/Open With: a list or radio buttons (compare); Prototypes/Open With/Open With: when it comes up; Prototypes/Open With/Open With: what Always can save; Prototypes/Open With/Open With: long names, many apps; Prototypes/Open With/Open With: Files’ smallest window; Prototypes/Open With/Open With: no app opens it; Prototypes/Open With/Open With: the file and the choice each have an answer
- 2026-12-23T22:23Z Reviewed the eight entries for c41184fb4 against the hosted result gh-51451603249. The logs show 19 structural checks, 45 input checks and all eight drawings in both themes. I inspected the comparison, the normal chooser and the small window, including the two separate answers when the default cannot be saved.
  - At 680 by 360 the old Files prototype behind the dialog hides Name. The actual application, the no-reply case and the order where a double press overtakes a render remain unverified. The preview stays in the existing T644 thread.
- 2026-12-23T23:02Z Kit T1001 has landed. T1054 reproduced and corrected four skipped Open actions when a previous viewer or default was still pending. Keep the T1001 edit and eligibility guard at integration. The live document action is still disconnected.
- 2026-12-24T02:32Z D413 rules out launching a downloaded AppImage or plain executable. Explain why when someone tries to start one. Opening a document with an installed viewer remains a separate action.
  - On main the installed app list passes an ID to startApp. Document opening uses openFiles. No direct execution in the app sources. OS enforcement is still open in T276.
- 2026-12-24T03:10Z T1195 found that a delayed layout or file check can reach Kit after a second press. T1198 covers preserving the original request or declining to bring the viewer forward.
  - When wiring the chooser, compare the current selection before submitting the chosen app. A forced selection change and an old callback in the same call stack can still use the earlier file before the next render.
- 2026-12-24T05:56Z Kit T1198 supplies takePress on its integration branch. T1266 covers the existing row controller and a choice delivered before a changed selection renders. Quick Look still needs the displayed item if Open stays.
- 2026-12-24T06:01Z Reviewed T1266 against Kit T1198. The table now saves the original press before it waits. An old chooser cannot save a default or open the file as the selection changes. A sort change can also retire the chooser. This is controller work only.
- 2026-12-24T06:48Z In T1288 an old Open With request reached a different viewer after the chosen account copy vanished. Both had the same desktop ID. The recorder received the system viewer. Kit T1290 covers a changed choice before launch or saving a default. The design round is unchanged.
- 2026-12-24T07:19Z T1300 repeated 70 close and reopen cases using real Files controllers and generated host answers. A queued reply made no new call. Only a forced callback during teardown could try to use a closed browser and, after a refused window deletion, submit Open and Save.
  - When connecting the chooser, check the browser and session are still live before reading the row or starting or cancelling work. A submitted request continues independently. Native gesture timing remains to verify.
- 2026-12-24T11:17Z T1413 followed two selected JPEG names through the existing Open controller. Each produced one call with its own press and original filename. Browse Home on main still opens only a directory. Preserve that navigation and the command state when connecting the file action.
- 2026-12-24T13:08Z T1458 confirmed one valid two-document Open reached the chosen generated viewer once on the installed arm64 system. Both path and content pairs arrived in order. T1460 checks the case with two different viewers.
- 2026-12-26T13:15Z Reviewing the current list sample for Open Once and Always Open. The next design will keep Cancel and make saving an explicit choice.
- 2026-12-26T13:22Z I copied the accepted app list from the prior chooser into an isolated preview based on current main. The copied prototype passes focused types. The new draft will reserve Always Open for an explicit press and keep Open Once on Return and double-click.
- 2026-12-26T13:30Z Signed local design dd1fcb880 with the T1664 pinned actions. Open Once is the default, and double-click takes the same one-time path. Only an explicit Always Open can change the sample preference. Cancel stays independent.
  - The accepted list remains. I removed the radio comparison and the separate unreadable-preferences example. Focused types passed. All seven examples drew in light and dark at 1× and 2×. Live input and installed behavior remain unverified. The registered preview is unchanged pending review.
- 2026-12-26T13:32Z preview: canvas kit/t644-open-choice: Prototypes/Open With/Open With: to try; Prototypes/Open With/Open With: when it comes up; Prototypes/Open With/Open With: what Always can save; Prototypes/Open With/Open With: long names, many apps; Prototypes/Open With/Open With: Files’ smallest window; Prototypes/Open With/Open With: no app opens it; Prototypes/Open With/Open With: the file and the choice each have an answer
- 2026-12-26T13:32Z Reviewed the list in dd1fcb880 with Kit Dialog e67b08bc6. At 680 × 360 the list scrolls and both choices and Cancel remain in view. Only Always Open requests a saved default. Open Once and double-click pass a one-time request. The error handling remains available without a separate routine screen. The in-place sample does not check native key routing.
- 2026-12-26T13:32Z blocked: Waiting for the owner’s review of Open Once and Always Open in iteration 5.
- 2026-12-26T14:10Z Kit 8c92c85e1 keeps Cancel and the default side by side and limits the alternate to one line. Open Once and Always Open use the same interface. Check the longest translations at the narrowest width when integrating the final Dialog.
- 2026-12-26T15:28Z Kit T1664 is on main in 4d1679ffb. Its Dialog matches the final 8c92c85e1 control. Open Once and Always Open use the same interface as iteration 5. Recheck long labels at the narrow width when adopting it.
- 2026-12-27T04:43Z unblocked: The owner reviewed the three actions and asked for clearer support wording and two shared control examples.
- 2026-12-27T04:44Z Owner, 26 December 2026 in T644
  - For the standard list control we use: when selecting an item that's partly out of scroll, and we scroll into view, it shouldn't align the bottom edge with the bottom of the scrollview, but instead add an extra space, probably to match our bottom padding. We can have a dedicated task for that so that I can properly test it in isolation.
  - The three button layout works well.
  - You can try this app once wording is confusing. Also... how confident are we that these are ACTUALLY can't open the file?
  - For the dialogs with icons, let's try the icon to the right of the title.
  - 2026-12-27T04:43Z agent, state: The sample only knows which file types an app lists. An app under Other Apps might still open the file. I’ll say that support is unknown and keep the three buttons. I’ll also ask Kit for an isolated scrolling example and a dialog with its icon to the right of the title.
- 2026-12-27T04:44Z The separate scrolling preview is T1953 in Kit. The icons here belong to individual outcomes in OpenWithAnswers. Place each beside its own title in the sample.
- 2026-12-27T04:46Z The sample knows which file types each app lists. Other Apps may still open the file. Preparing the wording and outcome icons in a separate draft on kit/t644-support, leaving the current preview available.
- 2026-12-27T04:47Z Prepared the private Open With draft. Other Apps now explains that the file type is unlisted, and choosing one says “This app may not open this file type.” Selection, buttons and scrolling are unchanged.
  - Each outcome has a wrapping title followed by its icon, with details below. Reviewed the five-file diff and git diff --check passed. Drawing review remains with the Apps coordinator.
- 2026-12-27T04:48Z I reviewed seven examples from the local draft in both appearances. The three buttons still fit the small window. The result icons now follow their individual titles. The earlier branch has an older canvas. Repeating the drawing on the current canvas before posting.
- 2026-12-27T04:49Z preview: canvas kit/t644-file-types: Prototypes/Open With/Open With: to try; Prototypes/Open With/Open With: when it comes up; Prototypes/Open With/Open With: what Always can save; Prototypes/Open With/Open With: long names, many apps; Prototypes/Open With/Open With: Files’ smallest window; Prototypes/Open With/Open With: no app lists this type; Prototypes/Open With/Open With: the file and the choice each have an answer
- 2026-12-27T04:49Z Reviewed local design ecb4ae0ab with the current canvas from 81a04aeba. Scoped types and all seven drawings passed in light and dark. The three actions fit at 680 × 360. Each outcome has its own icon just after its title. Suggested and Other Apps still use sample declarations. No file was actually opened.
- 2026-12-27T04:50Z blocked: Waiting for feedback on the wording and result icons in iteration 6. T1953 tracks the separate scrolling example.
- 2026-12-27T05:30Z The current iteration on kit/t644-file-types already includes the keyboard padding change from T1628. Kit T1953 covers the padding after a click.
- 2026-12-30T22:37Z Kit is drawing one desktop Open With dialog in T2658, based on this example. Files will call it and keep the folder and selection. The wording and outcome icons in iteration 6 still need feedback.
  - Asked Kit to preserve the exact file name, distinguish a saved default from a fallback, report opening and saving separately, and distinguish an uncertain delivery. See Opening documents in the Files spec.
- 2026-12-30T22:40Z I reviewed Kit’s proposed call. The desktop handles the case with no app and offers Find Apps in Store with just the file type. Files presents the separate outcomes for opening and saving, without repeating an explanation already shown. Asked for the app name, file type, and a way to tell when the desktop already handled the outcome. The call is still a proposal.
- 2026-12-31T00:54Z The owner, 2026-12-30, on T1953
  - “For the table, 3 is good. For the Files list, 4 is good. Can we standardize the larger list as a kit component too?”
  - Kit is moving the large list into the library in T2834. Files will call the shared Open With dialog in T2658. The list in this preview is only a prototype. The placement of result icons is still open.
- 2026-12-31T00:54Z blocked: Waiting for feedback on the result icons in iteration 6 and the shared Open With dialog in T2658. The scrolling margin is settled at 4 pt for the app list.
- 2026-12-31T00:55Z Kit confirmed that T625 supplies the call to Open With. It returns separate results for opening the file and saving the default. T1290 covers a change to the chosen app while the dialog is open.
- 2026-12-31T03:49Z Kit’s shared Open With dialog landed in desktop 83. Asked Kit to schedule the call from Files in T625. Keep the file selected on Cancel and show the outcome of opening separately from any change of default.
- 2026-12-31T03:49Z blocked: Waiting for feedback on the result icons in iteration 6 and for the Files entry point in T625. The shared dialog landed with desktop 83.
- 2026-12-31T07:05Z blocked: In the Open With dialog in Files, can you tell which app each icon belongs to as you scan the results? Try selecting Browser under Other Apps to see how opening a PDF once differs from changing its default app.
- 2026-12-31T10:52Z Kit completed T2834 in desktop 84. I read the framed list entry. Files will use the shared Open With dialog through T625. Leave the sample list in the preview only. Result icons still await review.
