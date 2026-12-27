---
id: T497
title: Onboarding — Resume setup from the answers already saved
status: in-progress
owner: apps-t497
area: apps
created: 2026-12-22
updated: 2026-12-27T22:02Z
blocked: Waiting for the owner to compare the top bars and shorter setup flow in iteration 4.
waiting: the owner
parent: T118
preview: canvas kit/t497-look: Apps/Onboarding/Welcome to Rouge; Apps/Onboarding/Welcome to Rouge (soft controls); Apps/Onboarding/Personal setup
---

## Goal

Follow D501 and T461. Coordinate with OS and Kit on which answers can be collected before and after sign-in (Q502).

## Thread

- 2026-12-23T12:14Z agent, iteration 1: Choose Calendar and Mail for a sample account, then pick calendars and mailboxes.
  - Try Back and Cancel with a partial selection, or Skip to see the saved choices.
  - The preview uses generated data and resets when reopened. The standalone sample saves locally. Neither changes accounts or settings.
  - your turn: does the flow feel right, or what would you change?
- 2026-12-23T14:23Z owner: Is this supposed to be the OS onboarding or a single app's setup wizard? If it's the OS onboarding, I'm going to need something more comprehensive, and probably re-use the Sand background from the lock screen, in gold color.
- 2026-12-23T14:23Z agent, state: seen
- 2026-12-23T14:24Z agent, state: This is for OS onboarding. The first preview only demonstrated resuming one account setup step. I’ll show the full first-run experience starting at Welcome, try the lock screen’s Sand background in gold, and keep optional account setup later in the flow. I’m checking where sign-in belongs with OS and Kit.
- 2026-12-23T14:39Z agent, iteration 2: Start at Welcome to Rouge on the lock screen’s gold Sand background. Try Accessibility from Welcome, then set language and keyboard, continue offline, and follow the sample through the first account, recovery and sign-in.
  - Personal setup shows where a later user might start. It leads through appearance, apps, accounts and backup to a simulated desktop. T864 asks where the handoff belongs.
  - This preview uses invented choices and resets when closed. It never asks for your password or changes your system. The earlier saved-answer example remains separate.
  - Does the sequence feel complete for the first time you start a new computer?
- 2026-12-26T08:23Z owner: Have another agent review the flow, some of it makes no sense here.
  - Also, let's use the real animated background.
  - Also, let's try with a fixed window size (the controls and content inside can change size).
- 2026-12-26T12:01Z agent, state: A second reviewer found that the sample creates the account before recovery is confirmed and treats skipped setup steps as finished. I’ll fix both, remove the duplicate computer summary and use the animated background with a fixed window and panel.
- 2026-12-26T13:09Z agent, iteration 3: Try Welcome to Rouge offline. Confirm recovery, then sign in to reach one editable overview. The panel stays the same size over the lock screen’s animated gold background.
  - Open Personal setup to try a second user online. Skipped choices stay marked Later. Both entries simulate setup and reset on reopening. Use sample details only.
  - Does the handoff after sign-in make sense now, and how does the fixed panel feel?
- 2026-12-27T03:53Z owner: Ok. better. Things to change:
  - The top right bar should be the one we have on the lock screen. I do like the style you have for the accessibility button though, so let's try one version of that bar that is tweaked to look like that.
  - We should also animate the desktop with the same lock screen animation at the end. This whole flow should be built with shared component with lock screen.
  - Some screens still make no sense:
  - Welcome: ok.
  - Language and keyboard: ok (let's try to detect what we can).
  - Wifi, why this choice, show a list right away.
  - Timezone: where are these suggestions coming from? If we're connected to a network, we should be able to guess and offer a good default, but we need a real list of cities to pick from in case the user wants to override.
  - Name computer: not needed. Let's go for a default name, maybe from the username. Easy to rename from settings later.
  - Account: ok.
  - Recovery key, only for offline accounts. But since we don't yet support online accounts then sure whynot.
  - The next button shouldn't be "create sample account" though. That makes no sense again.
  - Why Are we asking for language and keyboard AGAIN to the same user? And even for a first sign in of a new user, I think we can go with the system defaults and let them change in settings later if needed.
  - Theme: yes. Default apps/mail/calendar, not at this stage. We will offer this the first time they open the mail app, or a new file type that we don't have a system app for or something.
  - Backup: same. We might offer a notification after a few days to offer it. Not needed here.
  - What we could offer in addition to the theme: accent color + wallpaper. And maybe by default we match these two (changing they only pick a wallpaper, and we match the accent color automatically. Picking the wallpaper changes the background right away.
  - Go to desktop: use the standard lock screen animation to go from wallpaper to desktop. Don't duplicate, re-use existing components, and make them moregeneric if needed.
- 2026-12-27T03:53Z agent, state: I’ll simplify first run, show networks right away and use a searchable city list. I’ll keep language and keyboard on the first pass only, leave personal setup to appearance, and work with Kit on reusing the lock screen bar and desktop transition.
- 2026-12-27T04:14Z agent, iteration 4: Reopen Welcome to Rouge and compare the top bar with Welcome to Rouge (soft controls). Try going offline or picking a network, then search for a city. The city list comes from the time zone database. The network suggestion and sign-in are simulated.
  - Personal setup goes straight to appearance. Pick a wallpaper to see the background and accent swatch change, then try Go to Desktop. Which bar do you prefer?
- 2026-12-27T04:50Z agent: I’d pick the standard bar. On the brightest wallpaper, its background keeps the network and accessibility icons easier to see. Both versions are still in the preview.

## Done when

- [x] A restart preserves a partial answer, distinguishes a deliberate skip and derives the next applicable question without a step counter.
- [ ] Check the running app from a clean installation on main.

## Log

- 2026-12-23T11:58Z assigned: apps-t497
- 2026-12-23T11:59Z started: Reading the restart contract and setup boundaries. The prototype will use generated inputs and isolated SQLite.
- 2026-12-23T12:00Z Using the Calendar example from spec 10. A saved selection can be unfinished, and Back must reopen the previous answer even before it changes.
  - The local branch kit/t497-app starts at f0c1236a6. Sign-in and account creation stay outside this example (Q502).
- 2026-12-23T12:03Z Created apps/onboarding with the Kit template. Only the two generated Onboarding workspace entries remain in the root lockfile.
  - The sample will ask which apps to include. Calendar and Mail each have a conditional picker so changing one choice can preserve the other.
- 2026-12-23T12:04Z The live query now derives active questions from the chosen apps and the first unfinished answer. SQLite keeps an edit separate until confirmation or cancellation.
  - Back opens a saved draft immediately. Removing an app clears only its dependent response in the same transaction.
- 2026-12-23T12:06Z Built the app screens and six canvas entries. The focused TypeScript check passed under the shared Apps lock.
  - The root lockfile diff is limited to two new entries and the canvas source matches main. No preview registration or visual verification.
- 2026-12-23T12:07Z Sent six offscreen canvas entries to Apps for review before registration.
  - The first snapshot required a named count in the localized summary. After that fix all six entries rendered in both appearances with the existing module. No owner window opened.
- 2026-12-23T12:08Z Reopened the isolated sample through the data layer in fresh Node processes. A partial calendar selection and an untouched Back edit both returned. Cancel recovered the earlier selection.
  - Skipping calendars reopened Mail with the draft intact. Removing Calendar preserved Mail and adding Calendar back asked only that question.
  - A stale action and a read-only write left the draft intact. An empty edit survived and Cancel restored the confirmed choices. No window or UI verification involved.
- 2026-12-23T12:08Z checked: A restart preserves a partial answer, distinguishes a deliberate skip and derives the next applicable question without a step counter.
- 2026-12-23T12:10Z Documented the standalone database location, disposable canvas fixtures and open sign-in boundary. The save-error fixture now clears its simulated failure on the next attempt.
  - The app-only type check and staged diff check passed. No Kit source changes.
- 2026-12-23T12:10Z Local commit e359b6f80 on kit/t497-app contains the sample, six canvas fixtures and its workspace entries. No push or CI.
  - Q502 is still open. The Apps coordinator has the request for OS and Kit to agree on ownership before sign-in and reuse of shared settings.
- 2026-12-23T12:10Z blocked: Waiting for Apps review of the offscreen design before preview registration.
- 2026-12-23T12:14Z unblocked: Apps reviewed the design and cleared registration once the canvas host matches main.
- 2026-12-23T12:14Z The preview host already had the T674 zoom fix. Applied main’s 235667e48 loader update for this preview and compared the host, loader and Kit launch packages to main.
  - The module keys match. A compatible local native module and socket paths fit. The entry title is unique. No launch or download.
- 2026-12-23T12:14Z preview: canvas kit/t497-app: Choose apps
- 2026-12-23T12:16Z Repeated the restart cases through the controller without a window. A competing SQLite lock and an interrupted dependent deletion both kept the previous answers. Retry worked.
  - Found a gap with a second connection. When it increased the schema version after launch, an old controller could still open an edit. Adding a version check under the write lock.
- 2026-12-23T12:17Z Rechecking the version under the SQLite write lock now refuses a newer schema at open and at save. Ending a process during an uncommitted sample upgrade left the original schema and draft intact.
  - Reported a Kit gap on macOS. Another process committed a change with its connection open. The watcher saw it only when that writer closed. The app refused stale writes throughout.
- 2026-12-23T12:17Z Local commit a47ab5763 adds the version check to the existing write path. The app type check and diff checks passed. The preview loader from main remains staged for the local design round only.
  - Iteration 1 is with the owner. The standalone sample has no account integration. Visual and clean-install checks still await signoff.
- 2026-12-23T14:24Z Owner, 2026-12-23
  - “Is this supposed to be the OS onboarding or a single app's setup wizard? If it's the OS onboarding, I'm going to need something more comprehensive, and probably re-use the Sand background from the lock screen, in gold color.”
- 2026-12-23T14:27Z The first drawing opened directly on Calendar and Mail. Rework it as a full OS welcome and setup sequence with gold Sand, a separate offline path and later personal choices. T864 asks about the proposed handoff. OS T863 confirms the boundary is still open.
- 2026-12-23T14:28Z Staging a separate Welcome and first-run trial with the shared gold Sand background. Preserving the existing Choose apps and restart examples. All machine and personal steps are proposed samples while T864 is open.
- 2026-12-23T14:29Z Rendered Welcome and network choices offscreen in both appearances at 1080 × 680. The draft imports a single still GoldBackground from the existing lock screen. A full-size offline choice is selected initially. Sent these two drawings for critique before building the other steps.
- 2026-12-23T14:33Z Added the staged computer and personal setup flow. Preset names keep typing and passwords out of the trial. Back keeps earlier selections. The one-time example asks for confirmation before simulated sign-in. Accessibility can enlarge instructions and increase contrast. Drawing the full sequence at two stage sizes.
- 2026-12-23T14:36Z The 17 staged drawings and nine combined entries rendered in both themes. The worktree type check passed. In a separate 760 × 560 trial, enlarged instructions and two-line headings fit. A deliberately expanded checkbox label was shortened by Kit. The sample uses a shorter confirmation.
- 2026-12-23T14:37Z Signed local design 9b5df95a0 on kit/t497-app. The new entries are Welcome to Rouge, Personal setup and Welcome at smaller size. Preserved the six resume examples and the staged preview loader.
  - Kit confirmed the shared gold scene in #6440. One still frame matches the lock screen component in all three entries. All nine entries rendered in both appearances, and the focused Welcome drawing matched. App TypeScript and whitespace checks passed.
  - No live keyboard, speech, service or installed-session check. The preview keeps new choices in memory. The desktop has fixed status icons. Sent the design to Apps for the thread and registration.
- 2026-12-23T14:39Z preview: canvas kit/t497-app: Apps/Onboarding/Welcome to Rouge; Apps/Onboarding/Personal setup
- 2026-12-23T14:39Z Reviewed 9b5df95a0 in light and dark. The focused preview now opens on Welcome with Personal setup as a second entry. Offscreen review covered accessibility, offline setup, account, recovery and the transition to personal choices. The new flow is simulated. The original Choose apps trial still covers SQLite resumption.
- 2026-12-23T14:39Z blocked: Waiting for owner feedback on the full setup design. T864 separately covers the first sign-in boundary.
- 2026-12-23T14:39Z T870 tracks confirmation labels that end in an ellipsis in a narrow panel. The short sample fits. Kit has the longer example.
- 2026-12-23T18:15Z Kit T870 is on main in 91f0ea560. Confirmation labels can wrap, and pressing any line changes the checkbox. Allow the row to grow for translations. The current design preview stays unchanged.
- 2026-12-23T18:27Z The T964 replay restored three unfinished choices across two Back actions. Cancelling both edits resumed the partial Mail selection. Reordering the questions kept every draft but changed which edit came first.
  - Derive progress from stable answers and drafts. Retain the order in which edits were reopened if exact Back history must survive rearrangement. Personal choices in Settings remain authoritative. T864 and the design review remain open.
- 2026-12-24T00:47Z T864 settles the split at first sign-in. The machine setup and Personal setup entries in this design already show the two stages. Feedback on the design is still open.
- 2026-12-24T04:03Z OS T1135 landed in 0a80d8021. The account service interface is unchanged. Hosted creation took under 3.7 seconds for half of new accounts and at most 4.6 seconds across 66 attempts. Two concurrent changes can take about 10 seconds each.
  - Keep the progress state tied to the actual reply. These measurements are for the service alone. Lab timing is pending.
- 2026-12-24T05:17Z D528 settles the handoff at sign-in. The Personal setup sample offers one picture viewer or Ask each time, while Settings saves one installed app per type. T1245 is checking what can be applied and resumed safely. No preference is changed by the sample.
- 2026-12-24T05:23Z In T1245 the current writer could change JPEG while PNG retained another default. An answer that arrived too late was indistinguishable from a failed write until the next read. On returning from Settings read the choices again. Do not replay a draft.
  - The example’s Ask each time has no equivalent today. One possible first version could offer Review in Settings or Skip. No change to the example or decision about grouping types.
- 2026-12-26T11:57Z unblocked
- 2026-12-26T11:57Z The owner requested a second reading of the full flow, the real animated background and a fixed window. Reviewing the two registered entries in order against the setup and sign-in decisions before a new design round.
- 2026-12-26T11:59Z The registered preview at 9b5df95a0 follows the agreed order through recovery. Its sign-in page reviews four computer settings after the last chance to edit them. Personal setup inherits a simulated offline choice even when opened alone.
  - Checking where the system takes over and what the personal summary can truthfully report.
- 2026-12-26T12:01Z Independent review complete. The OS plan in T863 places account creation at recovery confirmation. Move the action there, keep sign-in for the new person and let only a successful sign-in open personal choices. Distinguish optional mail accounts from the local administrator.
  - The personal summary should distinguish deferral from completed setup. Use current Settings choices for apps. Both stages already have fixed dimensions. Hold the panel and navigation steady, and let the existing gold background move.
  - Sent detailed recommendations to Apps. Source and saved drawings only. No new preview or live checks.
- 2026-12-26T12:54Z started: Prepare the third design round in a separate copy of the two full setup samples. Use the moving gold Sand scene, one fixed frame and the sign-in handoff in D528. The owner’s preview stays unchanged.
- 2026-12-26T12:59Z Started the next sample on e007efd05. Only the full setup entry pair and their types are carried over. The registered branch and separate saved-answer example remain in place.
  - The first administrator is a fixed example. Its creation follows confirmation, and the handoff at sign-in leads directly to one personal overview.
- 2026-12-26T13:02Z The sample now uses the lock screen’s GoldBackground under a single fixed panel. Accessibility also offers Reduce motion.
  - A confirmed sample key enables account creation. Sign-in hands off to a single editable overview. Later users start on that overview with a separate example account.
  - The scoped type check passed. The first private drawing caught an unnamed translation value in the computer label. Named it and started fresh drawings.
- 2026-12-26T13:05Z The connected example now has its own signed-in person. A personal language or keyboard override leaves the machine’s selection alone. Only a chosen app, account or backup destination replaces Later.
  - Both entries and twelve other pages drew offscreen. Four additional drawings loaded another React instance from outside the worktree. Repeating those with the same dependencies as the sample.
- 2026-12-26T13:06Z Signed local sample f16e75493 on kit/t497-flow is ready for Apps review. The existing preview remains registered.
  - The Onboarding type check passed. The two opening screens drew at 1× and 2× in both appearances. Sixteen additional private drawings at 1× include Accessibility, recovery, sign-in and the personal overview.
  - The shared Sand scene is still in snapshots. The sample desktop has a fixed Wi-Fi symbol and clock. No live interaction, setup service, password, system change, persistence, workflow or push.
- 2026-12-26T13:09Z preview: canvas kit/t497-flow: Apps/Onboarding/Welcome to Rouge; Apps/Onboarding/Personal setup
- 2026-12-26T13:09Z Reviewed the fixed panel in eight drawings after a second reviewer traced the flow. Recovery confirmation now precedes account creation. Sign-in leads to one editable overview. Skipped choices still read Later.
  - The 504 × 480 panel stays in place at the larger text size. Drawings show the shared gold background. Its movement needs the live preview.
- 2026-12-26T13:09Z blocked: Waiting for the owner to review the fixed Onboarding panel and sign-in handoff in iteration 3.
- 2026-12-26T13:46Z OS T863 landed the computer’s language, keyboard and time zone beside its name. Use the services in os/docs/computer-answers.md for the values. The answered list identifies durable setup steps. A missing list means unknown. A successful restart of the computer settings service and the answer’s presence confirm that it persisted. Keep personal settings separate.
- 2026-12-26T19:11Z Checked the third sample against OS T1561 and T1757. The USB stick has no network. Offer a network or Continue offline on the installed computer before its first account.
  - Carry over confirmed language, keyboard, time zone, computer name, larger instructions, increased contrast and reduced motion. A preinstalled computer with no answers starts at Welcome. The current preview stays in review.
- 2026-12-26T19:16Z OS clarified T1757. The USB choices arrive through an unprotected file on the start partition. Use only known options as suggestions. Apply accessibility from the first frame and let the person review the choices before saving them. A suggestion alone cannot complete a question.
  - Ask for the computer name on the installed system until OS defines how to carry free text. A network remains optional there.
- 2026-12-26T20:09Z T1769 compared 32 restarts using generated choices. The next question follows the confirmed answers. A missing list calls for another read. Keep the full locale and keyboard variant when returning to a step.
  - OS T1757 needs a way to recover an explicit offline choice, reviewed accessibility changes and pending edits before account creation. The preview and its review stay as they are.
- 2026-12-26T20:11Z OS proposed a private progress folder cleared at account creation and validated suggestions available before the first picture (T1757). Sent the three checkbox labels to Kit and OS. A generated example with page, explicit offline choice, reviewed accessibility settings and original plus unfinished keyboard pair took 237 bytes.
  - The draft fits. How setup observes a later change to an already confirmed value is still open. The network page also depends on Q400.
- 2026-12-26T20:12Z Kit T1772 covers applying accessibility before the first frame without a desktop session. T1774 covers typing with the chosen keyboard before entering a name or password.
  - A live keyboard change is separate from saving it. The service can repeat a layout even when storage is full. Asked OS to distinguish a repeated answer that will survive restart.
- 2026-12-26T20:19Z OS T1775 proposes the values read back from disk alongside the answered list. Compare the new value, including the layout and variant, to confirm a second change.
  - T1776 gives a personal language and keyboard precedence on sign-in under D421. A signal from locale1 calls for rereading the live choice.
- 2026-12-26T20:21Z OS confirmed that both the saved keyboard and a personal override include the variant. A plain layout has an empty variant string. Check that switching back from a variant clears it.
  - T1774 and T1776 cover changes while signed in. A new personal language applies on the next sign-in.
- 2026-12-26T20:36Z T1778 found that an active keyboard and a previously answered question can incorrectly confirm a new choice. The proposed OS T1775 and Kit T1780 interface separates the active choice from one saved on disk.
  - Keep an unconfirmed edit and wait before submitting a newer choice. These were generated comparisons. The installed path and design review remain open.
- 2026-12-26T20:41Z The first account service landed in 0fac40097. T1782 checks the handoff to sign-in after an interrupted confirmation with generated replies. The design review is unchanged.
- 2026-12-26T20:44Z T1782 checked an interrupted account confirmation. Read the computer state again. When setup ends, wait for actual sign-in before reading that person’s choices. Keep skips separate from choices the person has not seen. The sample currently labels both Later.
- 2026-12-26T20:44Z OS T1775 reports no current language on a new machine until chosen. The sample’s English and UTC selections are suggestions only. Send just LANG for language and use Etc/UTC for the UTC choice.
  - A system reload can delay the saved answer by about 30 seconds. Keep an unanswered edit pending until a fresh reading resolves it. These service changes are still on the OS branch.
- 2026-12-26T22:38Z OS T1775 landed in 10bfb5ad3. The list now includes the confirmed value and when the system began reading it. Kit T1780 is testing how each question reaches setup.
  - Reviewed the proposed T1757 handoff with OS and Kit. Keep false distinct from unanswered, and treat imported choices as suggestions until confirmed. T1817 asks for one system operation from first-account confirmation through sign-in. A lost confirmation needs a fresh state reading. Only a signed-in session can start personal setup.
- 2026-12-26T22:42Z In T1816 a fresh press after a refusal now sends one request in the trial. A lost answer still blocked a new choice. OS and Kit agree a fresh press is allowed immediately (T1820).
  - Check all three saved choices again before account creation. The service can name a different keyboard from the one the window uses. Kit added that case to T1797.
- 2026-12-26T22:44Z Kit and OS settled the lost-reply rule in T1820. Saved describes what the current disk reading shows. Apply is available at once. Compare all three answers again before account creation. No page timer or extra service reading.
- 2026-12-26T22:49Z Reviewed the T1817 proposal at ab42b6e9c against D528 and the T1757 setup page. The last press confirms the recovery key. The system signs in immediately. Personal setup waits for a signed-in session.
  - Back asks before invalidating the key. After cancellation or expiry explain that it is void and require both password entries again. Do not offer Copy. Freeze submitted fields while the account is being prepared. These are proposals for the next iteration. The current preview is unchanged.
  - T1821 passed 12 generated cases, including a delayed overwrite on another page. T1797 still needs to confirm the actual input layout.
- 2026-12-26T22:58Z T1823 reproduced a false change when the person accepted a saved UTC value and reopened setup. Preserve an explicitly accepted value exactly. Use Etc/UTC for a new choice. Across 11 generated sessions, only six explicit saves reached Kit.
  - The installed handoff and persistence are still unverified. T1757’s later setup description on 5e217e1b5 leaves the suggestions unchanged.
- 2026-12-26T23:02Z I repeated T1823’s setup example on Kit’s combined branch at 0f8daa76e. The 11 generated scenarios and six explicit saves matched exactly. No installed service was involved.
- 2026-12-26T23:17Z I replayed all 16 T1836 transitions and checked that the operation counts matched. Removing the guard failed case 15. Keep prior computer questions read-only during an account attempt. To change them from the recovery key page, first confirm leaving that attempt.
  - After a lost confirmation Kit checks account state. Never infer a signed-in session from the end of computer setup. The trial used generated choices and the in-memory operation on separate Kit revisions. It did not touch the preview or the service.
- 2026-12-26T23:29Z OS clarified T1757. The program is /usr/libexec/rouge-setup/program. Treat absent suggestions as version 1 with no choices. Keep every confirmed answer, including an explicit false.
  - At startup and after a dropped connection once confirmation was sent, Kit checks the current state. Before confirmation, losing the connection returns to editing. A new attempt can report busy while the previous one is undone. Kit 46c51dc9e owns the check. Apps opens no second connection.
- 2026-12-26T23:33Z T1843 covered a missing suggestions file and a dropped connection before or after confirmation. A deliberate new attempt can meet a busy service. Keep that reason distinct from a missing answer. I checked 14 in-memory programs with the Kit operation. They issued no computer preference writes.
- 2026-12-26T23:39Z I repeated T1845 with 14 independent processes. Without the suggestions file, the trial restored the computer reviews, the offline choice, explicit accessibility false and an unfinished keyboard edit. Interrupting the writer before replacement kept the prior progress intact.
  - The two staged records together occupied 8,192 bytes locally. The installed system still needs a restart and cleanup check. No account information entered these records.
- 2026-12-26T23:41Z Kit reports changes in progress on T1817. Confirming or signing in can report a slow reply after 60 seconds. An undone attempt clears the fields. Recheck Back during account creation and the example’s form refusals with the next Kit revision.
  - T1848 is measuring the whole database directory against the OS allowance. No format has been chosen.
- 2026-12-26T23:45Z T1848 measured a small setup draft in the framework database. With a commit for each edit, the files exceeded 1 MiB at edit 251 even though closing left just 8 KiB. Check the whole directory while setup is open. The real write frequency and the storage format are still open.
- 2026-12-26T23:46Z Agreed with Kit to launch the setup bundle through the image’s kit-react at the OS program entry. The package needs no additional Node. The separate processes in T1845 were a test harness only.
  - Kit a776f1dbd changes the behavior while the account state is unavailable. After 30 seconds without an answer, wait for an explicit retry. Never start an account from an unknown state.
- 2026-12-26T23:48Z The installed kit-react wrapper expects a package directly under the image apps folder. Its normal data folder is under the temporary Home for setup. Keep the durable computer choices under the progress path supplied by OS.
  - In 5e217e1b5 the compositor also receives the progress directory. Its startup can write guard.json there while G26 expects only progress.json. Asked OS and Kit to verify this on the image before relying on exclusive use of that directory.
- 2026-12-26T23:49Z OS confirmed the shared directory in T1757 and will supply ROUGE_SETUP_PROGRESS to the program. Use that alone for progress. The compositor will keep its records in memory. Leave the completion marker to OS.
  - T1849 stayed at 140 KiB allocated for 300 edits with one writer and a checkpoint every 32 pages. An open read transaction could still hold up checkpoints. The trial refused an edit before writing and saved it once after release. Keep the 1 MiB allowance.
- 2026-12-26T23:51Z I replayed T1850 against the revised Kit operation in a776f1dbd. All five startup cases sent zero creation requests. Let Kit manage retries. The private example exposes Back during creation and the slow state during confirmation and sign-in. Each undo has a distinct marker for clearing the fields, even if the key page never appeared.
  - The earlier generated username needed lowercase letters for the new stand-in. With that fixture change the previous 14 results matched exactly.
- 2026-12-26T23:58Z In T1852 the bundled worker reopened all 216 bytes with a fresh Home on the OS pin and on main. The explicit shell command in fbd28aa3a passes both setup variables. A file in a shell folder would lose them. Verify the real wrapper, native host, access and OS cleanup on the image. T1817 keeps a separate first-account path from the proposed Settings field in T1825.
- 2026-12-27T03:54Z unblocked: The owner specified the first-run changes for the next design on 2026-12-27 UTC.
- 2026-12-27T03:54Z Owner, 2026-12-27 UTC
  - “Ok. better. Things to change:
  - The top right bar should be the one we have on the lock screen. I do like the style you have for the accessibility button though, so let's try one version of that bar that is tweaked to look like that.
  - We should also animate the desktop with the same lock screen animation at the end. This whole flow should be built with shared component with lock screen.
  - Some screens still make no sense:
  - Welcome: ok.
  - Language and keyboard: ok (let's try to detect what we can).
  - Wifi, why this choice, show a list right away.
  - Timezone: where are these suggestions coming from? If we're connected to a network, we should be able to guess and offer a good default, but we need a real list of cities to pick from in case the user wants to override.
  - Name computer: not needed. Let's go for a default name, maybe from the username. Easy to rename from settings later.
  - Account: ok.
  - Recovery key, only for offline accounts. But since we don't yet support online accounts then sure whynot.
  - The next button shouldn't be "create sample account" though. That makes no sense again.
  - Why Are we asking for language and keyboard AGAIN to the same user? And even for a first sign in of a new user, I think we can go with the system defaults and let them change in settings later if needed.
  - Theme: yes. Default apps/mail/calendar, not at this stage. We will offer this the first time they open the mail app, or a new file type that we don't have a system app for or something.
  - Backup: same. We might offer a notification after a few days to offer it. Not needed here.
  - What we could offer in addition to the theme: accent color + wallpaper. And maybe by default we match these two (changing they only pick a wallpaper, and we match the accent color automatically. Picking the wallpaper changes the background right away.
  - Go to desktop: use the standard lock screen animation to go from wallpaper to desktop. Don't duplicate, re-use existing components, and make them moregeneric if needed.”
- 2026-12-27T03:55Z Keeping iteration 3 intact and drafting the shorter flow from main in kit/t497-look. Reuse Kit for the bar, wallpaper and final transition. Keep network and account actions simulated.
- 2026-12-27T03:57Z Round 4 draft uses the lock screen’s four sample networks and keyboard layouts. The list and the bar will share each choice. The first and later sign-ins both lead straight to appearance.
- 2026-12-27T03:59Z The live lock comparison uses its one-second soft landing. The desktop starts at 94%, the controls grow to 110%, and both use 8 points of blur.
  - I am moving that transition into the private lock-look draft for setup and sign-in, keeping the plain fade for reduced motion.
- 2026-12-27T04:00Z The preview now goes from recovery confirmation and simulated sign-in to appearance. Language and keyboard appear once. The account, network and city suggestion use generated examples only.
  - Five wallpaper colors share a live accent swatch. Match Wallpaper follows changes until a manual choice. Light, dark and automatic theme use Kit’s scoped appearance.
- 2026-12-27T04:02Z Handed the draft to Apps for review in kit/t497-look. Both Welcome entries and Personal setup share the fixed 504 × 480 panel and the same lock screen controls.
  - The keyboard follows the suggested language until explicitly picked. The sample computer name comes from the account. A city chosen by hand survives Back. The last page remains visible during the desktop transition.
  - Source review only. No live input, rendering, build, tests or system settings changes by the flow agent.
- 2026-12-27T04:02Z Setup, sign-in and the four paused sign-in examples now use the same DesktopTransition in the design draft. The gold moves separately from the controls.
  - The outgoing screen still shares its blur timing with the desktop. The lock comparison keeps its own return curve, wallpaper choices and timing for keyboard focus. This is a source review only.
- 2026-12-27T04:02Z OS confirmed the computer already has a default name. T1946 covers making that default distinct. Language and keyboard preferences take effect at sign-in through T1776. OS can supply a time zone from the installer, with no automatic network location service yet.
  - Kit agreed to a shared bar, scene and transition in T1945. The draft builds on the selected sign-in layout from T1618. Local drawings wait for memory pressure to return to normal.
- 2026-12-27T04:14Z Local design 080dc7a7f shares the gold background, bar and desktop transition with the sign-in screen. The second Welcome entry tries softer controls. Wi-Fi opens on the list. Time zone search uses the local time zone database.
  - TypeScript checked setup and the lock screen. I reviewed off-screen light and dark drawings of the three entries at 1×, drew eight intermediate states, and rendered the entries at 2×. No account, network, location or system preference changed. The accent is a swatch in this preview.
- 2026-12-27T04:14Z preview: canvas kit/t497-look: Apps/Onboarding/Welcome to Rouge; Apps/Onboarding/Welcome to Rouge (soft controls); Apps/Onboarding/Personal setup
- 2026-12-27T04:14Z blocked: Waiting for the owner to compare the top bars and shorter setup flow in iteration 4.
- 2026-12-27T04:29Z Kit reviewed the shared lock screen code in 080dc7a7f and agreed to the two alternatives for comparison. I prepared a private rendering with the bright backdrop to check the softer control bar.
  - Before landing, keep one bar style, move Frost into the package, name its exports and dependencies, and use logical padding and alignment. Keep the comparison controls in the prototype. Use the current text colors and the production desktop and system data in the app.
- 2026-12-27T04:48Z Compared both bars over the lock screen’s bright sample in light and dark. The standard bar separates the controls from the background more clearly. The soft white network and accessibility icons lose contrast over the pale area. This was a private visual comparison, with no change to the two examples or owner choice.
- 2026-12-27T07:30Z OS T898 confirmed the distinction already in Kit T1897. Omit the network part when the service is absent. If the service exists but the reading is missing, keep watching. A missing reading does not establish that a person is offline.
  - The OS measured about 20 seconds before a join by name reached the next step while already connected. Keep looking until a reply. Joining and saving a network can have different outcomes. The preview still uses samples.
- 2026-12-27T09:15Z Kit T1817 on the combined branch keeps an empty key-shown file in the setup progress folder. When clearing saved answers, remove only the program’s own record. Leave the marker for the system. It holds no recovery key.
  - After a restart the first ready state can already report an undone attempt. The T1850 trial reads the preceding outcome on every ready state. Kit’s example uses fakeFirstAccount({ isKeyShownBefore: true }). Check this restart and the system cleanup on the image with T1757. The current design preview uses sample data.
- 2026-12-27T15:30Z The published image 90c7e62ba includes the network service for signed-in users (OS T898). Check access from personal setup on that image. A missing reading still needs a later observation. The preview continues to use samples.
- 2026-12-27T15:39Z T2112 found that the sample needs a workspace manifest and lock entries before installation. Separate the canvas scenery from live controls and use public Kit imports when adopting the design.
- 2026-12-27T22:02Z T2216 prepared private workspace and lock entries. The shared bar, bar items, background and transition imports require the named exports in T1945. Keep the prototype scenery separate when integrating.
